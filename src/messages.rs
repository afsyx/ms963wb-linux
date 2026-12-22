// SPDX-License-Identifier: AGPL-3.0-only
//! Protokol hatalarının ve paket adımlarının kullanıcıya gösterilen metinleri.
use crate::i18n::{tr, trf};
use crate::protocol::{ApplyError, BuildError, MAX_MACRO_RECORDS, ReadError, StepKind};

pub fn build_error(e: &BuildError) -> String {
    match e {
        BuildError::NoLeftClick => tr("En az bir tuş 'Sol Tık' olarak yapılandırılmalıdır.").to_owned(),
        BuildError::InvalidLed => tr("Geçersiz LED modu.").to_owned(),
        BuildError::InvalidLod => tr("LOD değeri 0..3 aralığında olmalıdır.").to_owned(),
        BuildError::MacroNotFound { button, macro_id } => {
            trf("Tuş %1 için atanan makro bulunamadı (id=%2)", &[&(button + 1), macro_id])
        }
        BuildError::MacroTooLong { name } => {
            trf("Makro \"%1\" donanım sınırını (%2 kayıt) aşıyor.", &[name, &MAX_MACRO_RECORDS])
        }
    }
}

pub fn apply_error(e: &ApplyError) -> String {
    match e {
        ApplyError::Build(b) => build_error(b),
        ApplyError::Send { step, total, kind, cause } => {
            trf("Adım %1/%2 gönderilemedi (%3): %4", &[step, total, &step_text(*kind), cause])
        }
    }
}

pub fn read_error(e: &ReadError) -> String {
    let cmd = |c: &u8, what: &str| trf("Komut 0x%1 okunamadı: %2", &[&format!("{c:02x}"), &what]);
    match e {
        ReadError::Transport { command, cause } => cmd(command, cause),
        ReadError::TooShort { command } => cmd(command, tr("yanıt çok kısa")),
        ReadError::UnexpectedReply { command } => cmd(command, tr("beklenmeyen komut yanıtı")),
        ReadError::InvalidPolling => tr("Cihazdan geçersiz polling rate değeri okundu.").to_owned(),
        ReadError::InvalidStage => tr("Cihazdan geçersiz DPI kademesi okundu.").to_owned(),
        ReadError::InvalidLed => tr("Cihazdan geçersiz LED modu okundu.").to_owned(),
    }
}

pub fn step_text(kind: StepKind) -> String {
    let text: String = match kind {
        StepKind::BeginWrite => "Yazma oturumunu başlat".into(),
        StepKind::MacroHeader { slot, chunk } => format!("Makro {slot} parça {chunk} başlığı"),
        StepKind::MacroData { slot, chunk } => format!("Makro {slot} parça {chunk} verisi"),
        StepKind::KeyMapHeader { chunk } => format!("Tuş haritası parça {chunk} başlığı"),
        StepKind::KeyMapData { chunk } => format!("Tuş haritası parça {chunk} verisi"),
        StepKind::Led => "LED efekti".into(),
        StepKind::Dpi => "DPI kademeleri".into(),
        StepKind::Polling => "Polling rate".into(),
        StepKind::Fire => "Fire speed".into(),
        StepKind::ActiveStage => "Aktif DPI kademesi".into(),
        StepKind::Commit => "Flash'a kaydet".into(),
    };
    match kind.command() {
        Some(c) => format!("{text} (0x{c:02X})"),
        None => text,
    }
}
