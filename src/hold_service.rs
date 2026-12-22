// SPDX-License-Identifier: AGPL-3.0-only
//! `havit-hold` yardımcısının kullanıcı dizinine kurulması ve systemd kullanıcı servisleri.
//! Sistem dizinlerine yazılmaz. Orta tuş filtresinin durumu birim dosyasının varlığından okunur.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::hold_map::{self, HoldEntry};
use crate::i18n::{tr, trf};
use crate::storage::home_dir;

const TIMEOUT: Duration = Duration::from_secs(4);
const HOLD: &str = "havit-hold.service";
const BOUNCE: &str = "havit-bounce.service";

fn unit_path(name: &str) -> PathBuf {
    home_dir().join(".config/systemd/user").join(name)
}
pub fn helper_path() -> PathBuf {
    home_dir().join(".local/bin/havit-hold")
}

fn is_executable(p: &Path) -> bool {
    p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn find_helper() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("havit-hold")));
    let in_path = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).map(|d| d.join("havit-hold")).collect::<Vec<_>>())
        .unwrap_or_default();
    beside.into_iter().chain(in_path).find(|p| is_executable(p))
}

/// AppImage'ın kendi kitaplık yolu çocuk süreçlere sızmasın.
fn command(program: &str) -> Command {
    let mut c = Command::new(program);
    c.env_remove("LD_LIBRARY_PATH").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    c
}

/// Süreci çalıştırır, en çok 4 sn bekler; çıkış kodu 0 ise `true`.
fn run(cmd: &mut Command) -> bool {
    let Ok(mut child) = cmd.spawn() else { return false };
    let end = Instant::now() + TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

pub(crate) fn systemctl(args: &[&str]) -> bool {
    run(command("systemctl").arg("--user").args(args))
}

/// Kurulu kopya güncel değilse kopyalar. `Some(true)`: kopyalandı, `Some(false)`: zaten güncel, `None`: hata.
fn install_helper(src: &Path, dst: &Path) -> Option<bool> {
    let s = src.metadata().ok()?;
    if let Ok(d) = dst.metadata()
        && d.len() == s.len()
        && d.modified().ok()? >= s.modified().ok()?
    {
        return Some(false);
    }
    fs::create_dir_all(dst.parent()?).ok()?;
    let _ = fs::remove_file(dst); // çalışan ikilinin üzerine yazılamaz
    fs::copy(src, dst).ok()?;
    fs::set_permissions(dst, fs::Permissions::from_mode(0o755)).ok()?;
    Some(true)
}

/// Filtre açıksa hold servisi fiziksel fare yerine filtrenin sanal faresini dinler.
fn hold_exec(helper: &Path) -> String {
    let h = helper.display();
    if bounce_enabled() { format!("{h} --dev \"havit-bounce virtual mouse\"") } else { h.to_string() }
}

fn write_unit(name: &str, exec: &str) -> std::io::Result<()> {
    let description = if name == BOUNCE {
        "Havit MS963WB orta tus cift basma (bounce) filtresi (resmi olmayan topluluk yazilimi)"
    } else {
        "Havit MS963WB yan dugmeler icin gercek basili tutma (resmi olmayan topluluk yazilimi)"
    };
    let path = unit_path(name);
    if let Some(d) = path.parent() {
        fs::create_dir_all(d)?;
    }
    fs::write(
        path,
        format!(
            "[Unit]\nDescription={description}\n\n[Service]\nExecStart={exec}\nRestart=on-failure\nRestartSec=3\n\n\
             [Install]\nWantedBy=default.target\n"
        ),
    )
}

fn save_map(dir: &Path, entries: &[HoldEntry]) -> Result<(), String> {
    hold_map::save(&dir.join("hold.ini"), entries).map_err(|e| trf("Tuş tutma ayarı yazılamadı: %1", &[&e]))
}

/// Ayarı yazar, yardımcıyı kurar ve servisi başlatır. Boş listede çalışan yardımcı fareyi kendisi bırakır.
pub fn sync(config_dir: &Path, entries: &[HoldEntry]) -> Result<(), String> {
    save_map(config_dir, entries)?;
    if entries.is_empty() {
        return Ok(());
    }
    let src = find_helper()
        .ok_or_else(|| tr("havit-hold yardımcısı bulunamadı; basılı tutma çalışmaz.").to_owned())?;
    let dst = helper_path();
    let copied = install_helper(&src, &dst).ok_or_else(|| trf("havit-hold kurulamadı: %1", &[&dst.display()]))?;
    write_unit(HOLD, &hold_exec(&dst)).map_err(|_| tr("havit-hold servisi yazılamadı.").to_owned())?;
    if systemctl(&["daemon-reload"]) && systemctl(&["enable", "--now", HOLD]) {
        if copied {
            systemctl(&["restart", HOLD]);
        }
        return Ok(());
    }
    // systemd kullanıcı oturumu yoksa oturum boyunca çalışan ayrık süreç.
    if !run(command("pgrep").args(["-x", "havit-hold"])) {
        use std::os::unix::process::CommandExt;
        let _ = command(&dst.to_string_lossy()).process_group(0).spawn();
    }
    Ok(())
}

pub fn disable(config_dir: &Path) -> Result<(), String> {
    save_map(config_dir, &[])?;
    if unit_path(HOLD).exists() {
        systemctl(&["disable", "--now", HOLD]);
    }
    Ok(())
}

pub fn bounce_enabled() -> bool {
    unit_path(BOUNCE).exists()
}

/// Atama servisi varsa doğru fareyi dinleyecek şekilde yeniden yazar; yalnız çalışıyorsa yeniden başlatır.
fn retarget_hold() {
    if unit_path(HOLD).exists() {
        let _ = write_unit(HOLD, &hold_exec(&helper_path()));
        systemctl(&["daemon-reload"]);
        systemctl(&["try-restart", HOLD]);
    }
}

pub fn set_bounce(enabled: bool) -> Result<(), String> {
    if !enabled {
        systemctl(&["disable", "--now", BOUNCE]);
        let _ = fs::remove_file(unit_path(BOUNCE));
        retarget_hold();
        return Ok(());
    }
    let src = find_helper()
        .ok_or_else(|| tr("havit-hold yardımcısı bulunamadı; orta tuş filtresi kurulamadı.").to_owned())?;
    let dst = helper_path();
    install_helper(&src, &dst).ok_or_else(|| trf("havit-hold kurulamadı: %1", &[&dst.display()]))?;
    write_unit(BOUNCE, &format!("{} --bounce-middle", dst.display()))
        .map_err(|_| tr("Orta tuş filtresi servisi yazılamadı.").to_owned())?;
    systemctl(&["daemon-reload"]);
    if !systemctl(&["enable", "--now", BOUNCE]) {
        return Err(tr("Orta tuş filtresi servisi başlatılamadı (systemd kullanıcı oturumu gerekli).").to_owned());
    }
    retarget_hold();
    Ok(())
}

pub(crate) fn remove_for_uninstall() {
    let unit = unit_path(HOLD);
    if unit.exists() {
        systemctl(&["disable", "--now", HOLD]);
        let _ = fs::remove_file(unit);
        systemctl(&["daemon-reload"]);
    }
    let _ = fs::remove_file(helper_path());
}
