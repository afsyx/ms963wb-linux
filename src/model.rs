// SPDX-License-Identifier: AGPL-3.0-only
//! 5 profil + makro listesi ve kuralları.
use crate::i18n::{tr, trf};
use crate::protocol::ButtonFunction;
use crate::types::{Macro, PROFILE_COUNT, Profile};

#[derive(Clone, Debug)]
pub struct Model {
    pub profiles: [Profile; PROFILE_COUNT],
    active: usize,
    macros: Vec<Macro>,
    next_macro_id: u32,
    pub use_hold_service: bool,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

fn default_name(index: usize) -> String {
    format!("Config{}", index + 1)
}

impl Model {
    pub fn new() -> Self {
        Self {
            profiles: std::array::from_fn(|i| Profile::factory(&default_name(i))),
            active: 0,
            macros: Vec::new(),
            next_macro_id: 1,
            use_hold_service: true,
        }
    }
    pub fn active_index(&self) -> usize {
        self.active
    }
    pub fn set_active_index(&mut self, i: usize) -> bool {
        if i >= PROFILE_COUNT {
            return false;
        }
        self.active = i;
        true
    }
    pub fn active(&self) -> &Profile {
        &self.profiles[self.active]
    }
    pub fn active_mut(&mut self) -> &mut Profile {
        &mut self.profiles[self.active]
    }
    pub fn reset_profile(&mut self, i: usize) {
        if i < PROFILE_COUNT {
            self.profiles[i] = Profile::factory(&default_name(i));
        }
    }
    pub fn macros(&self) -> &[Macro] {
        &self.macros
    }
    pub fn find_macro(&self, id: u32) -> Option<&Macro> {
        self.macros.iter().find(|m| m.id == id)
    }
    pub fn find_macro_mut(&mut self, id: u32) -> Option<&mut Macro> {
        self.macros.iter_mut().find(|m| m.id == id)
    }
    pub fn add_macro(&mut self, mut m: Macro) -> u32 {
        if m.id == 0 {
            m.id = self.next_macro_id;
            self.next_macro_id += 1;
        } else if m.id >= self.next_macro_id {
            self.next_macro_id = m.id.wrapping_add(1);
        }
        let id = m.id;
        self.macros.push(m);
        id
    }
    pub fn set_macros(&mut self, macros: Vec<Macro>) {
        self.next_macro_id = macros.iter().map(|m| m.id).max().unwrap_or(0).wrapping_add(1);
        self.macros = macros;
    }
    pub fn is_macro_in_use(&self, id: u32) -> bool {
        self.profiles
            .iter()
            .flat_map(|p| &p.buttons)
            .any(|b| b.is(ButtonFunction::Macro) && b.macro_id == id)
    }
    pub fn remove_macro(&mut self, id: u32) -> Result<(), String> {
        if self.is_macro_in_use(id) {
            return Err(tr("Bu makro bir profilde kullanıldığı için silinemez.").to_owned());
        }
        let before = self.macros.len();
        self.macros.retain(|m| m.id != id);
        if self.macros.len() == before {
            return Err(trf("Makro bulunamadı (id=%1).", &[&id]));
        }
        Ok(())
    }
}

pub fn validate_profile(p: &Profile) -> Result<(), String> {
    if !p.buttons.iter().any(|b| b.is(ButtonFunction::LeftClick)) {
        return Err(tr("En az bir tuş 'Sol Tık' olarak yapılandırılmalıdır.").to_owned());
    }
    if p.lod > 3 {
        return Err(tr("LOD değeri 0..3 aralığında olmalıdır.").to_owned());
    }
    if p.led > 5 {
        return Err(tr("Geçersiz LED modu.").to_owned());
    }
    Ok(())
}

pub fn validate_macro(m: &Macro) -> Result<(), String> {
    if m.name.trim().is_empty() {
        return Err(tr("Makro adı boş olamaz.").to_owned());
    }
    if m.loop_count < 1 || m.loop_count > 0xFFFD {
        return Err(tr("Döngü sayısı 1..65533 aralığında olmalıdır.").to_owned());
    }
    if m.events.is_empty() {
        return Err(tr("Makro en az bir olay içermelidir.").to_owned());
    }
    Ok(())
}
