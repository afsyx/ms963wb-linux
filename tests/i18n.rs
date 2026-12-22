// SPDX-License-Identifier: AGPL-3.0-only
use std::path::Path;

use ms963wb::i18n::{Language, choose, dictionary_size, language, set_language, tr, trf};
use ms963wb::labels::{ADVANCED, BASIC, LED, MEDIA, PRESETS};
use ms963wb::{model, types::Profile};

/// Kaynaktaki `çağrı("metin"` biçimli bütün metinleri toplar.
fn literals(source: &str, call: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = source;
    while let Some(i) = rest.find(call) {
        rest = rest[i + call.len()..].trim_start();
        let Some(body) = rest.strip_prefix('"') else { continue };
        let mut text = String::new();
        let mut chars = body.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => match chars.next() {
                    Some('n') => text.push('\n'),
                    Some(c) => text.push(c),
                    None => break,
                },
                c => text.push(c),
            }
        }
        out.push(text);
    }
    out
}

fn files(dir: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, out);
        } else if !p.ends_with("dictionary.rs") {
            out.push(std::fs::read_to_string(p).unwrap());
        }
    }
}

// Dil süreç geneline ait olduğundan bu dosyada tek test vardır.
#[test]
fn dictionary() {
    assert_eq!(language(), Language::Turkish);
    assert_eq!(tr("Uygula"), "Uygula");
    set_language(Language::English);
    assert_eq!(tr("Uygula"), "Apply");
    assert_eq!(tr("Cihazdan Oku"), "Read from Device");
    assert_eq!(trf("Profil %1", &[&2]), "Profile 2");
    assert_eq!(tr("Sözlükte olmayan metin"), "Sözlükte olmayan metin");
    assert!(dictionary_size() > 100);
    let mut p = Profile::factory("");
    p.led = 9;
    assert_eq!(model::validate_profile(&p).unwrap_err(), "Invalid LED mode.");

    // Arayüzde ve kodda kullanılan her Türkçe metnin İngilizcesi olmalı.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (mut sources, mut texts) = (Vec::new(), Vec::new());
    files(&root.join("src"), &mut sources);
    files(&root.join("crates/window"), &mut sources);
    for s in &sources {
        for call in ["App.t(", " tr(", "(tr(", "&tr(", " trf(", "(trf(", "&trf("] {
            texts.extend(literals(s, call));
        }
    }
    texts.extend(BASIC.iter().chain(MEDIA).chain(ADVANCED).map(|o| o.1.to_owned()));
    texts.extend(PRESETS.iter().map(|p| p.2.to_owned()));
    texts.extend(LED.iter().flat_map(|l| [l.0.to_owned(), l.1.to_owned()]));
    assert!(texts.len() > 150, "{}", texts.len());
    // İki dilde aynı yazılanlar.
    let same = |t: &str| t.is_ascii() || t == "%1 %2";
    let missing: Vec<_> = texts.iter().filter(|t| !same(t) && tr(t) == t.as_str()).collect();
    assert!(missing.is_empty(), "sözlükte yok: {missing:#?}");
    set_language(Language::Turkish);

    assert_eq!(choose("en", "tr_TR.UTF-8"), Language::English);
    assert_eq!(choose("tr", "en_US.UTF-8"), Language::Turkish);
    assert_eq!(choose("", "en_US.UTF-8"), Language::English);
    assert_eq!(choose("", "de_DE.UTF-8"), Language::Turkish);
}
