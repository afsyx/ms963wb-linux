// SPDX-License-Identifier: AGPL-3.0-only
//! Cihaza erişim arayüzü.

/// Cihazla konuşan taşıyıcı. Raporlar kimlik baytını (`0x07`) içerir.
/// Kitaplık bütün beklemeleri `sleep_ms` ile yapar; böylece testlerde
/// gerçek bekleme olmadan süreler doğrulanabilir.
pub trait Transport {
    /// Feature raporu gönderir (`SET_REPORT`, tür 3).
    fn send_feature(&mut self, report: &[u8]) -> Result<(), String>;
    /// Output raporu gönderir (`SET_REPORT`, tür 2, denetim aktarımıyla).
    fn send_output(&mut self, report: &[u8]) -> Result<(), String>;
    /// Feature raporu okur (`GET_REPORT`, tür 3).
    fn get_feature(&mut self, report_id: u8, len: usize) -> Result<Vec<u8>, String>;
    /// Verilen süre kadar bekler.
    fn sleep_ms(&mut self, ms: u32);
}
