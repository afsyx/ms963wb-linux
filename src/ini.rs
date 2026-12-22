// SPDX-License-Identifier: AGPL-3.0-only
//! Uygulamanın önceki sürümlerinin yazdığı INI biçimiyle (Qt `QSettings`, IniFormat) iki yönlü uyumlu,
//! küçük bir okuyucu/yazıcı. Anahtarlar "Grup/Alt" biçiminde düz tutulur; `[General]` grubunun öneki yoktur.
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ini {
    map: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    One(String),
    List(Vec<String>),
}

#[derive(Debug)]
pub enum IniError {
    Io,
    Format,
}

impl Ini {
    pub fn new() -> Self {
        Self::default()
    }

    /// Olmayan dosya boş kabul edilir. Kapanmamış `[grup` başlığı hatadır; `=` içermeyen satır atlanır.
    pub fn load(path: &Path) -> Result<Self, IniError> {
        match std::fs::read(path) {
            Ok(bytes) => match Self::parse(&bytes) {
                (ini, true) => Ok(ini),
                (_, false) => Err(IniError::Format),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(_) => Err(IniError::Io),
        }
    }

    /// Bozuk dosyadan da okunabilen kısmı alır.
    pub fn load_lenient(path: &Path) -> Self {
        std::fs::read(path).map(|b| Self::parse(&b).0).unwrap_or_default()
    }

    /// İkinci değer: grup başlıkları sağlam mı.
    pub fn parse(bytes: &[u8]) -> (Self, bool) {
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        let mut ini = Self::default();
        let mut prefix = String::new();
        let mut ok = true;
        for line in logical_lines(bytes) {
            let line = trim(line);
            if line.is_empty() {
                continue;
            }
            if line[0] == b'[' {
                let Some(end) = line.iter().position(|&c| c == b']') else {
                    ok = false;
                    prefix = section_prefix(trim(&line[1..]));
                    continue;
                };
                prefix = section_prefix(trim(&line[1..end]));
                continue;
            }
            let Some(eq) = line.iter().position(|&c| c == b'=') else {
                continue;
            };
            let key = format!("{prefix}{}", unescape_key(trim(&line[..eq])));
            ini.map.insert(key, unescape_value(&line[eq + 1..]));
        }
        (ini, ok)
    }

    pub fn has_group(&self, group: &str) -> bool {
        self.map.keys().any(|k| k.strip_prefix(group).is_some_and(|r| r.starts_with('/')))
    }

    pub fn set(&mut self, key: &str, value: impl std::fmt::Display) {
        self.map.insert(key.to_owned(), Value::One(value.to_string()));
    }

    pub fn string(&self, key: &str) -> Option<String> {
        self.map.get(key).map(|v| match v {
            Value::One(s) => s.clone(),
            Value::List(_) => String::new(),
        })
    }
    /// Sayıya çevrilemeyen değer 0, olmayan anahtar `default` olur.
    pub fn int(&self, key: &str, default: i32) -> i32 {
        // Qt gibi: 64 bit okunur, sonra kırpılır.
        self.string(key).map_or(default, |s| s.trim().parse::<i64>().unwrap_or(0) as i32)
    }
    pub fn uint(&self, key: &str, default: u32) -> u32 {
        self.string(key).map_or(default, |s| s.trim().parse::<u64>().unwrap_or(0) as u32)
    }
    pub fn boolean(&self, key: &str, default: bool) -> bool {
        self.string(key).map_or(default, |s| !matches!(s.to_lowercase().as_str(), "" | "0" | "false"))
    }

    pub fn to_text(&self) -> String {
        let mut general = String::new();
        let mut groups: BTreeMap<&str, String> = BTreeMap::new();
        for (key, value) in &self.map {
            let (group, name) = match key.split_once('/') {
                Some((g, n)) => (Some(g), n),
                None => (None, key.as_str()),
            };
            let out = match group {
                Some(g) => groups.entry(g).or_default(),
                None => &mut general,
            };
            out.push_str(&escape_key(name));
            out.push('=');
            match value {
                Value::One(s) => out.push_str(&escape_value(s)),
                Value::List(l) => {
                    let l: Vec<String> = l.iter().map(|s| escape_value(s)).collect();
                    out.push_str(&l.join(", "));
                }
            }
            out.push('\n');
        }
        let mut text = String::new();
        if !general.is_empty() {
            text.push_str("[General]\n");
            text.push_str(&general);
        }
        for (group, body) in groups {
            if !text.is_empty() {
                text.push('\n');
            }
            let name = if group.eq_ignore_ascii_case("general") { format!("%{group}") } else { escape_key(group) };
            text.push_str(&format!("[{name}]\n{body}"));
        }
        text
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        write_atomic(path, self.to_text().as_bytes())
    }
}

/// Aynı dizinde geçici dosyaya yazıp yeniden adlandırır; yarım yazılmış dosya kalmaz.
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    // Sembolik bağ ise bağın kendisi değil hedefi güncellenir.
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        if let Ok(meta) = std::fs::metadata(&path) {
            f.set_permissions(meta.permissions())?;
        }
        f.write_all(data)?;
        f.sync_all()?;
        std::fs::rename(&tmp, &path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

fn trim(s: &[u8]) -> &[u8] {
    s.trim_ascii()
}

/// Satır sonları tırnak içinde ya da `\` ile kaçırılmışsa satırı bitirmez; `;` tırnak dışında açıklama başlatır.
fn logical_lines(b: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let start = i;
        let mut quoted = false;
        let mut end = b.len();
        while i < b.len() {
            match b[i] {
                b'\\' => {
                    i += 1;
                    if b.get(i) == Some(&b'\r') && b.get(i + 1) == Some(&b'\n') {
                        i += 1;
                    }
                }
                b'"' => quoted = !quoted,
                b'\n' | b'\r' if !quoted => {
                    end = i;
                    break;
                }
                b';' if !quoted => {
                    end = i;
                    while i < b.len() && b[i] != b'\n' && b[i] != b'\r' {
                        i += 1;
                    }
                    break;
                }
                _ => {}
            }
            i += 1;
        }
        lines.push(&b[start..end.min(b.len())]);
    }
    lines
}

fn section_prefix(name: &[u8]) -> String {
    if name.eq_ignore_ascii_case(b"general") {
        String::new()
    } else if name.eq_ignore_ascii_case(b"%general") {
        format!("{}/", String::from_utf8_lossy(&name[1..]))
    } else {
        format!("{}/", unescape_key(name))
    }
}

fn unescape_key(key: &[u8]) -> String {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < key.len() {
        match key[i] {
            b'\\' => out.push(b'/'),
            b'%' => {
                let (skip, digits) = if key.get(i + 1) == Some(&b'U') { (2, 4) } else { (1, 2) };
                let code = key
                    .get(i + skip..i + skip + digits)
                    .and_then(|h| std::str::from_utf8(h).ok())
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .and_then(char::from_u32);
                match code {
                    Some(c) => {
                        out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                        i += skip + digits;
                        continue;
                    }
                    None => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn escape_key(key: &str) -> String {
    let mut out = String::new();
    for c in key.chars() {
        match c {
            '/' => out.push('\\'),
            'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '-' | '.' => out.push(c),
            c if (c as u32) <= 0xFF => out.push_str(&format!("%{:02X}", c as u32)),
            c => {
                for u in c.encode_utf16(&mut [0; 2]) {
                    out.push_str(&format!("%U{u:04X}"));
                }
            }
        }
    }
    out
}

fn unescape_value(raw: &[u8]) -> Value {
    let mut list: Vec<String> = Vec::new();
    let mut is_list = false;
    let mut cur: Vec<u8> = Vec::new();
    let mut quoted = false;
    let mut cur_quoted = false;
    let mut i = 0;
    let skip_ws = |i: &mut usize| {
        while raw.get(*i).is_some_and(|c| *c == b' ' || *c == b'\t') {
            *i += 1;
        }
    };
    let chop = |cur: &mut Vec<u8>, limit: usize| {
        while cur.len() > limit && matches!(cur.last(), Some(b' ' | b'\t')) {
            cur.pop();
        }
    };
    let mut limit = 0;
    skip_ws(&mut i);
    while i < raw.len() {
        match raw[i] {
            b'\\' => {
                i += 1;
                let Some(&c) = raw.get(i) else { break };
                i += 1;
                match c {
                    b'a' => cur.push(7),
                    b'b' => cur.push(8),
                    b'f' => cur.push(12),
                    b'n' => cur.push(b'\n'),
                    b'r' => cur.push(b'\r'),
                    b't' => cur.push(b'\t'),
                    b'v' => cur.push(11),
                    b'"' | b'?' | b'\'' | b'\\' => cur.push(c),
                    b'x' => {
                        let mut v: u32 = 0;
                        let mut any = false;
                        while let Some(d) = raw.get(i).and_then(|c| (*c as char).to_digit(16)) {
                            v = (v << 4 | d) & 0xFFFF;
                            any = true;
                            i += 1;
                        }
                        if any {
                            push_utf16(&mut cur, v as u16);
                        }
                    }
                    b'0'..=b'7' => {
                        let mut v = (c - b'0') as u32;
                        while let Some(d) = raw.get(i).and_then(|c| (*c as char).to_digit(8)) {
                            v = (v * 8 + d) & 0xFFFF;
                            i += 1;
                        }
                        push_utf16(&mut cur, v as u16);
                    }
                    b'\n' | b'\r' if raw.get(i).is_some_and(|n| matches!(n, b'\n' | b'\r') && *n != c) => i += 1,
                    _ => {}
                }
                limit = cur.len();
                continue;
            }
            b'"' => {
                quoted = !quoted;
                cur_quoted = true;
                i += 1;
                if quoted {
                    // Tırnaktan önceki boşluklar değerin parçası değildir.
                } else {
                    limit = cur.len();
                    skip_ws(&mut i);
                }
                continue;
            }
            b',' if !quoted => {
                if !cur_quoted {
                    chop(&mut cur, limit);
                }
                is_list = true;
                list.push(text(&cur));
                cur.clear();
                limit = 0;
                cur_quoted = false;
                i += 1;
                skip_ws(&mut i);
                continue;
            }
            c => cur.push(c),
        }
        i += 1;
    }
    if !cur_quoted {
        chop(&mut cur, limit);
    }
    if is_list {
        list.push(text(&cur));
        Value::List(list)
    } else {
        Value::One(variant_text(text(&cur)))
    }
}

fn text(b: &[u8]) -> String {
    // Kaçışla yazılmış vekil çiftler (surrogate) üçer bayt olarak birikir; birleştirilir.
    let mut units: Vec<u16> = Vec::new();
    let mut out = String::new();
    let mut rest = b;
    loop {
        match rest {
            [0xED, x @ 0xA0..=0xBF, y, tail @ ..] => {
                units.push(0xD000 | ((*x as u16 & 0x3F) << 6) | (*y as u16 & 0x3F));
                rest = tail;
            }
            _ => {
                if !units.is_empty() {
                    out.push_str(&String::from_utf16_lossy(&units));
                    units.clear();
                }
                if rest.is_empty() {
                    return out;
                }
                let end = rest.windows(2).skip(1).position(|w| w[0] == 0xED && w[1] >= 0xA0).map_or(rest.len(), |p| p + 1);
                out.push_str(&String::from_utf8_lossy(&rest[..end]));
                rest = &rest[end..];
            }
        }
    }
}

fn push_utf16(out: &mut Vec<u8>, u: u16) {
    match char::from_u32(u as u32) {
        Some(c) => out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes()),
        None => out.extend_from_slice(&[0xE0 | (u >> 12) as u8, 0x80 | (u >> 6 & 0x3F) as u8, 0x80 | (u & 0x3F) as u8]),
    }
}

/// `@` ile başlayan değerler: `@@metin` kaçışlı metindir, `@ByteArray(...)` ham metindir, `@Invalid()` boştur.
fn variant_text(s: String) -> String {
    if let Some(r) = s.strip_prefix("@@") {
        return format!("@{r}");
    }
    if s == "@Invalid()" {
        return String::new();
    }
    if let Some(r) = s.strip_prefix("@ByteArray(").and_then(|r| r.strip_suffix(')')) {
        return r.to_owned();
    }
    s
}

fn escape_value(s: &str) -> String {
    let s = if s.starts_with('@') { format!("@{s}") } else { s.to_owned() };
    let mut out = String::new();
    let mut need_quotes = false;
    let mut hex_before = false;
    for c in s.chars() {
        if matches!(c, ';' | ',' | '=') {
            need_quotes = true;
        }
        if hex_before && c.is_ascii_hexdigit() {
            out.push_str(&format!("\\x{:x}", c as u32));
            continue;
        }
        hex_before = false;
        match c {
            '\0' => {
                out.push_str("\\0");
                hex_before = true;
            }
            '\x07' => out.push_str("\\a"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x0b' => out.push_str("\\v"),
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) <= 0x1F => {
                out.push_str(&format!("\\x{:x}", c as u32));
                hex_before = true;
            }
            c => out.push(c),
        }
    }
    if need_quotes || s.starts_with(' ') || s.ends_with(' ') { format!("\"{out}\"") } else { out }
}
