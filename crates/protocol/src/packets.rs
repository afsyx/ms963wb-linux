// SPDX-License-Identifier: AGPL-3.0-only
//! Feature/Output paketleri ve DPI kodlaması (bölüm 2, 5, 7.3, 7.4).

use crate::{DPI_STAGE_COUNT, FEATURE_REPORT_SIZE, OUTPUT_REPORT_SIZE, REPORT_ID, cmd};

/// Cihaza gönderilecek rapor (kimlik baytı dahil).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packet {
    /// 8 baytlık Feature raporu.
    Feature([u8; FEATURE_REPORT_SIZE]),
    /// 33 baytlık Output raporu.
    Output([u8; OUTPUT_REPORT_SIZE]),
}

impl Packet {
    /// Raporun baytları.
    pub fn bytes(&self) -> &[u8] {
        match self {
            Packet::Feature(b) => &b[..],
            Packet::Output(b) => &b[..],
        }
    }
}

/// Yazılabilen en büyük LED kodu ve aktif kademe.
pub(crate) const MAX_LED: u8 = 5;
pub(crate) const MAX_STAGE: u8 = 5;
/// Fire ham değerinin yazımdaki üst sınırı.
const MAX_FIRE_RAW_WRITE: u16 = 300;
/// Hiç açık kademe yoksa kullanılan DPI.
const DEFAULT_DPI: u16 = 800;

/// `[07, komut, yük..., 00...]` biçiminde Feature raporu.
pub(crate) fn feature(command: u8, payload: &[u8]) -> [u8; FEATURE_REPORT_SIZE] {
    let mut r = [0u8; FEATURE_REPORT_SIZE];
    r[0] = REPORT_ID;
    r[1] = command;
    r[2..2 + payload.len()].copy_from_slice(payload);
    r
}

/// `[07, veri[0..32]]` biçiminde Output raporu.
pub(crate) fn output(chunk: &[u8]) -> [u8; OUTPUT_REPORT_SIZE] {
    let mut r = [0u8; OUTPUT_REPORT_SIZE];
    r[0] = REPORT_ID;
    r[1..1 + chunk.len()].copy_from_slice(chunk);
    r
}

pub(crate) fn is_valid_polling(rate: u8) -> bool {
    matches!(rate, 1 | 2 | 4 | 8)
}

/// DPI değerini ham koda çevirir. `0` (kapalı) -> `0`; aksi halde
/// `(DPI / 100) - 2`, `1..255` aralığına sıkıştırılır.
pub fn encode_dpi(dpi: u16) -> u8 {
    if dpi == 0 {
        return 0;
    }
    ((dpi / 100) as i32 - 2).clamp(1, 255) as u8
}

/// Ham kodu DPI değerine çevirir. `0` -> `0`, `n` -> `(n + 2) * 100`.
pub fn decode_dpi(raw: u8) -> u16 {
    if raw == 0 {
        0
    } else {
        (raw as u16 + 2) * 100
    }
}

/// Cihaza yazılacak DPI tablosu (7.4): kapalı kademeler doldurulur,
/// sonra her değer kodlanıp çözülür.
pub fn device_dpi_table(dpi: &[u16; DPI_STAGE_COUNT]) -> [u16; DPI_STAGE_COUNT] {
    let mut out = [DEFAULT_DPI; DPI_STAGE_COUNT];
    if let Some(first_on) = dpi.iter().copied().find(|&d| d != 0) {
        let mut last = first_on;
        for (slot, &d) in out.iter_mut().zip(dpi.iter()) {
            if d != 0 {
                last = d;
            }
            *slot = last;
        }
    }
    for v in out.iter_mut() {
        *v = decode_dpi(encode_dpi(*v));
    }
    out
}

/// Polling hızı paketi. `{1,2,4,8}` dışındaki değer yerine `2` yazılır.
pub fn polling_packet(rate: u8) -> [u8; FEATURE_REPORT_SIZE] {
    let rate = if is_valid_polling(rate) { rate } else { 2 };
    feature(cmd::SET_POLLING, &[rate])
}

/// LED paketi. 5'i aşan değer yerine `0` (Neon) yazılır.
pub fn led_packet(mode: u8) -> [u8; FEATURE_REPORT_SIZE] {
    let mode = if mode > MAX_LED { 0 } else { mode };
    feature(cmd::SET_LED, &[mode])
}

/// Aktif kademe paketi (`B2 = B3 = stage`). 5'i aşan değer 5 olur.
pub fn active_stage_packet(stage: u8) -> [u8; FEATURE_REPORT_SIZE] {
    let stage = stage.min(MAX_STAGE);
    feature(cmd::SET_ACTIVE_STAGE, &[stage, stage])
}

/// DPI tablosu paketi. Tablo olduğu gibi kodlanır (7.4 uygulanmaz).
pub fn dpi_packet(dpi: &[u16; DPI_STAGE_COUNT]) -> [u8; FEATURE_REPORT_SIZE] {
    let mut raw = [0u8; DPI_STAGE_COUNT];
    for (r, &d) in raw.iter_mut().zip(dpi.iter()) {
        *r = encode_dpi(d);
    }
    feature(cmd::SET_DPI, &raw)
}

/// Fire hızı paketi: `raw = min(ms / 10, 300)`, 16 bit LE.
pub fn fire_packet(ms: u16) -> [u8; FEATURE_REPORT_SIZE] {
    let raw = (ms / 10).min(MAX_FIRE_RAW_WRITE);
    feature(cmd::SET_FIRE, &raw.to_le_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_bytes() {
        let f = Packet::Feature([7, 1, 2, 3, 4, 5, 6, 8]);
        assert_eq!(f.bytes(), &[7, 1, 2, 3, 4, 5, 6, 8]);
        let mut o = [0u8; 33];
        o[0] = 7;
        o[32] = 0xAA;
        let p = Packet::Output(o);
        assert_eq!(p.bytes().len(), 33);
        assert_eq!(p.bytes()[32], 0xAA);
    }

    #[test]
    fn output_report_layout() {
        let chunk: Vec<u8> = (0..32).collect();
        let r = output(&chunk);
        assert_eq!(r[0], 0x07);
        assert_eq!(&r[1..], &chunk[..]);
    }

    #[test]
    fn dpi_encoding() {
        assert_eq!(encode_dpi(0), 0);
        assert_eq!(encode_dpi(100), 1);
        assert_eq!(encode_dpi(1), 1);
        assert_eq!(encode_dpi(250), 1);
        assert_eq!(encode_dpi(300), 1);
        assert_eq!(encode_dpi(399), 1);
        assert_eq!(encode_dpi(400), 2);
        assert_eq!(encode_dpi(800), 0x06);
        assert_eq!(encode_dpi(1600), 0x0E);
        assert_eq!(encode_dpi(2400), 0x16);
        assert_eq!(encode_dpi(3200), 0x1E);
        assert_eq!(encode_dpi(4800), 0x2E);
        assert_eq!(encode_dpi(8000), 0x4E);
        assert_eq!(encode_dpi(12000), 118);
        assert_eq!(encode_dpi(25700), 255);
        assert_eq!(encode_dpi(25800), 255);
        assert_eq!(encode_dpi(u16::MAX), 255);
    }

    #[test]
    fn dpi_decoding() {
        assert_eq!(decode_dpi(0), 0);
        assert_eq!(decode_dpi(1), 300);
        assert_eq!(decode_dpi(0x06), 800);
        assert_eq!(decode_dpi(0x4E), 8000);
        assert_eq!(decode_dpi(255), 25700);
        for raw in 1..=255u8 {
            assert_eq!(encode_dpi(decode_dpi(raw)), raw);
        }
    }

    #[test]
    fn device_table_plain() {
        let t = [800, 1600, 2400, 3200, 4800, 8000];
        assert_eq!(device_dpi_table(&t), t);
    }

    #[test]
    fn device_table_fills_from_previous() {
        assert_eq!(
            device_dpi_table(&[800, 0, 2400, 0, 0, 8000]),
            [800, 800, 2400, 2400, 2400, 8000]
        );
    }

    #[test]
    fn device_table_leading_off() {
        assert_eq!(
            device_dpi_table(&[0, 0, 1600, 0, 3200, 0]),
            [1600, 1600, 1600, 1600, 3200, 3200]
        );
    }

    #[test]
    fn device_table_all_off() {
        assert_eq!(device_dpi_table(&[0; 6]), [800; 6]);
    }

    #[test]
    fn device_table_rounds_through_codec() {
        assert_eq!(
            device_dpi_table(&[850, 100, 0, 30000, 1, 12345]),
            [800, 300, 300, 25700, 300, 12300]
        );
    }

    #[test]
    fn polling() {
        assert_eq!(polling_packet(1), [7, 0x01, 1, 0, 0, 0, 0, 0]);
        assert_eq!(polling_packet(2), [7, 0x01, 2, 0, 0, 0, 0, 0]);
        assert_eq!(polling_packet(4), [7, 0x01, 4, 0, 0, 0, 0, 0]);
        assert_eq!(polling_packet(8), [7, 0x01, 8, 0, 0, 0, 0, 0]);
        for bad in [0u8, 3, 5, 16, 0xFF] {
            assert_eq!(polling_packet(bad), [7, 0x01, 2, 0, 0, 0, 0, 0]);
        }
    }

    #[test]
    fn led() {
        for m in 0..=5u8 {
            assert_eq!(led_packet(m), [7, 0x03, m, 0, 0, 0, 0, 0]);
        }
        assert_eq!(led_packet(6), [7, 0x03, 0, 0, 0, 0, 0, 0]);
        assert_eq!(led_packet(0xFF), [7, 0x03, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn active_stage() {
        assert_eq!(active_stage_packet(0), [7, 0x02, 0, 0, 0, 0, 0, 0]);
        assert_eq!(active_stage_packet(3), [7, 0x02, 3, 3, 0, 0, 0, 0]);
        assert_eq!(active_stage_packet(5), [7, 0x02, 5, 5, 0, 0, 0, 0]);
        assert_eq!(active_stage_packet(6), [7, 0x02, 5, 5, 0, 0, 0, 0]);
        assert_eq!(active_stage_packet(0xFF), [7, 0x02, 5, 5, 0, 0, 0, 0]);
    }

    #[test]
    fn dpi_packet_raw() {
        assert_eq!(
            dpi_packet(&[800, 1600, 2400, 3200, 4800, 8000]),
            [7, 0x04, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E]
        );
        // kapalı kademe olduğu gibi 0 yazılır
        assert_eq!(dpi_packet(&[0, 300, 0, 0, 0, 25800]), [7, 0x04, 0, 1, 0, 0, 0, 255]);
    }

    #[test]
    fn fire() {
        assert_eq!(fire_packet(40), [7, 0x06, 4, 0, 0, 0, 0, 0]);
        assert_eq!(fire_packet(0), [7, 0x06, 0, 0, 0, 0, 0, 0]);
        assert_eq!(fire_packet(9), [7, 0x06, 0, 0, 0, 0, 0, 0]);
        assert_eq!(fire_packet(259), [7, 0x06, 25, 0, 0, 0, 0, 0]);
        assert_eq!(fire_packet(2560), [7, 0x06, 0x00, 0x01, 0, 0, 0, 0]);
        assert_eq!(fire_packet(3000), [7, 0x06, 0x2C, 0x01, 0, 0, 0, 0]);
        assert_eq!(fire_packet(3009), [7, 0x06, 0x2C, 0x01, 0, 0, 0, 0]);
        assert_eq!(fire_packet(u16::MAX), [7, 0x06, 0x2C, 0x01, 0, 0, 0, 0]);
    }

    #[test]
    fn feature_layout() {
        assert_eq!(feature(cmd::BEGIN_WRITE, &[]), [7, 0xF5, 0, 0, 0, 0, 0, 0]);
        assert_eq!(feature(cmd::COMMIT, &[]), [7, 0xFA, 0, 0, 0, 0, 0, 0]);
    }
}
