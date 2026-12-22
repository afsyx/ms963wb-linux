// SPDX-License-Identifier: AGPL-3.0-only
//! Uygulamanın tanıdığı tuş kodları ve adları (bölüm 6).

/// Tuş kodu ve gösterilen adı.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyCode {
    /// 8 bitlik kod (HID klavye kodu veya cihaza özel fare kodu).
    pub code: u8,
    /// Gösterilen ad.
    pub name: &'static str,
}

const fn k(code: u8, name: &'static str) -> KeyCode {
    KeyCode { code, name }
}

static KEY_TABLE: &[KeyCode] = &[
    k(0x04, "A"),
    k(0x05, "B"),
    k(0x06, "C"),
    k(0x07, "D"),
    k(0x08, "E"),
    k(0x09, "F"),
    k(0x0A, "G"),
    k(0x0B, "H"),
    k(0x0C, "I"),
    k(0x0D, "J"),
    k(0x0E, "K"),
    k(0x0F, "L"),
    k(0x10, "M"),
    k(0x11, "N"),
    k(0x12, "O"),
    k(0x13, "P"),
    k(0x14, "Q"),
    k(0x15, "R"),
    k(0x16, "S"),
    k(0x17, "T"),
    k(0x18, "U"),
    k(0x19, "V"),
    k(0x1A, "W"),
    k(0x1B, "X"),
    k(0x1C, "Y"),
    k(0x1D, "Z"),
    k(0x1E, "1"),
    k(0x1F, "2"),
    k(0x20, "3"),
    k(0x21, "4"),
    k(0x22, "5"),
    k(0x23, "6"),
    k(0x24, "7"),
    k(0x25, "8"),
    k(0x26, "9"),
    k(0x27, "0"),
    k(0x28, "Enter"),
    k(0x29, "Esc"),
    k(0x2A, "Backspace"),
    k(0x2B, "Tab"),
    k(0x2C, "Space"),
    k(0x2D, "-"),
    k(0x2E, "="),
    k(0x2F, "["),
    k(0x30, "]"),
    k(0x31, "\\"),
    k(0x33, ";"),
    k(0x34, "'"),
    k(0x35, "`"),
    k(0x36, ","),
    k(0x37, "."),
    k(0x38, "/"),
    k(0x39, "CapsLock"),
    k(0x3A, "F1"),
    k(0x3B, "F2"),
    k(0x3C, "F3"),
    k(0x3D, "F4"),
    k(0x3E, "F5"),
    k(0x3F, "F6"),
    k(0x40, "F7"),
    k(0x41, "F8"),
    k(0x42, "F9"),
    k(0x43, "F10"),
    k(0x44, "F11"),
    k(0x45, "F12"),
    k(0x46, "PrintScreen"),
    k(0x47, "ScrollLock"),
    k(0x48, "Pause"),
    k(0x49, "Insert"),
    k(0x4A, "Home"),
    k(0x4B, "PageUp"),
    k(0x4C, "Delete"),
    k(0x4D, "End"),
    k(0x4E, "PageDown"),
    k(0x4F, "Right"),
    k(0x50, "Left"),
    k(0x51, "Down"),
    k(0x52, "Up"),
    k(0x53, "NumLock"),
    k(0x54, "Num/"),
    k(0x55, "Num*"),
    k(0x56, "Num-"),
    k(0x57, "Num+"),
    k(0x58, "NumEnter"),
    k(0x59, "Num1"),
    k(0x5A, "Num2"),
    k(0x5B, "Num3"),
    k(0x5C, "Num4"),
    k(0x5D, "Num5"),
    k(0x5E, "Num6"),
    k(0x5F, "Num7"),
    k(0x60, "Num8"),
    k(0x61, "Num9"),
    k(0x62, "Num0"),
    k(0x63, "Num."),
    k(0x65, "Menu"),
    k(0x68, "F13"),
    k(0x69, "F14"),
    k(0x6A, "F15"),
    k(0x6B, "F16"),
    k(0x6C, "F17"),
    k(0x6D, "F18"),
    k(0x6E, "F19"),
    k(0x6F, "F20"),
    k(0x70, "F21"),
    k(0x71, "F22"),
    k(0x72, "F23"),
    k(0x73, "F24"),
    k(0xE0, "LeftCtrl"),
    k(0xE1, "LeftShift"),
    k(0xE2, "LeftAlt"),
    k(0xE3, "LeftWin"),
    k(0xE4, "RightCtrl"),
    k(0xE5, "RightShift"),
    k(0xE6, "RightAlt"),
    k(0xE7, "RightWin"),
    k(0xF0, "MouseLeft"),
    k(0xF1, "MouseRight"),
    k(0xF2, "MouseMiddle"),
];

/// Tanınan tuşlar, belgedeki sırayla.
pub fn key_table() -> &'static [KeyCode] {
    KEY_TABLE
}

/// Kodun adı; tabloda yoksa `HID_0X` + iki haneli büyük onaltılık.
pub fn key_name(code: u8) -> String {
    match KEY_TABLE.iter().find(|k| k.code == code) {
        Some(k) => k.name.to_string(),
        None => format!("HID_0X{code:02X}"),
    }
}

/// Addan kod (büyük/küçük harf duyarlı tam eşleşme, yalnız tablodaki adlar).
pub fn key_from_name(name: &str) -> Option<u8> {
    KEY_TABLE.iter().find(|k| k.name == name).map(|k| k.code)
}

/// Kod tabloda var mı.
pub fn is_known_key(code: u8) -> bool {
    KEY_TABLE.iter().any(|k| k.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_size_and_order() {
        let t = key_table();
        assert_eq!(t.len(), 119);
        assert_eq!(t[0], KeyCode { code: 0x04, name: "A" });
        assert_eq!(t[t.len() - 1], KeyCode { code: 0xF2, name: "MouseMiddle" });
        for w in t.windows(2) {
            assert!(w[0].code < w[1].code, "{:?} {:?}", w[0], w[1]);
        }
    }

    #[test]
    fn names_are_unique() {
        let t = key_table();
        for (i, a) in t.iter().enumerate() {
            for b in &t[i + 1..] {
                assert_ne!(a.name, b.name);
            }
        }
    }

    #[test]
    fn sample_names() {
        assert_eq!(key_name(0x04), "A");
        assert_eq!(key_name(0x1D), "Z");
        assert_eq!(key_name(0x1E), "1");
        assert_eq!(key_name(0x27), "0");
        assert_eq!(key_name(0x2C), "Space");
        assert_eq!(key_name(0x31), "\\");
        assert_eq!(key_name(0x35), "`");
        assert_eq!(key_name(0x45), "F12");
        assert_eq!(key_name(0x4F), "Right");
        assert_eq!(key_name(0x62), "Num0");
        assert_eq!(key_name(0x63), "Num.");
        assert_eq!(key_name(0x65), "Menu");
        assert_eq!(key_name(0x68), "F13");
        assert_eq!(key_name(0x73), "F24");
        assert_eq!(key_name(0xE3), "LeftWin");
        assert_eq!(key_name(0xE7), "RightWin");
        assert_eq!(key_name(0xF0), "MouseLeft");
        assert_eq!(key_name(0xF2), "MouseMiddle");
    }

    #[test]
    fn unknown_names() {
        assert_eq!(key_name(0x7F), "HID_0X7F");
        assert_eq!(key_name(0x00), "HID_0X00");
        assert_eq!(key_name(0x32), "HID_0X32");
        assert_eq!(key_name(0x64), "HID_0X64");
        assert_eq!(key_name(0x66), "HID_0X66");
        assert_eq!(key_name(0x67), "HID_0X67");
        assert_eq!(key_name(0xAB), "HID_0XAB");
        assert_eq!(key_name(0xF3), "HID_0XF3");
    }

    #[test]
    fn from_name_exact() {
        assert_eq!(key_from_name("A"), Some(0x04));
        assert_eq!(key_from_name("Num."), Some(0x63));
        assert_eq!(key_from_name("\\"), Some(0x31));
        assert_eq!(key_from_name("MouseRight"), Some(0xF1));
        assert_eq!(key_from_name("a"), None);
        assert_eq!(key_from_name("enter"), None);
        assert_eq!(key_from_name(" A"), None);
        assert_eq!(key_from_name(""), None);
        assert_eq!(key_from_name("HID_0X7F"), None);
    }

    #[test]
    fn name_round_trip() {
        for k in key_table() {
            assert_eq!(key_from_name(&key_name(k.code)), Some(k.code));
        }
    }

    #[test]
    fn known_keys() {
        assert!(is_known_key(0x04));
        assert!(is_known_key(0x73));
        assert!(is_known_key(0xE0));
        assert!(is_known_key(0xF2));
        assert!(!is_known_key(0x00));
        assert!(!is_known_key(0x03));
        assert!(!is_known_key(0x32));
        assert!(!is_known_key(0x64));
        assert!(!is_known_key(0x66));
        assert!(!is_known_key(0x74));
        assert!(!is_known_key(0xE8));
        assert!(!is_known_key(0xF3));
        let known = (0u16..=255).filter(|&c| is_known_key(c as u8)).count();
        assert_eq!(known, 119);
    }
}
