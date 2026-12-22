// SPDX-License-Identifier: AGPL-3.0-only
//! Klavye atanmış düğmelerin `havit-hold` yardımcısına devri: evdev düğmesi -> Linux tuş kodları.
use std::path::Path;

use crate::protocol::{self, ButtonFunction};
use crate::types::{BUTTON_COUNT, Binding, Profile, modifier};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldEntry {
    pub button: u16,
    pub keys: Vec<u16>,
}

/// USB HID klavye kodu -> Linux `KEY_*` (input-event-codes.h; çekirdek ABI'si, sabit).
pub fn linux_key(hid: u8) -> Option<u16> {
    const LETTERS: [u16; 26] =
        [30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44];
    // 0x46 PrintScreen .. 0x63 Num.
    const NAV_PAD: [u16; 30] = [
        99, 70, 119, 110, 102, 104, 111, 107, 109, 106, 105, 108, 103, 69, 98, 55, 74, 78, 96, 79, 80, 81, 75, 76, 77,
        71, 72, 73, 82, 83,
    ];
    let h = hid as u16;
    Some(match hid {
        0x04..=0x1D => LETTERS[(hid - 0x04) as usize],
        0x1E..=0x27 => h - 0x1E + 2,
        0x28 => 28,
        0x29 => 1,
        0x2A => 14,
        0x2B => 15,
        0x2C => 57,
        0x2D => 12,
        0x2E => 13,
        0x2F => 26,
        0x30 => 27,
        0x31 => 43,
        0x33..=0x35 => h - 0x33 + 39,
        0x36..=0x38 => h - 0x36 + 51,
        0x39 => 58,
        0x3A..=0x43 => h - 0x3A + 59,
        0x44 | 0x45 => h - 0x44 + 87,
        0x46..=0x63 => NAV_PAD[(hid - 0x46) as usize],
        0x65 => 127,
        0x68..=0x73 => h - 0x68 + 183,
        _ => return None,
    })
}

pub fn linux_modifiers(mods: u8) -> Vec<u16> {
    [(modifier::CTRL, 29), (modifier::SHIFT, 42), (modifier::ALT, 56), (modifier::WIN, 125)]
        .iter()
        .filter(|(m, _)| mods & m != 0)
        .map(|(_, k)| *k)
        .collect()
}

/// Sol tık firmware'de kalır; DPI düğmesi evdev düğmesi üretmez.
pub fn evdev_button(ui: usize) -> Option<u16> {
    match ui {
        1 => Some(0x111),
        2 => Some(0x112),
        3 => Some(0x114), // İleri: BTN_EXTRA
        4 => Some(0x113), // Geri: BTN_SIDE
        _ => None,
    }
}

fn entry_for(ui: usize, b: &Binding) -> Option<HoldEntry> {
    let button = evdev_button(ui)?;
    let (mods, key) = protocol::keyboard_combo(&b.to_protocol())?;
    let mut keys = linux_modifiers(mods);
    if key != 0 {
        keys.push(linux_key(key)?);
    }
    (!keys.is_empty()).then_some(HoldEntry { button, keys })
}

pub fn from_profile(p: &Profile) -> Vec<HoldEntry> {
    p.buttons.iter().enumerate().filter_map(|(i, b)| entry_for(i, b)).collect()
}

/// Yardımcıya devredilen düğmeler fareye normal işlevleriyle yazılır.
pub fn firmware_profile(p: &Profile) -> Profile {
    let mut out = p.clone();
    for i in 0..BUTTON_COUNT {
        if entry_for(i, &p.buttons[i]).is_some() {
            out.buttons[i] = Binding::new(match i {
                1 => ButtonFunction::RightClick,
                2 => ButtonFunction::MiddleClick,
                3 => ButtonFunction::Forward,
                _ => ButtonFunction::Backward,
            });
        }
    }
    out
}

pub fn save(path: &Path, entries: &[HoldEntry]) -> std::io::Result<()> {
    let mut text = String::from("[Hold]\n");
    for e in entries {
        let keys: Vec<String> = e.keys.iter().map(u16::to_string).collect();
        text.push_str(&format!("{}={}\n", e.button, keys.join(",")));
    }
    crate::ini::write_atomic(path, text.as_bytes())
}
