// SPDX-License-Identifier: AGPL-3.0-only
//! Uygulamanın kendi veri türleri. Dosyadan gelen bilinmeyen işlev numaraları kaybolmasın diye
//! işlev burada ham sayı olarak tutulur; protokol türüne yalnız cihaza yazarken çevrilir.
use crate::protocol::{self, ButtonBinding, ButtonFunction, Settings};

pub use protocol::{BUTTON_COUNT, DPI_STAGE_COUNT, LoopMode, Macro, MAX_MACRO_RECORDS, modifier};

pub const PROFILE_COUNT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub func: u32,
    pub macro_id: u32,
    pub modifiers: u8,
    pub key: u8,
    pub custom_code: u32,
}

impl Binding {
    pub const fn raw(func: u32) -> Self {
        Self { func, macro_id: 0, modifiers: 0, key: 0, custom_code: 0 }
    }
    pub fn new(f: ButtonFunction) -> Self {
        Self::raw(f.id() as u32)
    }
    pub fn combo(modifiers: u8, key: u8) -> Self {
        Self { modifiers, key, ..Self::new(ButtonFunction::KeyCombo) }
    }
    pub fn assigned_macro(id: u32) -> Self {
        Self { macro_id: id, ..Self::new(ButtonFunction::Macro) }
    }
    pub fn function(&self) -> Option<ButtonFunction> {
        u8::try_from(self.func).ok().and_then(ButtonFunction::from_id)
    }
    pub fn is(&self, f: ButtonFunction) -> bool {
        self.function() == Some(f)
    }
    /// Bilinmeyen işlev cihaza "boş" (0) kod olarak yazılır.
    pub fn to_protocol(&self) -> ButtonBinding {
        match self.function() {
            Some(function) => ButtonBinding {
                function,
                macro_id: self.macro_id,
                modifiers: self.modifiers,
                key: self.key,
                custom_code: self.custom_code,
            },
            None => ButtonBinding::new(ButtonFunction::Disable),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub buttons: [Binding; BUTTON_COUNT],
    pub dpi: [u16; DPI_STAGE_COUNT],
    pub active_stage: u8,
    pub polling: u8,
    pub lod: u8,
    pub fire_ms: u16,
    pub led: u8,
}

impl Profile {
    pub fn factory(name: &str) -> Self {
        let s = Settings::factory();
        Self {
            name: name.to_owned(),
            buttons: s.buttons.map(|b| Binding::new(b.function)),
            dpi: s.dpi,
            active_stage: s.active_stage,
            polling: s.polling,
            lod: s.lod,
            fire_ms: s.fire_ms,
            led: s.led,
        }
    }
    pub fn to_settings(&self) -> Settings {
        Settings {
            buttons: self.buttons.map(|b| b.to_protocol()),
            dpi: self.dpi,
            active_stage: self.active_stage,
            polling: self.polling,
            lod: self.lod,
            led: self.led,
            fire_ms: self.fire_ms,
        }
    }
}
