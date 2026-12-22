// SPDX-License-Identifier: AGPL-3.0-only
//! İki programın ortak komut satırı çözümleyicisi: yalnız değersiz seçenekler, `-h/--help` ve `-v/--version`.
pub struct Spec<'a> {
    pub name: &'a str,
    pub version: &'a str,
    pub description: &'a str,
    /// (ad, açıklama); açıklamadaki satır sonu hizalanır.
    pub options: &'a [(&'a str, &'a str)],
}

pub enum Parsed {
    Run(Vec<String>),
    Exit(u8),
}

pub fn help(spec: &Spec, program: &str) -> String {
    let mut rows = vec![
        ("-h, --help".to_owned(), "Displays help on commandline options."),
        ("-v, --version".to_owned(), "Displays version information."),
    ];
    rows.extend(spec.options.iter().map(|(n, d)| (format!("--{n}"), *d)));
    let width = rows.iter().map(|(n, _)| n.len()).max().unwrap_or(0);
    let mut out = format!("Usage: {program} [options]\n{}\n\nOptions:\n", spec.description);
    for (name, text) in rows {
        let text = text.replace('\n', &format!("\n{:1$}", "", width + 4));
        out.push_str(&format!("  {name:<width$}  {text}\n"));
    }
    out
}

pub fn parse(spec: &Spec, args: impl Iterator<Item = String>) -> Parsed {
    let mut args = args;
    let program = args.next().unwrap_or_else(|| spec.name.to_owned());
    let mut set = Vec::new();
    let (mut want_help, mut want_version) = (false, false);
    let fail = |text: String| {
        eprintln!("{}: {text}", spec.name);
        Parsed::Exit(1)
    };
    for arg in args.by_ref() {
        if arg == "--" {
            break;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, value) = long.split_once('=').map_or((long, None), |(n, v)| (n, Some(v)));
            match name {
                "help" | "help-all" => want_help = true,
                "version" => want_version = true,
                n if spec.options.iter().any(|(o, _)| *o == n) => set.push(n.to_owned()),
                n => return fail(format!("Unknown option '{n}'.")),
            }
            if value.is_some() {
                return fail(format!("Unexpected value after '--{name}'."));
            }
        } else if let Some(short) = arg.strip_prefix('-').filter(|s| !s.is_empty()) {
            for c in short.chars() {
                match c {
                    'h' => want_help = true,
                    'v' => want_version = true,
                    c => return fail(format!("Unknown option '{c}'.")),
                }
            }
        }
    }
    if want_version {
        println!("{} {}", spec.name, spec.version);
        return Parsed::Exit(0);
    }
    if want_help {
        print!("{}", help(spec, &program));
        return Parsed::Exit(0);
    }
    Parsed::Run(set)
}
