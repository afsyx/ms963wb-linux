// SPDX-License-Identifier: AGPL-3.0-only
//! AppImage'ın kendini `~/.local` altına kurması, güncellemesi ve kaldırması. Ağ erişimi yoktur.
use std::cmp::Ordering;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::i18n::{tr, trf};
use crate::ini::Ini;
use crate::storage::home_dir;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Kaynaktan derleme veya paket: özellik kapalı.
    NotAppImage,
    RunningInstalled,
    NotInstalled,
    InstalledOlder,
    InstalledSame,
    InstalledNewer,
}

const ICON: &[u8] = include_bytes!("../packaging/havit-ms963wb.svg");

fn data(p: &str) -> PathBuf {
    home_dir().join(".local/share").join(p)
}
pub fn installed_path() -> PathBuf {
    data("havit-ms963wb/Havit-MS963WB.AppImage")
}
fn meta_path() -> PathBuf {
    data("havit-ms963wb/install.ini")
}
fn desktop_path() -> PathBuf {
    data("applications/havit-ms963wb.desktop")
}
fn icon_path() -> PathBuf {
    data("icons/hicolor/scalable/apps/havit-ms963wb.svg")
}

fn app_image() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.exists())
}

/// Noktalı sayısal karşılaştırma: "1.2.10" > "1.2.9".
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn parts(v: &str) -> Vec<u32> {
        let mut out = Vec::new();
        for p in v.split('.') {
            let digits: String = p.chars().take_while(char::is_ascii_digit).collect();
            let Ok(n) = digits.parse() else { break };
            out.push(n);
            if digits.len() != p.len() {
                break;
            }
        }
        out
    }
    parts(a).cmp(&parts(b))
}

pub fn installed_version() -> String {
    if !installed_path().exists() {
        return String::new();
    }
    Ini::load_lenient(&meta_path()).string("Version").unwrap_or_default()
}

pub fn state(running: &str) -> State {
    let Some(me) = app_image() else { return State::NotAppImage };
    let installed = installed_path();
    if !installed.exists() {
        return State::NotInstalled;
    }
    if fs::canonicalize(me).ok() == fs::canonicalize(&installed).ok() {
        return State::RunningInstalled;
    }
    let v = installed_version();
    match if v.is_empty() { Ordering::Less } else { compare_versions(&v, running) } {
        Ordering::Less => State::InstalledOlder,
        Ordering::Equal => State::InstalledSame,
        Ordering::Greater => State::InstalledNewer,
    }
}

/// Önce geçici adla kopyalar, sonra yeniden adlandırır; hata olursa eski kurulum bozulmaz.
fn copy_replace(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(d) = dst.parent() {
        let _ = fs::create_dir_all(d);
    }
    let tmp = dst.with_extension("AppImage.new");
    let _ = fs::remove_file(&tmp);
    fs::copy(src, &tmp)
        .and_then(|_| fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)))
        .map_err(|_| {
            let _ = fs::remove_file(&tmp);
            trf("Kopyalanamadı: %1", &[&dst.display()])
        })?;
    fs::rename(&tmp, dst).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        trf("Güncellenemedi: %1", &[&dst.display()])
    })
}

pub fn install(running: &str) -> Result<(), String> {
    let me = app_image().ok_or_else(|| tr("Uygulama AppImage olarak çalışmıyor.").to_owned())?;
    let installed = installed_path();
    copy_replace(&me, &installed)?;

    let icon = icon_path();
    if let Some(d) = icon.parent() {
        let _ = fs::create_dir_all(d);
    }
    let _ = fs::write(&icon, ICON);

    let desktop = desktop_path();
    if let Some(d) = desktop.parent() {
        let _ = fs::create_dir_all(d);
    }
    fs::write(
        &desktop,
        format!(
            "[Desktop Entry]\nType=Application\nName=MS963WB for Linux\n\
             Comment=Unofficial community software for the MS963WB mouse\n\
             Exec=\"{}\"\nIcon=havit-ms963wb\nTerminal=false\n\
             Categories=Settings;HardwareSettings;\nKeywords=mouse;ms963wb;macro;dpi;led;gaming;\n",
            installed.display()
        ),
    )
    .map_err(|_| tr("Menü kısayolu yazılamadı.").to_owned())?;

    let mut meta = Ini::load_lenient(&meta_path());
    meta.set("Version", running);
    let _ = meta.save(&meta_path());
    Ok(())
}

pub fn uninstall(config_dir: &Path, remove_settings: bool) -> Result<(), String> {
    crate::hold_service::remove_for_uninstall();
    let mut ok = true;
    for p in [installed_path(), desktop_path(), icon_path(), meta_path()] {
        if p.exists() && fs::remove_file(&p).is_err() {
            ok = false;
        }
    }
    if let Some(d) = installed_path().parent() {
        let _ = fs::remove_dir(d);
    }
    if remove_settings && config_dir.exists() && fs::remove_dir_all(config_dir).is_err() {
        ok = false;
    }
    if ok { Ok(()) } else { Err(tr("Bazı dosyalar silinemedi.").to_owned()) }
}
