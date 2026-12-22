// SPDX-License-Identifier: AGPL-3.0-only
//! Pencereye gelen klavye olaylarının tuş koduna çevrilmesi (kayıt ve kombinasyon yakalama için).
//! Sayılar Qt'nin herkese açık `Qt::Key` ve `Qt::KeyboardModifier` değerleridir.
use crate::protocol::key_from_name;
use crate::types::modifier;

pub const ESCAPE: i32 = 0x0100_0000;
const KEYPAD_ENTER: i32 = 0x0100_0005;
const F1: i32 = 0x0100_0030;
const F24: i32 = F1 + 23;

const SHIFT: i32 = 0x0200_0000;
const CONTROL: i32 = 0x0400_0000;
const ALT: i32 = 0x0800_0000;
const META: i32 = 0x1000_0000;
const KEYPAD: i32 = 0x2000_0000;

/// Karakterin tuş takımından gelip gelmediğine bakılmaz: "5" her zaman ana sıradaki 5'tir.
/// Yalnız tuş takımının Enter'ı ayrıdır; "*" ve "+" ana sırada tek başına bulunmadığından tuş takımına gider.
/// Shift+Tab (Backtab) odak geri almadır, tuş sayılmaz.
pub fn key_code(key: i32, keypad: bool) -> Option<u8> {
    let name: String = match key {
        0x20 => "Space".into(),
        0x2A => "Num*".into(),
        0x2B => "Num+".into(),
        0x21..=0xFFFF => char::from_u32(key as u32)?.to_string(),
        KEYPAD_ENTER => "NumEnter".into(),
        F1..=F24 => format!("F{}", key - F1 + 1),
        _ => match named(key)? {
            "Enter" if keypad => "NumEnter".into(),
            n => n.into(),
        },
    };
    key_from_name(&name)
}

fn named(key: i32) -> Option<&'static str> {
    Some(match key {
        0x0100_0000 => "Esc",
        0x0100_0001 => "Tab",
        0x0100_0003 => "Backspace",
        0x0100_0004 => "Enter",
        0x0100_0006 => "Insert",
        0x0100_0007 => "Delete",
        0x0100_0008 => "Pause",
        0x0100_0009 => "PrintScreen",
        0x0100_0010 => "Home",
        0x0100_0011 => "End",
        0x0100_0012 => "Left",
        0x0100_0013 => "Up",
        0x0100_0014 => "Right",
        0x0100_0015 => "Down",
        0x0100_0016 => "PageUp",
        0x0100_0017 => "PageDown",
        0x0100_0020 => "LeftShift",
        0x0100_0021 => "LeftCtrl",
        0x0100_0022 => "LeftWin",
        0x0100_0023 => "LeftAlt",
        0x0100_0024 => "CapsLock",
        0x0100_0025 => "NumLock",
        0x0100_0026 => "ScrollLock",
        0x0100_000A => "PrintScreen", // SysReq (Alt+PrintScreen)
        0x0100_0053 | 0x0100_0054 => "LeftWin",
        0x0100_0055 => "Menu",
        0x0100_1103 => "RightAlt",
        _ => return None,
    })
}

/// Tuşun kendisi değiştiriciyse biti. AltGr değiştirici sayılmaz.
pub fn modifier_bit(key: i32) -> Option<u8> {
    match named(key)? {
        "LeftCtrl" => Some(modifier::CTRL),
        "LeftShift" => Some(modifier::SHIFT),
        "LeftAlt" => Some(modifier::ALT),
        "LeftWin" => Some(modifier::WIN),
        _ => None,
    }
}

pub fn modifier_mask(modifiers: i32) -> u8 {
    [(CONTROL, modifier::CTRL), (SHIFT, modifier::SHIFT), (ALT, modifier::ALT), (META, modifier::WIN)]
        .iter()
        .filter(|(m, _)| modifiers & m != 0)
        .fold(0, |mask, (_, bit)| mask | bit)
}

pub fn is_keypad(modifiers: i32) -> bool {
    modifiers & KEYPAD != 0
}
