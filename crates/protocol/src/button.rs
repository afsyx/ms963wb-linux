// SPDX-License-Identifier: AGPL-3.0-only
//! Düğme işlevleri, 32 bitlik düğme kodları ve 64 baytlık tuş haritası.

use std::collections::BTreeMap;

use crate::{BUTTON_COUNT, KEY_MAP_SIZE};

/// Belgedeki her `funcId` için bir düğme işlevi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonFunction {
    LeftClick,
    RightClick,
    MiddleClick,
    Backward,
    Forward,
    ScrollUp,
    ScrollDown,
    DpiUp,
    DpiDown,
    DpiCycle,
    Fire,
    Disable,
    KeyCombo,
    Macro,
    MediaPlay,
    MediaStop,
    MediaPrev,
    MediaNext,
    VolumeUp,
    VolumeDown,
    VolumeMute,
    MediaPlayer,
    Cut,
    Copy,
    Paste,
    Undo,
    SelectAll,
    Find,
    NewDoc,
    Print,
    Save,
    CloseWindow,
    LockPc,
    RunDialog,
    ShowDesktop,
    WinKey,
    MinimizeAll,
    AltTab,
    WinSearch,
    ZoomIn,
    ZoomOut,
}

impl ButtonFunction {
    /// Bütün işlevler.
    pub const ALL: &'static [ButtonFunction] = &[
        Self::LeftClick,
        Self::RightClick,
        Self::MiddleClick,
        Self::Backward,
        Self::Forward,
        Self::ScrollUp,
        Self::ScrollDown,
        Self::DpiUp,
        Self::DpiDown,
        Self::DpiCycle,
        Self::Fire,
        Self::Disable,
        Self::KeyCombo,
        Self::Macro,
        Self::MediaPlay,
        Self::MediaStop,
        Self::MediaPrev,
        Self::MediaNext,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::VolumeMute,
        Self::MediaPlayer,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::Undo,
        Self::SelectAll,
        Self::Find,
        Self::NewDoc,
        Self::Print,
        Self::Save,
        Self::CloseWindow,
        Self::LockPc,
        Self::RunDialog,
        Self::ShowDesktop,
        Self::WinKey,
        Self::MinimizeAll,
        Self::AltTab,
        Self::WinSearch,
        Self::ZoomIn,
        Self::ZoomOut,
    ];

    /// Belgedeki `funcId` değeri.
    pub fn id(self) -> u8 {
        match self {
            Self::LeftClick => 0x01,
            Self::RightClick => 0x02,
            Self::MiddleClick => 0x04,
            Self::Backward => 0x10,
            Self::Forward => 0x08,
            Self::ScrollUp => 0x0B,
            Self::ScrollDown => 0x16,
            Self::DpiUp => 0x8D,
            Self::DpiDown => 0x8A,
            Self::DpiCycle => 0x8B,
            Self::Fire => 0x8F,
            Self::Disable => 0x13,
            Self::KeyCombo => 0x05,
            Self::Macro => 0x06,
            Self::MediaPlay => 0x20,
            Self::MediaStop => 0x21,
            Self::MediaPrev => 0x22,
            Self::MediaNext => 0x23,
            Self::VolumeUp => 0x25,
            Self::VolumeDown => 0x26,
            Self::VolumeMute => 0x27,
            Self::MediaPlayer => 0x28,
            Self::Cut => 0x40,
            Self::Copy => 0x41,
            Self::Paste => 0x42,
            Self::Undo => 0x43,
            Self::SelectAll => 0x44,
            Self::Find => 0x45,
            Self::NewDoc => 0x46,
            Self::Print => 0x47,
            Self::Save => 0x48,
            Self::CloseWindow => 0x51,
            Self::LockPc => 0x52,
            Self::RunDialog => 0x54,
            Self::ShowDesktop => 0x55,
            Self::WinKey => 0x7A,
            Self::MinimizeAll => 0x7B,
            Self::AltTab => 0x7C,
            Self::WinSearch => 0x7D,
            Self::ZoomIn => 0x7E,
            Self::ZoomOut => 0x7F,
        }
    }

    /// `funcId` değerinden işlev; bilinmeyen değerde `None`.
    pub fn from_id(id: u8) -> Option<Self> {
        Self::ALL.iter().copied().find(|f| f.id() == id)
    }

    /// Sabit 32 bitlik kod. Değişken kodlu işlevler (`KeyCombo`, `Macro`,
    /// `Disable`) için `None`.
    fn fixed_code(self) -> Option<u32> {
        let code = match self {
            Self::LeftClick => 0x00F0_0001,
            Self::RightClick => 0x00F1_0001,
            Self::MiddleClick => 0x00F2_0001,
            Self::Backward => 0x00F3_0001,
            Self::Forward => 0x00F4_0001,
            Self::ScrollUp => 0x0001_0004,
            Self::ScrollDown => 0x0002_0004,
            Self::DpiUp => 0x0001_0007,
            Self::DpiDown => 0x0002_0007,
            Self::DpiCycle => 0x0003_0007,
            Self::Fire => 0x0218_F00A,
            Self::MediaPlay => 0x00CD_0003,
            Self::MediaStop => 0x00B7_0003,
            Self::MediaPrev => 0x00B6_0003,
            Self::MediaNext => 0x00B5_0003,
            Self::VolumeUp => 0x00E9_0003,
            Self::VolumeDown => 0x00EA_0003,
            Self::VolumeMute => 0x00E2_0003,
            Self::MediaPlayer => 0x0183_0003,
            Self::Cut => 0x001B_0100,
            Self::Copy => 0x0006_0100,
            Self::Paste => 0x0019_0100,
            Self::Undo => 0x001D_0100,
            Self::SelectAll => 0x0004_0100,
            Self::Find => 0x0009_0100,
            Self::NewDoc => 0x0011_0100,
            Self::Print => 0x0013_0100,
            Self::Save => 0x0016_0100,
            Self::CloseWindow => 0x003D_0400,
            Self::LockPc => 0x000F_0800,
            Self::RunDialog => 0x0015_0800,
            Self::ShowDesktop => 0x0007_0800,
            Self::WinKey => 0x0000_0800,
            Self::MinimizeAll => 0x0010_0800,
            Self::AltTab => 0x002B_0400,
            Self::WinSearch => 0x0014_0800,
            Self::ZoomIn => 0x0057_0800,
            Self::ZoomOut => 0x0056_0800,
            Self::Disable | Self::KeyCombo | Self::Macro => return None,
        };
        Some(code)
    }
}

/// Bir düğmeye yapılan atama.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonBinding {
    /// Atanan işlev.
    pub function: ButtonFunction,
    /// `Macro` işlevinde makro kimliği.
    pub macro_id: u32,
    /// `KeyCombo` işlevinde değiştirici bitleri (bkz. [`crate::modifier`]).
    pub modifiers: u8,
    /// `KeyCombo` işlevinde HID tuş kodu.
    pub key: u8,
    /// `Disable` işlevinde olduğu gibi yazılan 32 bitlik özel kod.
    pub custom_code: u32,
}

impl ButtonBinding {
    /// Diğer alanları sıfır olan atama.
    pub fn new(function: ButtonFunction) -> Self {
        Self {
            function,
            macro_id: 0,
            modifiers: 0,
            key: 0,
            custom_code: 0,
        }
    }
}

/// UI sırasındaki düğmenin donanım slotu. UI 3 ve 4 yer değiştirir.
/// 0..5 dışındaki indeksler olduğu gibi döner.
pub fn hardware_slot(ui_index: usize) -> usize {
    match ui_index {
        3 => 4,
        4 => 3,
        other => other,
    }
}

/// Atamanın 32 bitlik kodu. `macro_slots`: makro kimliği -> donanım makro slotu.
pub fn button_code(binding: &ButtonBinding, macro_slots: &BTreeMap<u32, u8>) -> u32 {
    match binding.function {
        ButtonFunction::KeyCombo => {
            // B0 = 0x00, B1 = değiştiriciler, B2 = HID kodu, B3 = 0x00
            ((binding.key as u32) << 16) | ((binding.modifiers as u32) << 8)
        }
        ButtonFunction::Macro => match macro_slots.get(&binding.macro_id) {
            Some(&slot) => 0x0000_0009 | ((slot as u32) << 16),
            None => 0,
        },
        ButtonFunction::Disable => binding.custom_code,
        other => other.fixed_code().unwrap_or(0),
    }
}

/// Atamanın fareye yazılacak kodu klavye tipiyse (`B0 = 0x00`, `B3 = 0x00`)
/// `(değiştiriciler, tuş)` döner. Hem değiştirici hem tuş 0 ise `None`.
pub fn keyboard_combo(binding: &ButtonBinding) -> Option<(u8, u8)> {
    // Makro kodları (B0 = 0x09) hiçbir zaman klavye tipi değildir; slot
    // haritası sonucu etkilemediği için boş harita yeterlidir.
    let [b0, modifiers, key, b3] = button_code(binding, &BTreeMap::new()).to_le_bytes();
    if b0 != 0x00 || b3 != 0x00 || (modifiers == 0 && key == 0) {
        return None;
    }
    Some((modifiers, key))
}

/// 64 baytlık tuş haritası: 16 adet 32 bitlik LE kayıt, ilk 6'sı kullanılır.
pub fn encode_key_map(
    buttons: &[ButtonBinding; BUTTON_COUNT],
    macro_slots: &BTreeMap<u32, u8>,
) -> [u8; KEY_MAP_SIZE] {
    let mut map = [0u8; KEY_MAP_SIZE];
    for (ui, binding) in buttons.iter().enumerate() {
        let offset = hardware_slot(ui) * 4;
        map[offset..offset + 4].copy_from_slice(&button_code(binding, macro_slots).to_le_bytes());
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modifier;

    fn no_slots() -> BTreeMap<u32, u8> {
        BTreeMap::new()
    }

    fn code(f: ButtonFunction) -> u32 {
        button_code(&ButtonBinding::new(f), &no_slots())
    }

    #[test]
    fn ids_are_unique_and_round_trip() {
        assert_eq!(ButtonFunction::ALL.len(), 41);
        for (i, a) in ButtonFunction::ALL.iter().enumerate() {
            assert_eq!(ButtonFunction::from_id(a.id()), Some(*a));
            for b in &ButtonFunction::ALL[i + 1..] {
                assert_ne!(a.id(), b.id());
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn unknown_id() {
        assert_eq!(ButtonFunction::from_id(0x00), None);
        assert_eq!(ButtonFunction::from_id(0x03), None);
        assert_eq!(ButtonFunction::from_id(0x53), None);
        assert_eq!(ButtonFunction::from_id(0xFF), None);
    }

    #[test]
    fn sample_ids() {
        assert_eq!(ButtonFunction::LeftClick.id(), 0x01);
        assert_eq!(ButtonFunction::Backward.id(), 0x10);
        assert_eq!(ButtonFunction::Forward.id(), 0x08);
        assert_eq!(ButtonFunction::DpiCycle.id(), 0x8B);
        assert_eq!(ButtonFunction::Disable.id(), 0x13);
        assert_eq!(ButtonFunction::ZoomOut.id(), 0x7F);
        assert_eq!(ButtonFunction::from_id(0x8F), Some(ButtonFunction::Fire));
    }

    #[test]
    fn binding_new_zeroes_fields() {
        let b = ButtonBinding::new(ButtonFunction::Macro);
        assert_eq!(b.function, ButtonFunction::Macro);
        assert_eq!((b.macro_id, b.modifiers, b.key, b.custom_code), (0, 0, 0, 0));
    }

    #[test]
    fn fixed_codes_from_spec() {
        use ButtonFunction as F;
        assert_eq!(code(F::LeftClick), 0x00F00001);
        assert_eq!(code(F::RightClick), 0x00F10001);
        assert_eq!(code(F::MiddleClick), 0x00F20001);
        assert_eq!(code(F::Backward), 0x00F30001);
        assert_eq!(code(F::Forward), 0x00F40001);
        assert_eq!(code(F::ScrollUp), 0x00010004);
        assert_eq!(code(F::ScrollDown), 0x00020004);
        assert_eq!(code(F::DpiUp), 0x00010007);
        assert_eq!(code(F::DpiDown), 0x00020007);
        assert_eq!(code(F::DpiCycle), 0x00030007);
        assert_eq!(code(F::Fire), 0x0218F00A);
        assert_eq!(code(F::MediaPlay), 0x00CD0003);
        assert_eq!(code(F::MediaStop), 0x00B70003);
        assert_eq!(code(F::MediaPrev), 0x00B60003);
        assert_eq!(code(F::MediaNext), 0x00B50003);
        assert_eq!(code(F::VolumeUp), 0x00E90003);
        assert_eq!(code(F::VolumeDown), 0x00EA0003);
        assert_eq!(code(F::VolumeMute), 0x00E20003);
        assert_eq!(code(F::MediaPlayer), 0x01830003);
        assert_eq!(code(F::Cut), 0x001B0100);
        assert_eq!(code(F::Copy), 0x00060100);
        assert_eq!(code(F::Paste), 0x00190100);
        assert_eq!(code(F::Undo), 0x001D0100);
        assert_eq!(code(F::SelectAll), 0x00040100);
        assert_eq!(code(F::Find), 0x00090100);
        assert_eq!(code(F::NewDoc), 0x00110100);
        assert_eq!(code(F::Print), 0x00130100);
        assert_eq!(code(F::Save), 0x00160100);
        assert_eq!(code(F::CloseWindow), 0x003D0400);
        assert_eq!(code(F::LockPc), 0x000F0800);
        assert_eq!(code(F::RunDialog), 0x00150800);
        assert_eq!(code(F::ShowDesktop), 0x00070800);
        assert_eq!(code(F::WinKey), 0x00000800);
        assert_eq!(code(F::MinimizeAll), 0x00100800);
        assert_eq!(code(F::AltTab), 0x002B0400);
        assert_eq!(code(F::WinSearch), 0x00140800);
        assert_eq!(code(F::ZoomIn), 0x00570800);
        assert_eq!(code(F::ZoomOut), 0x00560800);
    }

    #[test]
    fn key_combo_code() {
        let mut b = ButtonBinding::new(ButtonFunction::KeyCombo);
        b.modifiers = modifier::CTRL | modifier::SHIFT;
        b.key = 0x04;
        assert_eq!(button_code(&b, &no_slots()), 0x00040300);
        // Ctrl+X, kısayol tablosuyla aynı olmalı
        b.modifiers = modifier::CTRL;
        b.key = 0x1B;
        assert_eq!(button_code(&b, &no_slots()), code(ButtonFunction::Cut));
        // F13, değiştiricisiz
        b.modifiers = 0;
        b.key = 0x68;
        assert_eq!(button_code(&b, &no_slots()).to_le_bytes(), [0x00, 0x00, 0x68, 0x00]);
    }

    #[test]
    fn macro_code_uses_slot() {
        let mut slots = BTreeMap::new();
        slots.insert(42u32, 0u8);
        slots.insert(7u32, 2u8);
        let mut b = ButtonBinding::new(ButtonFunction::Macro);
        b.macro_id = 42;
        assert_eq!(button_code(&b, &slots), 0x00000009);
        b.macro_id = 7;
        assert_eq!(button_code(&b, &slots), 0x00020009);
        assert_eq!(button_code(&b, &slots).to_le_bytes(), [0x09, 0x00, 0x02, 0x00]);
    }

    #[test]
    fn macro_without_slot_is_zero() {
        let mut b = ButtonBinding::new(ButtonFunction::Macro);
        b.macro_id = 99;
        assert_eq!(button_code(&b, &no_slots()), 0);
    }

    #[test]
    fn disable_writes_custom_code() {
        assert_eq!(code(ButtonFunction::Disable), 0);
        let mut b = ButtonBinding::new(ButtonFunction::Disable);
        b.custom_code = 0xDEADBEEF;
        assert_eq!(button_code(&b, &no_slots()), 0xDEADBEEF);
    }

    #[test]
    fn fixed_functions_ignore_extra_fields() {
        let mut b = ButtonBinding::new(ButtonFunction::RightClick);
        b.custom_code = 0x1234;
        b.key = 0x05;
        b.modifiers = 0x0F;
        b.macro_id = 3;
        assert_eq!(button_code(&b, &no_slots()), 0x00F10001);
    }

    #[test]
    fn keyboard_combo_from_key_combo() {
        let mut b = ButtonBinding::new(ButtonFunction::KeyCombo);
        b.modifiers = modifier::CTRL | modifier::ALT;
        b.key = 0x4C;
        assert_eq!(keyboard_combo(&b), Some((0x05, 0x4C)));
        b.modifiers = 0;
        assert_eq!(keyboard_combo(&b), Some((0x00, 0x4C)));
        b.modifiers = modifier::SHIFT;
        b.key = 0;
        assert_eq!(keyboard_combo(&b), Some((0x02, 0x00)));
        b.modifiers = 0;
        assert_eq!(keyboard_combo(&b), None);
    }

    #[test]
    fn keyboard_combo_from_shortcuts() {
        use ButtonFunction as F;
        let combo = |f| keyboard_combo(&ButtonBinding::new(f));
        assert_eq!(combo(F::Cut), Some((modifier::CTRL, 0x1B)));
        assert_eq!(combo(F::Copy), Some((modifier::CTRL, 0x06)));
        assert_eq!(combo(F::Paste), Some((modifier::CTRL, 0x19)));
        assert_eq!(combo(F::Undo), Some((modifier::CTRL, 0x1D)));
        assert_eq!(combo(F::SelectAll), Some((modifier::CTRL, 0x04)));
        assert_eq!(combo(F::Find), Some((modifier::CTRL, 0x09)));
        assert_eq!(combo(F::NewDoc), Some((modifier::CTRL, 0x11)));
        assert_eq!(combo(F::Print), Some((modifier::CTRL, 0x13)));
        assert_eq!(combo(F::Save), Some((modifier::CTRL, 0x16)));
        assert_eq!(combo(F::CloseWindow), Some((modifier::ALT, 0x3D)));
        assert_eq!(combo(F::LockPc), Some((modifier::WIN, 0x0F)));
        assert_eq!(combo(F::RunDialog), Some((modifier::WIN, 0x15)));
        assert_eq!(combo(F::ShowDesktop), Some((modifier::WIN, 0x07)));
        assert_eq!(combo(F::WinKey), Some((modifier::WIN, 0x00)));
        assert_eq!(combo(F::MinimizeAll), Some((modifier::WIN, 0x10)));
        assert_eq!(combo(F::AltTab), Some((modifier::ALT, 0x2B)));
        assert_eq!(combo(F::WinSearch), Some((modifier::WIN, 0x14)));
        assert_eq!(combo(F::ZoomIn), Some((modifier::WIN, 0x57)));
        assert_eq!(combo(F::ZoomOut), Some((modifier::WIN, 0x56)));
    }

    #[test]
    fn keyboard_combo_none_for_other_types() {
        use ButtonFunction as F;
        for f in [
            F::LeftClick,
            F::RightClick,
            F::MiddleClick,
            F::Backward,
            F::Forward,
            F::ScrollUp,
            F::ScrollDown,
            F::DpiUp,
            F::DpiDown,
            F::DpiCycle,
            F::Fire,
            F::MediaPlay,
            F::MediaStop,
            F::MediaPrev,
            F::MediaNext,
            F::VolumeUp,
            F::VolumeDown,
            F::VolumeMute,
            F::MediaPlayer,
            F::Disable,
        ] {
            assert_eq!(keyboard_combo(&ButtonBinding::new(f)), None, "{f:?}");
        }
        // Makro ataması: slot ne olursa olsun klavye tipi değil
        let mut m = ButtonBinding::new(F::Macro);
        m.macro_id = 5;
        m.modifiers = modifier::CTRL;
        m.key = 0x04;
        assert_eq!(keyboard_combo(&m), None);
    }

    #[test]
    fn keyboard_combo_from_custom_code() {
        let mut b = ButtonBinding::new(ButtonFunction::Disable);
        b.custom_code = 0x0006_0100;
        assert_eq!(keyboard_combo(&b), Some((0x01, 0x06)));
        b.custom_code = 0x0106_0100; // B3 != 0
        assert_eq!(keyboard_combo(&b), None);
        b.custom_code = 0x0006_0103; // B0 = 0x03 (multimedya)
        assert_eq!(keyboard_combo(&b), None);
    }

    #[test]
    fn hardware_slots_swap_3_and_4() {
        let slots: Vec<usize> = (0..6).map(hardware_slot).collect();
        assert_eq!(slots, vec![0, 1, 2, 4, 3, 5]);
        assert_eq!(hardware_slot(6), 6);
    }

    #[test]
    fn factory_key_map() {
        use ButtonFunction as F;
        let buttons = [
            ButtonBinding::new(F::LeftClick),
            ButtonBinding::new(F::RightClick),
            ButtonBinding::new(F::MiddleClick),
            ButtonBinding::new(F::Forward),
            ButtonBinding::new(F::Backward),
            ButtonBinding::new(F::DpiCycle),
        ];
        let map = encode_key_map(&buttons, &no_slots());
        let mut expected = [0u8; 64];
        expected[0x00..0x04].copy_from_slice(&[0x01, 0x00, 0xF0, 0x00]);
        expected[0x04..0x08].copy_from_slice(&[0x01, 0x00, 0xF1, 0x00]);
        expected[0x08..0x0C].copy_from_slice(&[0x01, 0x00, 0xF2, 0x00]);
        expected[0x0C..0x10].copy_from_slice(&[0x01, 0x00, 0xF3, 0x00]); // Geri
        expected[0x10..0x14].copy_from_slice(&[0x01, 0x00, 0xF4, 0x00]); // İleri
        expected[0x14..0x18].copy_from_slice(&[0x07, 0x00, 0x03, 0x00]);
        assert_eq!(map, expected);
        assert!(map[24..].iter().all(|&b| b == 0));
    }

    #[test]
    fn key_map_with_macro_and_unknown_macro() {
        use ButtonFunction as F;
        let mut m1 = ButtonBinding::new(F::Macro);
        m1.macro_id = 10;
        let mut m2 = ButtonBinding::new(F::Macro);
        m2.macro_id = 11; // slotu yok
        let buttons = [
            ButtonBinding::new(F::LeftClick),
            ButtonBinding::new(F::RightClick),
            ButtonBinding::new(F::MiddleClick),
            m1,
            m2,
            ButtonBinding::new(F::DpiCycle),
        ];
        let mut slots = BTreeMap::new();
        slots.insert(10, 1u8);
        let map = encode_key_map(&buttons, &slots);
        assert_eq!(&map[0x10..0x14], &[0x09, 0x00, 0x01, 0x00]); // UI 3 -> slot 4
        assert_eq!(&map[0x0C..0x10], &[0, 0, 0, 0]); // UI 4 -> slot 3
    }
}
