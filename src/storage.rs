// SPDX-License-Identifier: AGPL-3.0-only
//! `~/.config/havit-ms963wb/` altındaki profil, makro ve durum dosyaları.
use std::path::{Path, PathBuf};

use crate::i18n::{tr, trf};
use crate::ini::Ini;
use crate::model::Model;
use crate::protocol::MacroEvent;
use crate::types::{Binding, DPI_STAGE_COUNT, LoopMode, Macro, PROFILE_COUNT, Profile};

pub fn home_dir() -> PathBuf {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

pub fn default_config_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home_dir().join(".config"));
    base.join("havit-ms963wb")
}

pub fn state_file(dir: &Path) -> PathBuf {
    dir.join("state.ini")
}

pub fn save_profile(path: &Path, p: &Profile) -> Result<(), String> {
    let mut ini = Ini::new();
    ini.set("Profile/Name", &p.name);
    ini.set("Profile/PollingRate", p.polling);
    ini.set("Profile/LOD", p.lod);
    ini.set("Profile/FireSpeedMs", p.fire_ms);
    ini.set("Profile/LedMode", p.led);
    ini.set("DPI/activeDpiStage", p.active_stage.min(DPI_STAGE_COUNT as u8 - 1));
    for (i, v) in p.dpi.iter().enumerate() {
        ini.set(&format!("DPI/Stage{}", i + 1), v);
    }
    for (i, b) in p.buttons.iter().enumerate() {
        let key = |n: &str| format!("Buttons/Button{}_{n}", i + 1);
        ini.set(&key("FuncId"), b.func);
        ini.set(&key("MacroId"), b.macro_id);
        ini.set(&key("ComboMods"), b.modifiers);
        ini.set(&key("ComboKey"), b.key);
        ini.set(&key("CustomCode"), b.custom_code);
    }
    ini.save(path).map_err(|_| trf("INI dosyası kaydedilemedi: %1", &[&path.display()]))
}

pub fn load_profile(path: &Path) -> Result<Profile, String> {
    if !path.exists() {
        return Err(trf("INI dosyası bulunamadı: %1", &[&path.display()]));
    }
    let ini = Ini::load(path)
        .ok()
        .filter(|i| i.has_group("Profile"))
        .ok_or_else(|| trf("Geçersiz metin profil INI dosyası: %1", &[&path.display()]))?;
    let mut p = Profile::factory("Config1");
    if let Some(name) = ini.string("Profile/Name") {
        p.name = name;
    }
    p.polling = ini.int("Profile/PollingRate", 2) as u8;
    p.lod = ini.int("Profile/LOD", 2).clamp(0, 3) as u8;
    p.fire_ms = ini.int("Profile/FireSpeedMs", 40).clamp(10, 300) as u16;
    p.led = ini.int("Profile/LedMode", 0).clamp(0, 5) as u8;
    p.active_stage = ini.int("DPI/activeDpiStage", 0).clamp(0, DPI_STAGE_COUNT as i32 - 1) as u8;
    for (i, v) in p.dpi.iter_mut().enumerate() {
        *v = ini.int(&format!("DPI/Stage{}", i + 1), *v as i32) as u16;
    }
    for (i, b) in p.buttons.iter_mut().enumerate() {
        let get = |n: &str, d: u32| ini.uint(&format!("Buttons/Button{}_{n}", i + 1), d);
        *b = Binding {
            func: get("FuncId", b.func),
            macro_id: get("MacroId", 0),
            modifiers: get("ComboMods", 0) as u8,
            key: get("ComboKey", 0) as u8,
            custom_code: get("CustomCode", 0),
        };
    }
    Ok(p)
}

pub fn save_macros(path: &Path, macros: &[Macro]) -> Result<(), String> {
    let mut ini = Ini::new();
    ini.set("Macros/size", macros.len());
    for (i, m) in macros.iter().enumerate() {
        let key = |n: &str| format!("Macros/{}/{n}", i + 1);
        ini.set(&key("Id"), m.id);
        ini.set(&key("Name"), &m.name);
        ini.set(&key("LoopMode"), m.loop_mode.code());
        ini.set(&key("LoopCount"), m.loop_count);
        ini.set(&key("IgnoreDelay"), m.ignore_delay);
        ini.set(&key("Events/size"), m.events.len());
        for (e, ev) in m.events.iter().enumerate() {
            let (kind, value) = ev.to_file();
            ini.set(&key(&format!("Events/{}/Kind", e + 1)), kind);
            ini.set(&key(&format!("Events/{}/Value", e + 1)), value);
        }
    }
    ini.save(path).map_err(|_| trf("Makro INI dosyası kaydedilemedi: %1", &[&path.display()]))
}

pub fn load_macros(path: &Path) -> Result<Vec<Macro>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let ini = Ini::load(path).map_err(|_| trf("Makro INI dosyası okunamadı: %1", &[&path.display()]))?;
    let mut out = Vec::new();
    for i in 1..=ini.int("Macros/size", 0) {
        let key = |n: &str| format!("Macros/{i}/{n}");
        let id = ini.uint(&key("Id"), 0);
        if id == 0 {
            continue;
        }
        let events = (1..=ini.int(&key("Events/size"), 0))
            .filter_map(|e| {
                MacroEvent::from_file(
                    ini.uint(&key(&format!("Events/{e}/Kind")), 0),
                    ini.uint(&key(&format!("Events/{e}/Value")), 0),
                )
            })
            .collect();
        out.push(Macro {
            id,
            name: ini.string(&key("Name")).unwrap_or_default(),
            loop_mode: LoopMode::from_code(ini.int(&key("LoopMode"), 2).clamp(0, 2) as u8).unwrap_or(LoopMode::Times),
            loop_count: ini.int(&key("LoopCount"), 1).clamp(1, 0xFFFD) as u16,
            ignore_delay: ini.boolean(&key("IgnoreDelay"), false),
            events,
        });
    }
    Ok(out)
}

/// `state.ini` içindeki tek bir değeri, diğerlerine dokunmadan günceller.
pub fn set_state(dir: &Path, values: &[(&str, &dyn std::fmt::Display)]) -> std::io::Result<()> {
    let path = state_file(dir);
    let mut ini = Ini::load_lenient(&path);
    for (k, v) in values {
        ini.set(k, v);
    }
    ini.save(&path)
}

pub fn save_workspace(dir: &Path, model: &Model) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|_| trf("Yapılandırma klasörü oluşturulamadı: %1", &[&dir.display()]))?;
    for (i, p) in model.profiles.iter().enumerate() {
        save_profile(&dir.join(format!("profile{}.ini", i + 1)), p)?;
    }
    save_macros(&dir.join("macros.ini"), model.macros())?;
    set_state(dir, &[("ActiveProfile", &model.active_index()), ("useHoldService", &model.use_hold_service)])
        .map_err(|_| tr("Durum dosyası kaydedilemedi.").to_owned())
}

/// Hatada durur; o ana kadar okunan profiller modelde kalır.
pub fn load_workspace(dir: &Path, model: &mut Model) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    for i in 0..PROFILE_COUNT {
        let path = dir.join(format!("profile{}.ini", i + 1));
        if path.exists() {
            model.profiles[i] = load_profile(&path)?;
        }
    }
    model.set_macros(load_macros(&dir.join("macros.ini"))?);
    let path = state_file(dir);
    if path.exists() {
        let state = Ini::load_lenient(&path);
        if let Ok(i) = usize::try_from(state.int("ActiveProfile", 0)) {
            model.set_active_index(i);
        }
        model.use_hold_service = state.boolean("useHoldService", true);
    }
    Ok(())
}
