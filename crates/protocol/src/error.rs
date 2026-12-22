// SPDX-License-Identifier: AGPL-3.0-only
//! Hata türleri. Kullanıcıya gösterilecek metni uygulama üretir; buradaki
//! `Display` metinleri kısa ve tekniktir.

use std::error::Error;
use std::fmt;

use crate::StepKind;

/// Uygulama dizisi kurulamadı (7.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// Hiçbir düğme Sol Tık değil.
    NoLeftClick,
    /// LED modu `0..5` dışında.
    InvalidLed,
    /// LOD değeri `0..3` dışında.
    InvalidLod,
    /// Düğmeye atanmış makro bulunamadı (`button`: 0'dan başlayan UI sırası).
    MacroNotFound { button: usize, macro_id: u32 },
    /// Makro 71 kayda sığmıyor.
    MacroTooLong { name: String },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoLeftClick => write!(f, "no button is assigned to left click"),
            Self::InvalidLed => write!(f, "LED mode must be 0..5"),
            Self::InvalidLod => write!(f, "LOD must be 0..3"),
            Self::MacroNotFound { button, macro_id } => {
                write!(f, "macro {macro_id} assigned to button {button} not found")
            }
            Self::MacroTooLong { name } => {
                write!(f, "macro {name:?} does not fit into 71 records")
            }
        }
    }
}

impl Error for BuildError {}

/// Ayarlar uygulanamadı.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyError {
    /// Dizi kurulamadı; hiçbir paket gönderilmedi.
    Build(BuildError),
    /// Paket gönderilemedi (`step` 1'den başlar).
    Send {
        step: usize,
        total: usize,
        kind: StepKind,
        cause: String,
    },
}

impl From<BuildError> for ApplyError {
    fn from(e: BuildError) -> Self {
        Self::Build(e)
    }
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Build(e) => write!(f, "invalid settings: {e}"),
            Self::Send {
                step,
                total,
                kind,
                cause,
            } => write!(f, "sending packet {step}/{total} ({kind:?}) failed: {cause}"),
        }
    }
}

impl Error for ApplyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Build(e) => Some(e),
            Self::Send { .. } => None,
        }
    }
}

/// Durum okunamadı.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// Taşıyıcı hatası.
    Transport { command: u8, cause: String },
    /// Yanıt 8 bayttan kısa.
    TooShort { command: u8 },
    /// 4 okumada da yanıt istenen komuta ait değildi.
    UnexpectedReply { command: u8 },
    /// Polling kodu `{1,2,4,8}` dışında.
    InvalidPolling,
    /// Aktif kademe 5'ten büyük.
    InvalidStage,
    /// LED modu 5'ten büyük.
    InvalidLed,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport { command, cause } => {
                write!(f, "query 0x{command:02X} failed: {cause}")
            }
            Self::TooShort { command } => write!(f, "reply to 0x{command:02X} is too short"),
            Self::UnexpectedReply { command } => {
                write!(f, "no matching reply to 0x{command:02X}")
            }
            Self::InvalidPolling => write!(f, "device reported an invalid polling rate"),
            Self::InvalidStage => write!(f, "device reported an invalid DPI stage"),
            Self::InvalidLed => write!(f, "device reported an invalid LED mode"),
        }
    }
}

impl Error for ReadError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_error_wraps_build_error() {
        let e: ApplyError = BuildError::InvalidLod.into();
        assert_eq!(e, ApplyError::Build(BuildError::InvalidLod));
        assert!(e.source().is_some());
        let s = ApplyError::Send {
            step: 3,
            total: 7,
            kind: StepKind::Dpi,
            cause: "x".into(),
        };
        assert!(s.source().is_none());
        assert!(s.to_string().contains("3/7"));
    }

    #[test]
    fn display_is_not_empty() {
        let errors: Vec<Box<dyn Error>> = vec![
            Box::new(BuildError::NoLeftClick),
            Box::new(BuildError::InvalidLed),
            Box::new(BuildError::MacroNotFound { button: 2, macro_id: 9 }),
            Box::new(BuildError::MacroTooLong { name: "a".into() }),
            Box::new(ReadError::TooShort { command: 0x81 }),
            Box::new(ReadError::UnexpectedReply { command: 0x84 }),
            Box::new(ReadError::InvalidPolling),
            Box::new(ReadError::Transport {
                command: 0x80,
                cause: "io".into(),
            }),
        ];
        for e in errors {
            assert!(!e.to_string().is_empty());
        }
        assert!(ReadError::TooShort { command: 0x81 }.to_string().contains("0x81"));
    }
}
