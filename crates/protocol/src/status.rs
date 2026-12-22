// SPDX-License-Identifier: AGPL-3.0-only
//! Cihaz durumunu okuma (bölüm 2, 7.2, 7.10).

use crate::error::ReadError;
use crate::packets::{MAX_LED, MAX_STAGE, decode_dpi, feature, is_valid_polling};
use crate::transport::Transport;
use crate::{DPI_STAGE_COUNT, FEATURE_REPORT_SIZE, REPORT_ID, cmd};

/// Cihazdan okunan durum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceStatus {
    /// `B2 * 10 + B3`.
    pub firmware: u32,
    /// Ham polling kodu (`1, 2, 4, 8`).
    pub polling: u8,
    /// Aktif kademe (`0..5`).
    pub active_stage: u8,
    /// LED kodu (`0..5`).
    pub led: u8,
    /// Çözülmüş DPI tablosu.
    pub dpi: [u16; DPI_STAGE_COUNT],
    /// Fire hızı (ms), `min(raw, 30) * 10`.
    pub fire_ms: u16,
}

/// Cihazın DPI tablosunu kaybettiğinde döndürdüğü tablo (ham `00..05`).
pub const RESET_DPI_TABLE: [u16; DPI_STAGE_COUNT] = [0, 300, 400, 500, 600, 700];

/// Sıfırlanmış tablo görüldüğünde kayıtlı tablonun yeniden yazılması için
/// iki yazım arasında bırakılacak en kısa süre.
pub const DPI_REWRITE_MIN_INTERVAL_MS: u32 = 30_000;

/// Okunan DPI tablosu cihazın sıfırlanmış tablosu mu (7.10)?
pub fn is_reset_dpi_table(dpi: &[u16; DPI_STAGE_COUNT]) -> bool {
    *dpi == RESET_DPI_TABLE
}

const QUERY_WAIT_MS: u32 = 15;
const RETRY_WAIT_MS: u32 = 20;
const MAX_READS: usize = 4;
const FIRE_READ_CAP: u16 = 30;

/// Tek sorgu: Feature gönder, 15 ms bekle, yanıtı oku (gerekirse yinele).
fn query(transport: &mut dyn Transport, command: u8) -> Result<[u8; FEATURE_REPORT_SIZE], ReadError> {
    transport
        .send_feature(&feature(command, &[]))
        .map_err(|cause| ReadError::Transport { command, cause })?;
    transport.sleep_ms(QUERY_WAIT_MS);

    for attempt in 0..MAX_READS {
        if attempt > 0 {
            transport.sleep_ms(RETRY_WAIT_MS);
        }
        let mut reply = transport
            .get_feature(REPORT_ID, FEATURE_REPORT_SIZE)
            .map_err(|cause| ReadError::Transport { command, cause })?;
        if reply.len() == FEATURE_REPORT_SIZE - 1 {
            reply.insert(0, REPORT_ID);
        }
        if reply.len() < FEATURE_REPORT_SIZE {
            return Err(ReadError::TooShort { command });
        }
        if command == cmd::GET_FIRMWARE || reply[1] == command {
            let mut out = [0u8; FEATURE_REPORT_SIZE];
            out.copy_from_slice(&reply[..FEATURE_REPORT_SIZE]);
            return Ok(out);
        }
    }
    Err(ReadError::UnexpectedReply { command })
}

/// Durumu `0x80, 0x81, 0x82, 0x83, 0x84, 0x86` sırasıyla okur.
/// Hata olursa kısmi sonuç verilmez; geçersiz değer görülünce okuma durur.
pub fn read_status(transport: &mut dyn Transport) -> Result<DeviceStatus, ReadError> {
    let r = query(transport, cmd::GET_FIRMWARE)?;
    let firmware = r[2] as u32 * 10 + r[3] as u32;

    let r = query(transport, cmd::GET_POLLING)?;
    let polling = r[2];
    if !is_valid_polling(polling) {
        return Err(ReadError::InvalidPolling);
    }

    let r = query(transport, cmd::GET_ACTIVE_STAGE)?;
    let active_stage = r[2];
    if active_stage > MAX_STAGE {
        return Err(ReadError::InvalidStage);
    }

    let r = query(transport, cmd::GET_LED)?;
    let led = r[2];
    if led > MAX_LED {
        return Err(ReadError::InvalidLed);
    }

    let r = query(transport, cmd::GET_DPI)?;
    let mut dpi = [0u16; DPI_STAGE_COUNT];
    for (d, &raw) in dpi.iter_mut().zip(r[2..8].iter()) {
        *d = decode_dpi(raw);
    }

    let r = query(transport, cmd::GET_FIRE)?;
    let raw = u16::from_le_bytes([r[2], r[3]]);
    let fire_ms = raw.min(FIRE_READ_CAP) * 10;

    Ok(DeviceStatus {
        firmware,
        polling,
        active_stage,
        led,
        dpi,
        fire_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{Call, MockTransport};

    fn req(command: u8) -> Call {
        Call::SendFeature(vec![7, command, 0, 0, 0, 0, 0, 0])
    }

    fn get() -> Call {
        Call::GetFeature(7, 8)
    }

    fn queue_default(t: &mut MockTransport) {
        t.reply(&[7, 0x80, 1, 2, 0, 0, 0, 0]);
        t.reply(&[7, 0x81, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x82, 3, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x83, 4, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x84, 0x06, 0x0E, 0x16, 0x1E, 0x2E, 0x4E]);
        t.reply(&[7, 0x86, 0x04, 0x00, 0, 0, 0, 0]);
    }

    #[test]
    fn reads_full_status() {
        let mut t = MockTransport::new();
        queue_default(&mut t);
        let s = read_status(&mut t).unwrap();
        assert_eq!(
            s,
            DeviceStatus {
                firmware: 12,
                polling: 1,
                active_stage: 3,
                led: 4,
                dpi: [800, 1600, 2400, 3200, 4800, 8000],
                fire_ms: 40,
            }
        );
        let mut expected = Vec::new();
        for c in [0x80, 0x81, 0x82, 0x83, 0x84, 0x86] {
            expected.push(req(c));
            expected.push(Call::Sleep(15));
            expected.push(get());
        }
        assert_eq!(t.calls, expected);
    }

    #[test]
    fn seven_byte_reply_gets_report_id() {
        let mut t = MockTransport::new();
        t.reply(&[0x80, 2, 5, 0, 0, 0, 0]);
        t.reply(&[0x81, 8, 0, 0, 0, 0, 0]);
        t.reply(&[0x82, 0, 0, 0, 0, 0, 0]);
        t.reply(&[0x83, 5, 0, 0, 0, 0, 0]);
        t.reply(&[0x84, 0, 1, 2, 3, 4, 5]);
        t.reply(&[0x86, 0x2C, 0x01, 0, 0, 0, 0]);
        let s = read_status(&mut t).unwrap();
        assert_eq!(s.firmware, 25);
        assert_eq!(s.polling, 8);
        assert_eq!(s.active_stage, 0);
        assert_eq!(s.led, 5);
        assert_eq!(s.dpi, RESET_DPI_TABLE);
        assert!(is_reset_dpi_table(&s.dpi));
        // raw 300 okumada 30'a sınırlanır
        assert_eq!(s.fire_ms, 300);
    }

    #[test]
    fn longer_reply_is_accepted() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 0, 9, 0, 0, 0, 0, 0xAA, 0xBB]);
        t.reply_err("stop");
        let err = read_status(&mut t).unwrap_err();
        // ilk sorgu başarılı, ikinci sorgunun okuması başarısız
        assert_eq!(
            err,
            ReadError::Transport {
                command: 0x81,
                cause: "stop".into()
            }
        );
    }

    #[test]
    fn too_short_is_not_retried() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x81, 2, 0, 0, 0]);
        t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
        assert_eq!(read_status(&mut t), Err(ReadError::TooShort { command: 0x81 }));
        assert_eq!(t.calls.iter().filter(|c| **c == get()).count(), 2);
        assert_eq!(t.replies.len(), 1);
    }

    #[test]
    fn empty_reply_is_too_short() {
        let mut t = MockTransport::new();
        t.reply(&[]);
        assert_eq!(read_status(&mut t), Err(ReadError::TooShort { command: 0x80 }));
    }

    #[test]
    fn stale_reply_is_reread() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]); // eski yanıt
        t.reply(&[7, 0x84, 6, 0, 0, 0, 0, 0]); // eski yanıt
        t.reply(&[7, 0x81, 4, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x82, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x83, 0, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x84, 6, 6, 6, 6, 6, 6]);
        t.reply(&[7, 0x86, 1, 0, 0, 0, 0, 0]);
        let s = read_status(&mut t).unwrap();
        assert_eq!(s.polling, 4);
        assert_eq!(s.fire_ms, 10);
        assert_eq!(
            &t.calls[3..10],
            &[
                req(0x81),
                Call::Sleep(15),
                get(),
                Call::Sleep(20),
                get(),
                Call::Sleep(20),
                get(),
            ]
        );
        assert_eq!(&t.calls[10..12], &[req(0x82), Call::Sleep(15)]);
    }

    #[test]
    fn four_stale_replies_fail() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
        for _ in 0..5 {
            t.reply(&[7, 0x81, 0, 0, 0, 0, 0, 0]);
        }
        assert_eq!(
            read_status(&mut t),
            Err(ReadError::UnexpectedReply { command: 0x82 })
        );
        assert_eq!(
            &t.calls[6..],
            &[
                req(0x82),
                Call::Sleep(15),
                get(),
                Call::Sleep(20),
                get(),
                Call::Sleep(20),
                get(),
                Call::Sleep(20),
                get(),
            ]
        );
        assert_eq!(t.replies.len(), 1);
    }

    #[test]
    fn match_on_fourth_read_succeeds() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
        for _ in 0..3 {
            t.reply(&[7, 0x80, 0, 0, 0, 0, 0, 0]);
        }
        t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x82, 0, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x83, 0, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x84, 6, 6, 6, 6, 6, 6]);
        t.reply(&[7, 0x86, 4, 0, 0, 0, 0, 0]);
        assert_eq!(read_status(&mut t).unwrap().polling, 2);
    }

    #[test]
    fn firmware_reply_is_not_checked() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x55, 3, 7, 0, 0, 0, 0]);
        t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x82, 0, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x83, 0, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x84, 6, 6, 6, 6, 6, 6]);
        t.reply(&[7, 0x86, 4, 0, 0, 0, 0, 0]);
        let s = read_status(&mut t).unwrap();
        assert_eq!(s.firmware, 37);
        assert_eq!(&t.calls[..3], &[req(0x80), Call::Sleep(15), get()]);
        assert_eq!(t.calls[3], req(0x81));
    }

    #[test]
    fn send_error_ends_immediately() {
        let mut t = MockTransport::new();
        t.fail_send = Some((1, "unplugged".into()));
        assert_eq!(
            read_status(&mut t),
            Err(ReadError::Transport {
                command: 0x80,
                cause: "unplugged".into()
            })
        );
        assert_eq!(t.calls, vec![req(0x80)]);
    }

    #[test]
    fn get_error_ends_immediately() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]); // eski
        t.reply_err("timeout");
        t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
        assert_eq!(
            read_status(&mut t),
            Err(ReadError::Transport {
                command: 0x81,
                cause: "timeout".into()
            })
        );
        assert_eq!(t.replies.len(), 1);
    }

    #[test]
    fn invalid_polling() {
        for bad in [0u8, 3, 16] {
            let mut t = MockTransport::new();
            t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
            t.reply(&[7, 0x81, bad, 0, 0, 0, 0, 0]);
            assert_eq!(read_status(&mut t), Err(ReadError::InvalidPolling));
            // sonraki sorgular yapılmaz
            assert_eq!(t.sends().len(), 2);
        }
    }

    #[test]
    fn invalid_stage() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x82, 6, 0, 0, 0, 0, 0]);
        assert_eq!(read_status(&mut t), Err(ReadError::InvalidStage));
    }

    #[test]
    fn invalid_led() {
        let mut t = MockTransport::new();
        t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x82, 5, 0, 0, 0, 0, 0]);
        t.reply(&[7, 0x83, 6, 0, 0, 0, 0, 0]);
        assert_eq!(read_status(&mut t), Err(ReadError::InvalidLed));
    }

    #[test]
    fn fire_read_cap_and_zero() {
        for (lo, hi, ms) in [(0u8, 0u8, 0u16), (31, 0, 300), (0, 1, 300), (29, 0, 290)] {
            let mut t = MockTransport::new();
            t.reply(&[7, 0x80, 1, 0, 0, 0, 0, 0]);
            t.reply(&[7, 0x81, 2, 0, 0, 0, 0, 0]);
            t.reply(&[7, 0x82, 0, 0, 0, 0, 0, 0]);
            t.reply(&[7, 0x83, 0, 0, 0, 0, 0, 0]);
            t.reply(&[7, 0x84, 6, 6, 6, 6, 6, 6]);
            t.reply(&[7, 0x86, lo, hi, 0, 0, 0, 0]);
            assert_eq!(read_status(&mut t).unwrap().fire_ms, ms);
        }
    }

    #[test]
    fn reset_table_detection() {
        assert!(is_reset_dpi_table(&[0, 300, 400, 500, 600, 700]));
        assert!(!is_reset_dpi_table(&[800, 1600, 2400, 3200, 4800, 8000]));
        assert!(!is_reset_dpi_table(&[0, 300, 400, 500, 600, 800]));
        assert_eq!(DPI_REWRITE_MIN_INTERVAL_MS, 30_000);
    }
}
