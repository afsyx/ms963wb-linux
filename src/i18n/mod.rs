// SPDX-License-Identifier: AGPL-3.0-only
//! İki dilli arayüz metinleri. Kaynak dil Türkçedir.
mod dictionary;

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Turkish,
    English,
}

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set_language(lang: Language) {
    ENGLISH.store(lang == Language::English, Ordering::Relaxed);
}

pub fn language() -> Language {
    if ENGLISH.load(Ordering::Relaxed) { Language::English } else { Language::Turkish }
}

fn map() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| dictionary::ENTRIES.iter().copied().collect())
}

pub fn dictionary_size() -> usize {
    map().len()
}

/// Metnin geçerli dildeki karşılığı (sözlükte yoksa kendisi).
pub fn tr(text: &str) -> &str {
    if language() == Language::English { map().get(text).copied().unwrap_or(text) } else { text }
}

/// `tr` + `%1`..`%9` yer tutucuları. Eklenen değerin içindeki `%n` yeniden yorumlanmaz.
pub fn trf(text: &str, args: &[&dyn std::fmt::Display]) -> String {
    fill(tr(text), args)
}

pub fn fill(text: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::with_capacity(text.len() + 32);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%'
            && let Some(n) = chars.peek().and_then(|d| d.to_digit(10))
            && n >= 1
            && let Some(arg) = args.get(n as usize - 1)
        {
            out.push_str(&arg.to_string());
            chars.next();
            continue;
        }
        out.push(c);
    }
    out
}

/// Kayıtlı dil kodu ("tr"/"en") yoksa sistem dili İngilizceyse İngilizce, değilse Türkçe.
pub fn choose(saved: &str, system_locale: &str) -> Language {
    match saved {
        "en" => Language::English,
        "tr" => Language::Turkish,
        _ if system_locale.to_ascii_lowercase().starts_with("en") => Language::English,
        _ => Language::Turkish,
    }
}
