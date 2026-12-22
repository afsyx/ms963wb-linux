// SPDX-License-Identifier: AGPL-3.0-only
//! Düğme atamalarının listelenen seçenekleri ve adları.
use crate::i18n::{tr, trf};
use crate::model::Model;
use crate::protocol::{ButtonFunction as F, key_name};
use crate::types::{Binding, modifier};

pub const BASIC: &[(F, &str)] = &[
    (F::LeftClick, "Sol Tık"),
    (F::RightClick, "Sağ Tık"),
    (F::MiddleClick, "Orta Tık"),
    (F::Forward, "İleri"),
    (F::Backward, "Geri"),
    (F::ScrollUp, "Yukarı Kaydır"),
    (F::ScrollDown, "Aşağı Kaydır"),
    (F::DpiUp, "DPI +"),
    (F::DpiDown, "DPI -"),
    (F::DpiCycle, "DPI Döngüsü"),
    (F::Fire, "Ateş (Seri Tık)"),
    (F::Disable, "Tuşu Devre Dışı Bırak"),
];

pub const MEDIA: &[(F, &str)] = &[
    (F::MediaPlay, "Oynat / Duraklat"),
    (F::MediaStop, "Durdur"),
    (F::MediaPrev, "Önceki Parça"),
    (F::MediaNext, "Sonraki Parça"),
    (F::VolumeUp, "Ses +"),
    (F::VolumeDown, "Ses -"),
    (F::VolumeMute, "Sessiz"),
    (F::MediaPlayer, "Medya Oynatıcı"),
];

pub const ADVANCED: &[(F, &str)] = &[
    (F::Cut, "Kes (Ctrl+X)"),
    (F::Copy, "Kopyala (Ctrl+C)"),
    (F::Paste, "Yapıştır (Ctrl+V)"),
    (F::Undo, "Geri Al (Ctrl+Z)"),
    (F::SelectAll, "Tümünü Seç (Ctrl+A)"),
    (F::Find, "Bul (Ctrl+F)"),
    (F::NewDoc, "Yeni (Ctrl+N)"),
    (F::Print, "Yazdır (Ctrl+P)"),
    (F::Save, "Kaydet (Ctrl+S)"),
    (F::CloseWindow, "Pencereyi Kapat (Alt+F4)"),
    (F::LockPc, "Bilgisayarı Kilitle (Win+L)"),
    (F::RunDialog, "Çalıştır (Win+R)"),
    (F::ShowDesktop, "Masaüstünü Göster (Win+D)"),
    (F::WinKey, "Win Tuşu"),
    (F::MinimizeAll, "Tümünü Küçült (Win+M)"),
    (F::AltTab, "Uygulama Değiştir (Alt+Tab)"),
    (F::WinSearch, "Arama (Win+Q)"),
    (F::ZoomIn, "Yakınlaştır (Win++)"),
    (F::ZoomOut, "Uzaklaştır (Win+-)"),
];

const CAS: u8 = modifier::CTRL | modifier::ALT | modifier::SHIFT;

/// (değiştiriciler, tuş, ad). F24'ten geriye sıralı; F13..F16 kullanıcının başka işleri için sona kalır.
pub const PRESETS: &[(u8, u8, &str)] = &[
    (0, 0x73, "F24 (Önerilen - KDE/KWin)"),
    (0, 0x72, "F23 (Önerilen - KDE/KWin)"),
    (0, 0x71, "F22"),
    (0, 0x70, "F21"),
    (0, 0x6F, "F20"),
    (0, 0x6E, "F19"),
    (0, 0x6D, "F18"),
    (0, 0x6C, "F17"),
    (0, 0x6B, "F16"),
    (0, 0x6A, "F15"),
    (0, 0x69, "F14"),
    (0, 0x68, "F13"),
    (CAS, 0x45, "Yedek: Ctrl + Alt + Shift + F12"),
    (CAS, 0x44, "Yedek: Ctrl + Alt + Shift + F11"),
    (CAS, 0x43, "Yedek: Ctrl + Alt + Shift + F10"),
    (CAS, 0x42, "Yedek: Ctrl + Alt + Shift + F9"),
];

pub const LED: &[(&str, &str)] = &[
    ("Neon (Varsayılan)", "Renkler art arda hızlıca akar."),
    ("Breathing (Nefes)", "Işık nefes alır gibi yavaşça artıp azalır."),
    ("Flicker (Titreşim)", "Renkler yavaşça tek tek akar."),
    ("Flow Water (Akış)", "Tek renk dolar, sonra azalıp bir sonraki renge geçer."),
    ("Ambilight", "Renkler arasında yavaş geçiş yapar."),
    ("Kapalı", "Tüm LED aydınlatmasını kapatır (pil tasarrufu sağlar)."),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Basic,
    Combo,
    Media,
    Advanced,
    Macro,
    Preset,
}

pub fn index_of(options: &[(F, &str)], b: &Binding) -> Option<usize> {
    options.iter().position(|(f, _)| b.is(*f))
}

pub fn preset_index(b: &Binding) -> Option<usize> {
    PRESETS.iter().position(|(m, k, _)| *m == b.modifiers && *k == b.key)
}

pub fn category(b: &Binding) -> Category {
    if b.is(F::KeyCombo) {
        if preset_index(b).is_some() { Category::Preset } else { Category::Combo }
    } else if b.is(F::Macro) {
        Category::Macro
    } else if index_of(MEDIA, b).is_some() {
        Category::Media
    } else if index_of(ADVANCED, b).is_some() {
        Category::Advanced
    } else {
        Category::Basic
    }
}

pub fn button_name(i: usize) -> &'static str {
    const NAMES: [&str; 6] =
        ["1. Sol Tık", "2. Sağ Tık", "3. Orta Tık", "4. İleri (Yan Ön)", "5. Geri (Yan Arka)", "6. DPI Tuşu"];
    tr(NAMES[i])
}

pub fn combo(modifiers: u8, key: u8) -> String {
    let mut parts: Vec<String> =
        [(modifier::CTRL, "Ctrl"), (modifier::SHIFT, "Shift"), (modifier::ALT, "Alt"), (modifier::WIN, "Win")]
            .iter()
            .filter(|(m, _)| modifiers & m != 0)
            .map(|(_, n)| (*n).to_owned())
            .collect();
    if key != 0 {
        parts.push(key_name(key));
    }
    if parts.is_empty() { tr("(Atanmamış)").to_owned() } else { parts.join(" + ") }
}

pub fn describe(b: &Binding, model: &Model) -> String {
    if b.is(F::KeyCombo) {
        let text = combo(b.modifiers, b.key);
        let kde = b.modifiers == 0 && (0x68..=0x73).contains(&b.key);
        return trf(if kde { "KDE Tuşu: %1" } else { "Kombinasyon: %1" }, &[&text]);
    }
    if b.is(F::Macro) {
        return match model.find_macro(b.macro_id) {
            Some(m) => trf("Makro: %1", &[&m.name]),
            None => tr("Makro: (Seçilmedi)").to_owned(),
        };
    }
    for options in [BASIC, MEDIA, ADVANCED] {
        if let Some(i) = index_of(options, b) {
            return tr(options[i].1).to_owned();
        }
    }
    trf("Özel (0x%1)", &[&format!("{:02x}", b.func)])
}
