// SPDX-License-Identifier: AGPL-3.0-only
//! 288 baytlık donanım makro tamponu (bölüm 4, 7.6, 7.7).

use crate::{MACRO_BUFFER_SIZE, MAX_MACRO_RECORDS};

/// Makro olayı.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacroEvent {
    /// Tuşa basma (bölüm 6 kodu).
    KeyDown(u8),
    /// Tuşu bırakma.
    KeyUp(u8),
    /// Gecikme (ms).
    Delay(u32),
}

/// Makro dosyasında (bölüm 8) tuş basma olayının türü.
pub const FILE_KIND_KEY_DOWN: u32 = 192;
/// Makro dosyasında tuş bırakma olayının türü.
pub const FILE_KIND_KEY_UP: u32 = 224;
/// Makro dosyasında gecikme olayının türü.
pub const FILE_KIND_DELAY: u32 = 160;

impl MacroEvent {
    /// Makro dosyasındaki (tür, değer) çifti.
    pub fn to_file(self) -> (u32, u32) {
        match self {
            Self::KeyDown(code) => (FILE_KIND_KEY_DOWN, code as u32),
            Self::KeyUp(code) => (FILE_KIND_KEY_UP, code as u32),
            Self::Delay(ms) => (FILE_KIND_DELAY, ms),
        }
    }

    /// Dosyadaki (tür, değer) çiftinden olay. Tuş olaylarında değerin yalnız
    /// alt 8 biti kullanılır. Bilinmeyen türde `None` (olay atlanır).
    pub fn from_file(kind: u32, value: u32) -> Option<Self> {
        match kind {
            FILE_KIND_KEY_DOWN => Some(Self::KeyDown((value & 0xFF) as u8)),
            FILE_KIND_KEY_UP => Some(Self::KeyUp((value & 0xFF) as u8)),
            FILE_KIND_DELAY => Some(Self::Delay(value)),
            _ => None,
        }
    }
}

/// Makro döngü kipi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopMode {
    /// Düğme basılı kaldıkça tekrarla (`0`).
    UntilReleased,
    /// Düğmeye tekrar basılana kadar tekrarla (`1`).
    UntilPressedAgain,
    /// Belirtilen sayı kadar tekrarla (`2`).
    Times,
}

impl LoopMode {
    /// Tampondaki kod.
    pub fn code(self) -> u8 {
        match self {
            Self::UntilReleased => 0,
            Self::UntilPressedAgain => 1,
            Self::Times => 2,
        }
    }

    /// Koddan kip; `2`'den büyükse `None`.
    pub fn from_code(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::UntilReleased),
            1 => Some(Self::UntilPressedAgain),
            2 => Some(Self::Times),
            _ => None,
        }
    }
}

/// Uygulama tarafındaki makro tanımı.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Macro {
    /// Uygulama içi kimlik (tampona yazılmaz).
    pub id: u32,
    /// Ad (tampona yazılmaz).
    pub name: String,
    /// Döngü kipi.
    pub loop_mode: LoopMode,
    /// Döngü sayısı.
    pub loop_count: u16,
    /// Açıksa bütün gecikme olayları atlanır.
    pub ignore_delay: bool,
    /// Olaylar.
    pub events: Vec<MacroEvent>,
}

/// Kodlanmış makro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedMacro {
    /// Cihaza gönderilecek tampon.
    pub buffer: [u8; MACRO_BUFFER_SIZE],
    /// Kullanılan kayıt sayısı (en fazla 71).
    pub records: usize,
    /// Bazı olaylar sığmadığı için atıldıysa `true`.
    pub truncated: bool,
}

const HEADER_SIZE: usize = 4;
const RECORD_SIZE: usize = 4;

const FLAG_RELEASE: u8 = 0x80;
const FLAG_STANDALONE_DELAY: u8 = 0x04;
const DELAY_UNIT_5MS: u8 = 0x01;
const DELAY_UNIT_20MS: u8 = 0x02;
const DELAY_UNIT_50MS: u8 = 0x05;
const DELAY_UNIT_100MS: u8 = 0x0A;
const DELAY_UNIT_MASK: u8 = 0x0F;

/// Kodlanabilen en uzun gecikme; daha uzunu buna indirilir.
const MAX_DELAY_MS: u32 = 6_553_500;

fn record_offset(index: usize) -> usize {
    HEADER_SIZE + index * RECORD_SIZE
}

/// Gömülü gecikmenin (birim bitleri, delay0, delay1) değerleri.
fn encode_delay(ms: u32) -> (u8, u8, u8) {
    let ms = ms.min(MAX_DELAY_MS);
    if ms <= 1270 {
        let [lo, hi] = ((ms / 5) as u16).to_le_bytes();
        (DELAY_UNIT_5MS, lo, hi)
    } else if ms <= 1_310_700 {
        let [lo, hi] = ((ms / 20) as u16).to_le_bytes();
        (DELAY_UNIT_20MS, lo, hi)
    } else if ms <= 3_276_750 {
        // Bu aralıkta yüksek bayt önce yazılır.
        let [lo, hi] = ((ms / 50) as u16).to_le_bytes();
        (DELAY_UNIT_50MS, hi, lo)
    } else {
        let [lo, hi] = ((ms / 100) as u16).to_le_bytes();
        (DELAY_UNIT_100MS, lo, hi)
    }
}

/// Açık bas/bırak kaydını gecikmeyle kapatır.
fn close_record(buffer: &mut [u8; MACRO_BUFFER_SIZE], index: usize, ms: u32) {
    let (unit, d0, d1) = encode_delay(ms);
    let o = record_offset(index);
    buffer[o] |= unit;
    buffer[o + 2] = d0;
    buffer[o + 3] = d1;
}

fn write_record(buffer: &mut [u8; MACRO_BUFFER_SIZE], index: usize, record: [u8; 4]) {
    let o = record_offset(index);
    buffer[o..o + RECORD_SIZE].copy_from_slice(&record);
}

/// Makroyu verilen donanım slotu için kodlar.
pub fn encode_macro(slot: u8, m: &Macro) -> EncodedMacro {
    let mut buffer = [0u8; MACRO_BUFFER_SIZE];
    buffer[0] = slot;
    buffer[1] = m.loop_mode.code();
    buffer[2..4].copy_from_slice(&m.loop_count.to_le_bytes());

    let mut records = 0usize;
    // Son kayıt gecikme bekleyen bir bas/bırak kaydı mı?
    let mut open = false;
    // Henüz (atlanmayan) hiçbir olay işlenmedi mi?
    let mut first = true;
    let mut truncated = false;

    for event in &m.events {
        let (flags, code) = match *event {
            MacroEvent::KeyDown(c) => (0x00, c),
            MacroEvent::KeyUp(c) => (FLAG_RELEASE, c),
            MacroEvent::Delay(ms) => {
                if m.ignore_delay {
                    continue;
                }
                if first {
                    first = false;
                    let [lo, hi] = ((ms / 100).min(0xFFFF) as u16).to_le_bytes();
                    write_record(&mut buffer, records, [FLAG_STANDALONE_DELAY, 0x00, lo, hi]);
                    records += 1;
                } else if open {
                    close_record(&mut buffer, records - 1, ms);
                    open = false;
                }
                // Kapanmış kayıttan sonraki gecikmeler yok sayılır.
                continue;
            }
        };

        first = false;
        if open {
            close_record(&mut buffer, records - 1, 0);
            open = false;
        }
        if records >= MAX_MACRO_RECORDS {
            truncated = true;
            continue;
        }
        write_record(&mut buffer, records, [flags, code, 0x00, 0x00]);
        records += 1;
        open = true;
    }

    if open {
        close_record(&mut buffer, records - 1, 0);
    }

    EncodedMacro {
        buffer,
        records,
        truncated,
    }
}

/// Tamponu çözer. Kimlik 0, ad boş, `ignore_delay` false olur.
/// Döngü kipi geçersizse (`buf[1] > 2`) `None`.
pub fn decode_macro(buffer: &[u8; MACRO_BUFFER_SIZE]) -> Option<Macro> {
    let loop_mode = LoopMode::from_code(buffer[1])?;
    let loop_count = u16::from_le_bytes([buffer[2], buffer[3]]);
    let mut events = Vec::new();

    for rec in buffer[HEADER_SIZE..].chunks_exact(RECORD_SIZE) {
        let (flags, code, d0, d1) = (rec[0], rec[1], rec[2], rec[3]);
        if flags == 0 && code == 0 && d0 == 0 && d1 == 0 {
            break;
        }
        let le = u16::from_le_bytes([d0, d1]) as u32;
        if flags == FLAG_STANDALONE_DELAY && code == 0 {
            events.push(MacroEvent::Delay(le * 100));
            continue;
        }
        events.push(if flags & FLAG_RELEASE != 0 {
            MacroEvent::KeyUp(code)
        } else {
            MacroEvent::KeyDown(code)
        });
        let ms = match flags & DELAY_UNIT_MASK {
            DELAY_UNIT_5MS => le * 5,
            DELAY_UNIT_20MS => le * 20,
            DELAY_UNIT_50MS => u16::from_be_bytes([d0, d1]) as u32 * 50,
            DELAY_UNIT_100MS => le * 100,
            _ => 0,
        };
        events.push(MacroEvent::Delay(ms));
    }

    Some(Macro {
        id: 0,
        name: String::new(),
        loop_mode,
        loop_count,
        ignore_delay: false,
        events,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::MacroEvent::{Delay, KeyDown, KeyUp};

    fn mac(events: Vec<MacroEvent>) -> Macro {
        Macro {
            id: 1,
            name: "m".to_string(),
            loop_mode: LoopMode::Times,
            loop_count: 1,
            ignore_delay: false,
            events,
        }
    }

    fn rec(e: &EncodedMacro, i: usize) -> [u8; 4] {
        let o = 4 + i * 4;
        [e.buffer[o], e.buffer[o + 1], e.buffer[o + 2], e.buffer[o + 3]]
    }

    fn single_delay(ms: u32) -> [u8; 4] {
        rec(&encode_macro(0, &mac(vec![KeyDown(0x04), Delay(ms)])), 0)
    }

    #[test]
    fn file_events_to_file() {
        assert_eq!(KeyDown(0x04).to_file(), (192, 0x04));
        assert_eq!(KeyUp(0xF0).to_file(), (224, 0xF0));
        assert_eq!(Delay(0).to_file(), (160, 0));
        assert_eq!(Delay(u32::MAX).to_file(), (160, u32::MAX));
    }

    #[test]
    fn file_events_from_file() {
        assert_eq!(MacroEvent::from_file(192, 0x04), Some(KeyDown(0x04)));
        assert_eq!(MacroEvent::from_file(224, 0xE7), Some(KeyUp(0xE7)));
        assert_eq!(MacroEvent::from_file(160, 1_310_701), Some(Delay(1_310_701)));
        assert_eq!(MacroEvent::from_file(160, u32::MAX), Some(Delay(u32::MAX)));
        // tuş olaylarında yalnız alt 8 bit
        assert_eq!(MacroEvent::from_file(192, 0x1_2304), Some(KeyDown(0x04)));
        assert_eq!(MacroEvent::from_file(224, 0xFFFF_FF29), Some(KeyUp(0x29)));
        // bilinmeyen türler
        for kind in [0u32, 1, 159, 161, 191, 193, 223, 225, 0xFFFF_FFFF] {
            assert_eq!(MacroEvent::from_file(kind, 4), None);
        }
    }

    #[test]
    fn file_events_round_trip() {
        for e in [KeyDown(0), KeyDown(0xFF), KeyUp(0x63), Delay(12345)] {
            let (kind, value) = e.to_file();
            assert_eq!(MacroEvent::from_file(kind, value), Some(e));
        }
    }

    #[test]
    fn loop_mode_codes() {
        for m in [LoopMode::UntilReleased, LoopMode::UntilPressedAgain, LoopMode::Times] {
            assert_eq!(LoopMode::from_code(m.code()), Some(m));
        }
        assert_eq!(LoopMode::UntilReleased.code(), 0);
        assert_eq!(LoopMode::UntilPressedAgain.code(), 1);
        assert_eq!(LoopMode::Times.code(), 2);
        assert_eq!(LoopMode::from_code(3), None);
        assert_eq!(LoopMode::from_code(0xFF), None);
    }

    #[test]
    fn header() {
        let mut m = mac(vec![]);
        m.loop_mode = LoopMode::UntilPressedAgain;
        m.loop_count = 0xFFFD;
        let e = encode_macro(3, &m);
        assert_eq!(&e.buffer[..4], &[3, 1, 0xFD, 0xFF]);
        assert_eq!(e.records, 0);
        assert!(!e.truncated);
        assert!(e.buffer[4..].iter().all(|&b| b == 0));
    }

    #[test]
    fn press_release_with_delays() {
        let e = encode_macro(
            0,
            &mac(vec![KeyDown(0x04), Delay(100), KeyUp(0x04), Delay(50)]),
        );
        assert_eq!(e.records, 2);
        assert_eq!(rec(&e, 0), [0x01, 0x04, 20, 0]);
        assert_eq!(rec(&e, 1), [0x81, 0x04, 10, 0]);
        assert_eq!(rec(&e, 2), [0, 0, 0, 0]);
    }

    #[test]
    fn events_without_delay_close_with_zero() {
        let e = encode_macro(0, &mac(vec![KeyDown(0xE0), KeyDown(0x06), KeyUp(0x06), KeyUp(0xE0)]));
        assert_eq!(e.records, 4);
        assert_eq!(rec(&e, 0), [0x01, 0xE0, 0, 0]);
        assert_eq!(rec(&e, 1), [0x01, 0x06, 0, 0]);
        assert_eq!(rec(&e, 2), [0x81, 0x06, 0, 0]);
        assert_eq!(rec(&e, 3), [0x81, 0xE0, 0, 0]);
    }

    #[test]
    fn delay_ranges() {
        assert_eq!(single_delay(0), [0x01, 0x04, 0, 0]);
        assert_eq!(single_delay(4), [0x01, 0x04, 0, 0]);
        assert_eq!(single_delay(1270), [0x01, 0x04, 254, 0]);
        assert_eq!(single_delay(1271), [0x02, 0x04, 63, 0]);
        assert_eq!(single_delay(5000), [0x02, 0x04, 250, 0]);
        assert_eq!(single_delay(10_000), [0x02, 0x04, 0xF4, 0x01]);
        assert_eq!(single_delay(1_310_700), [0x02, 0x04, 0xFF, 0xFF]);
        // 50 ms aralığı: yüksek bayt önce
        assert_eq!(single_delay(1_310_701), [0x05, 0x04, 0x66, 0x66]);
        assert_eq!(single_delay(2_000_000), [0x05, 0x04, 0x9C, 0x40]);
        assert_eq!(single_delay(3_276_750), [0x05, 0x04, 0xFF, 0xFF]);
        assert_eq!(single_delay(3_276_751), [0x0A, 0x04, 0xFF, 0x7F]);
        assert_eq!(single_delay(6_553_500), [0x0A, 0x04, 0xFF, 0xFF]);
        // üst sınırın üstü sınıra indirilir
        assert_eq!(single_delay(6_553_501), [0x0A, 0x04, 0xFF, 0xFF]);
        assert_eq!(single_delay(u32::MAX), [0x0A, 0x04, 0xFF, 0xFF]);
    }

    #[test]
    fn release_flag_combines_with_unit() {
        let e = encode_macro(0, &mac(vec![KeyUp(0x05), Delay(2_000_000)]));
        assert_eq!(rec(&e, 0), [0x85, 0x05, 0x9C, 0x40]);
        let e = encode_macro(0, &mac(vec![KeyUp(0x05), Delay(4_000_000)]));
        assert_eq!(rec(&e, 0), [0x8A, 0x05, 0x40, 0x9C]);
    }

    #[test]
    fn extra_delays_after_close_are_ignored() {
        let e = encode_macro(
            0,
            &mac(vec![KeyDown(0x04), Delay(100), Delay(500), Delay(900), KeyUp(0x04)]),
        );
        assert_eq!(e.records, 2);
        assert_eq!(rec(&e, 0), [0x01, 0x04, 20, 0]);
        assert_eq!(rec(&e, 1), [0x81, 0x04, 0, 0]);
    }

    #[test]
    fn leading_delay_is_standalone() {
        let e = encode_macro(
            0,
            &mac(vec![Delay(1234), Delay(777), KeyDown(0x04), Delay(10)]),
        );
        assert_eq!(e.records, 2);
        assert_eq!(rec(&e, 0), [0x04, 0x00, 12, 0]);
        assert_eq!(rec(&e, 1), [0x01, 0x04, 2, 0]);
    }

    #[test]
    fn leading_delay_large_values() {
        let e = encode_macro(0, &mac(vec![Delay(6_553_500)]));
        assert_eq!(rec(&e, 0), [0x04, 0x00, 0xFF, 0xFF]);
        let e = encode_macro(0, &mac(vec![Delay(u32::MAX)]));
        assert_eq!(rec(&e, 0), [0x04, 0x00, 0xFF, 0xFF]);
        assert_eq!(e.records, 1);
        let e = encode_macro(0, &mac(vec![Delay(25_600)]));
        assert_eq!(rec(&e, 0), [0x04, 0x00, 0x00, 0x01]);
    }

    #[test]
    fn ignore_delay_skips_all_delays() {
        let mut m = mac(vec![Delay(500), KeyDown(0x04), Delay(100), KeyUp(0x04), Delay(200)]);
        m.ignore_delay = true;
        let e = encode_macro(0, &m);
        assert_eq!(e.records, 2);
        assert_eq!(rec(&e, 0), [0x01, 0x04, 0, 0]);
        assert_eq!(rec(&e, 1), [0x81, 0x04, 0, 0]);
    }

    #[test]
    fn only_delays_with_ignore_delay_is_empty() {
        let mut m = mac(vec![Delay(500), Delay(100)]);
        m.ignore_delay = true;
        let e = encode_macro(0, &m);
        assert_eq!(e.records, 0);
        assert!(e.buffer[4..].iter().all(|&b| b == 0));
    }

    #[test]
    fn exactly_71_records_fit() {
        let events: Vec<MacroEvent> = (0..71).map(|_| KeyDown(0x04)).collect();
        let e = encode_macro(0, &mac(events));
        assert_eq!(e.records, 71);
        assert!(!e.truncated);
        assert_eq!(rec(&e, 70), [0x01, 0x04, 0, 0]);
    }

    #[test]
    fn overflow_truncates() {
        let mut events = vec![];
        for _ in 0..40 {
            events.push(KeyDown(0x04));
            events.push(Delay(10));
            events.push(KeyUp(0x04));
            events.push(Delay(15));
        }
        let e = encode_macro(1, &mac(events));
        assert_eq!(e.records, 71);
        assert!(e.truncated);
        // 71. kayıt (indeks 70) bir basma kaydıdır ve gecikmesiyle kapanmıştır
        assert_eq!(rec(&e, 70), [0x01, 0x04, 2, 0]);
        assert_eq!(e.buffer.len(), 288);
    }

    #[test]
    fn standalone_counts_toward_limit() {
        let mut events = vec![Delay(100)];
        events.extend((0..71).map(|_| KeyDown(0x04)));
        let e = encode_macro(0, &mac(events));
        assert_eq!(e.records, 71);
        assert!(e.truncated);
    }

    #[test]
    fn decode_round_trip() {
        let m = Macro {
            id: 0,
            name: String::new(),
            loop_mode: LoopMode::UntilReleased,
            loop_count: 513,
            ignore_delay: false,
            events: vec![
                Delay(300),
                KeyDown(0xF0),
                Delay(1270),
                KeyUp(0xF0),
                Delay(20_000),
                KeyDown(0x04),
                Delay(2_000_000),
                KeyUp(0x04),
                Delay(4_000_000),
            ],
        };
        let e = encode_macro(2, &m);
        assert_eq!(decode_macro(&e.buffer), Some(m));
    }

    #[test]
    fn decode_adds_zero_delays() {
        let e = encode_macro(0, &mac(vec![KeyDown(0x04), KeyUp(0x04)]));
        let d = decode_macro(&e.buffer).unwrap();
        assert_eq!(d.events, vec![KeyDown(0x04), Delay(0), KeyUp(0x04), Delay(0)]);
        assert_eq!(d.id, 0);
        assert_eq!(d.name, "");
        assert!(!d.ignore_delay);
        assert_eq!(d.loop_mode, LoopMode::Times);
        assert_eq!(d.loop_count, 1);
    }

    #[test]
    fn decode_rounds_down_to_ticks() {
        let e = encode_macro(0, &mac(vec![KeyDown(0x04), Delay(1299)]));
        let d = decode_macro(&e.buffer).unwrap();
        assert_eq!(d.events, vec![KeyDown(0x04), Delay(1280)]);
    }

    #[test]
    fn decode_invalid_loop_mode() {
        let mut buf = [0u8; 288];
        buf[1] = 3;
        assert_eq!(decode_macro(&buf), None);
        buf[1] = 2;
        assert!(decode_macro(&buf).is_some());
    }

    #[test]
    fn decode_stops_at_zero_record() {
        let mut buf = [0u8; 288];
        buf[1] = 2;
        buf[4..8].copy_from_slice(&[0x00, 0x04, 0x00, 0x00]);
        // indeks 1 sıfır; indeks 2 okunmamalı
        buf[12..16].copy_from_slice(&[0x80, 0x04, 0x00, 0x00]);
        let d = decode_macro(&buf).unwrap();
        assert_eq!(d.events, vec![KeyDown(0x04), Delay(0)]);
    }

    #[test]
    fn decode_unknown_unit_is_zero_delay() {
        let mut buf = [0u8; 288];
        buf[1] = 0;
        buf[4..8].copy_from_slice(&[0x03, 0x05, 0x10, 0x00]);
        buf[8..12].copy_from_slice(&[0x84, 0x05, 0x10, 0x00]);
        let d = decode_macro(&buf).unwrap();
        assert_eq!(d.events, vec![KeyDown(0x05), Delay(0), KeyUp(0x05), Delay(0)]);
    }

    #[test]
    fn decode_standalone_requires_zero_code() {
        let mut buf = [0u8; 288];
        buf[1] = 2;
        buf[4..8].copy_from_slice(&[0x04, 0x00, 0x02, 0x00]);
        buf[8..12].copy_from_slice(&[0x04, 0x07, 0x02, 0x00]);
        let d = decode_macro(&buf).unwrap();
        assert_eq!(d.events, vec![Delay(200), KeyDown(0x07), Delay(0)]);
    }

    #[test]
    fn decode_full_buffer() {
        let events: Vec<MacroEvent> = (0..71).map(|_| KeyUp(0x29)).collect();
        let e = encode_macro(0, &mac(events));
        let d = decode_macro(&e.buffer).unwrap();
        assert_eq!(d.events.len(), 142);
    }
}
