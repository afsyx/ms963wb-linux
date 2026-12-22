// SPDX-License-Identifier: AGPL-3.0-only
//! Havit MS963WB fare yapılandırma protokolü (USB HID).
//!
//! Bu kitaplık yalnız `std` kullanır ve `unsafe` içermez. USB erişimi
//! [`Transport`] arayüzü üzerinden uygulamaya bırakılır; kitaplık paketleri
//! kurar, bekleme sürelerini belirler ve cihaz yanıtlarını çözer.

#![forbid(unsafe_code)]

mod button;
mod error;
mod keys;
mod macros;
mod packets;
mod sequence;
mod status;
mod transport;

#[cfg(test)]
mod mock;

pub use button::{
    ButtonBinding, ButtonFunction, button_code, encode_key_map, hardware_slot, keyboard_combo,
};
pub use error::{ApplyError, BuildError, ReadError};
pub use keys::{KeyCode, is_known_key, key_from_name, key_name, key_table};
pub use macros::{
    EncodedMacro, FILE_KIND_DELAY, FILE_KIND_KEY_DOWN, FILE_KIND_KEY_UP, LoopMode, Macro,
    MacroEvent, decode_macro, encode_macro,
};
pub use packets::{
    Packet, active_stage_packet, decode_dpi, device_dpi_table, dpi_packet, encode_dpi,
    fire_packet, led_packet, polling_packet,
};
pub use sequence::{Settings, Step, StepKind, apply, build_sequence};
pub use status::{
    DPI_REWRITE_MIN_INTERVAL_MS, DeviceStatus, RESET_DPI_TABLE, is_reset_dpi_table, read_status,
};
pub use transport::Transport;

/// USB üretici kimliği (Telink).
pub const VENDOR_ID: u16 = 0x248a;
/// Varyant 0 (kablolu / alıcı).
pub const PRODUCT_ID_WIRED: u16 = 0x5b49;
/// Varyant 1 (`Telink MS963WB`).
pub const PRODUCT_ID_WIRELESS: u16 = 0x5b4a;
/// Yapılandırma arayüzünün HID UsagePage değeri.
pub const CONFIG_USAGE_PAGE: u16 = 0xFF01;
/// Yapılandırma arayüzünün HID Usage değeri.
pub const CONFIG_USAGE: u16 = 0x04;
/// Yapılandırma arayüzünün numarası (`input1`).
pub const CONFIG_INTERFACE: u8 = 1;
/// Tüm raporlarda kullanılan rapor kimliği.
pub const REPORT_ID: u8 = 0x07;
/// Feature raporu uzunluğu (kimlik baytı dahil).
pub const FEATURE_REPORT_SIZE: usize = 8;
/// Output raporu uzunluğu (kimlik baytı dahil).
pub const OUTPUT_REPORT_SIZE: usize = 33;
/// Yapılandırılabilir düğme sayısı.
pub const BUTTON_COUNT: usize = 6;
/// DPI kademe sayısı.
pub const DPI_STAGE_COUNT: usize = 6;
/// Tuş haritası boyutu (16 adet 32 bitlik kayıt).
pub const KEY_MAP_SIZE: usize = 64;
/// Makro tamponu boyutu.
pub const MACRO_BUFFER_SIZE: usize = 288;
/// Makro tamponuna sığan en fazla olay kaydı.
pub const MAX_MACRO_RECORDS: usize = 71;

/// Tuş kombinasyonu değiştirici bitleri (`ButtonBinding::modifiers`).
pub mod modifier {
    /// Ctrl
    pub const CTRL: u8 = 0x01;
    /// Shift
    pub const SHIFT: u8 = 0x02;
    /// Alt
    pub const ALT: u8 = 0x04;
    /// Win
    pub const WIN: u8 = 0x08;
}

/// Feature komut baytları (`B1`).
pub mod cmd {
    /// Yazma oturumu başlat.
    pub const BEGIN_WRITE: u8 = 0xF5;
    /// Polling hızı yaz.
    pub const SET_POLLING: u8 = 0x01;
    /// Aktif DPI kademesi yaz.
    pub const SET_ACTIVE_STAGE: u8 = 0x02;
    /// LED efekti yaz.
    pub const SET_LED: u8 = 0x03;
    /// DPI tablosu yaz.
    pub const SET_DPI: u8 = 0x04;
    /// Tuş haritası parça başlığı.
    pub const KEY_MAP_HEADER: u8 = 0x05;
    /// Fire hızı yaz.
    pub const SET_FIRE: u8 = 0x06;
    /// Makro parça başlığı.
    pub const MACRO_HEADER: u8 = 0x07;
    /// Flash belleğe kaydet.
    pub const COMMIT: u8 = 0xFA;
    /// Firmware sürümü oku.
    pub const GET_FIRMWARE: u8 = 0x80;
    /// Polling hızı oku.
    pub const GET_POLLING: u8 = 0x81;
    /// Aktif DPI kademesi oku.
    pub const GET_ACTIVE_STAGE: u8 = 0x82;
    /// LED efekti oku.
    pub const GET_LED: u8 = 0x83;
    /// DPI tablosu oku.
    pub const GET_DPI: u8 = 0x84;
    /// Fire hızı oku.
    pub const GET_FIRE: u8 = 0x86;
}

/// USB denetim aktarımı ayrıntıları (bölüm 7.9). Bir [`Transport`]
/// uygulaması yazarken yardımcı olur; kitaplığın kendisi kullanmaz.
pub mod usb {
    /// `SET_REPORT` için `bmRequestType`.
    pub const SET_REPORT_REQUEST_TYPE: u8 = 0x21;
    /// `SET_REPORT` için `bRequest`.
    pub const SET_REPORT: u8 = 0x09;
    /// `GET_REPORT` için `bmRequestType`.
    pub const GET_REPORT_REQUEST_TYPE: u8 = 0xA1;
    /// `GET_REPORT` için `bRequest`.
    pub const GET_REPORT: u8 = 0x01;
    /// Output rapor türü.
    pub const REPORT_TYPE_OUTPUT: u8 = 2;
    /// Feature rapor türü.
    pub const REPORT_TYPE_FEATURE: u8 = 3;
    /// `wIndex` (yapılandırma arayüzü).
    pub const W_INDEX: u16 = crate::CONFIG_INTERFACE as u16;
    /// Denetim aktarımı zaman aşımı.
    pub const TIMEOUT_MS: u32 = 1500;

    /// `wValue = (tür << 8) | rapor kimliği`.
    pub fn w_value(report_type: u8, report_id: u8) -> u16 {
        ((report_type as u16) << 8) | report_id as u16
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn w_value_layout() {
            assert_eq!(w_value(REPORT_TYPE_FEATURE, crate::REPORT_ID), 0x0307);
            assert_eq!(w_value(REPORT_TYPE_OUTPUT, crate::REPORT_ID), 0x0207);
            assert_eq!(W_INDEX, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_spec() {
        assert_eq!(VENDOR_ID, 0x248a);
        assert_eq!(PRODUCT_ID_WIRED, 0x5b49);
        assert_eq!(PRODUCT_ID_WIRELESS, 0x5b4a);
        assert_eq!(CONFIG_USAGE_PAGE, 0xFF01);
        assert_eq!(CONFIG_USAGE, 0x04);
        assert_eq!(CONFIG_INTERFACE, 1);
        assert_eq!(REPORT_ID, 0x07);
        assert_eq!(FEATURE_REPORT_SIZE, 8);
        assert_eq!(OUTPUT_REPORT_SIZE, 33);
        assert_eq!(BUTTON_COUNT, 6);
        assert_eq!(DPI_STAGE_COUNT, 6);
        assert_eq!(KEY_MAP_SIZE, 64);
        assert_eq!(MACRO_BUFFER_SIZE, 288);
        assert_eq!(MAX_MACRO_RECORDS, 71);
        assert_eq!(4 + MAX_MACRO_RECORDS * 4, MACRO_BUFFER_SIZE);
    }

    #[test]
    fn extension_api_from_root() {
        assert_eq!(crate::MacroEvent::KeyDown(4).to_file(), (FILE_KIND_KEY_DOWN, 4));
        assert_eq!(crate::MacroEvent::from_file(FILE_KIND_KEY_UP, 4), Some(MacroEvent::KeyUp(4)));
        assert_eq!(FILE_KIND_DELAY, 160);
        assert_eq!(
            crate::keyboard_combo(&ButtonBinding::new(ButtonFunction::Copy)),
            Some((modifier::CTRL, 0x06))
        );
        assert_eq!(crate::Settings::factory().fire_ms, 40);
        assert_eq!(crate::StepKind::Commit.command(), Some(cmd::COMMIT));
    }

    #[test]
    fn modifier_bits() {
        assert_eq!(modifier::CTRL, 0x01);
        assert_eq!(modifier::SHIFT, 0x02);
        assert_eq!(modifier::ALT, 0x04);
        assert_eq!(modifier::WIN, 0x08);
    }
}
