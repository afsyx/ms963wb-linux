// SPDX-License-Identifier: AGPL-3.0-only
mod common;

use std::cmp::Ordering;

use common::TempDir;
use ms963wb::self_install::{self as si, State};

// Ortam değişkenleri süreç geneline ait olduğundan bu dosyada tek test vardır.
#[test]
fn lifecycle() {
    assert_eq!(si::compare_versions("1.2.10", "1.2.9"), Ordering::Greater);
    assert_eq!(si::compare_versions("1.0.0", "1.0.0"), Ordering::Equal);
    assert_eq!(si::compare_versions("0.9", "1.0"), Ordering::Less);
    assert_eq!(si::compare_versions("2.0", "1.9"), Ordering::Greater);

    let home = TempDir::new("home");
    let fake = home.file("Fake.AppImage");
    std::fs::write(&fake, "x").unwrap();
    // SAFETY: bu süreçte başka iş parçacığı ortamı okumaz.
    unsafe {
        std::env::set_var("HOME", home.path());
        std::env::remove_var("APPIMAGE");
    }
    assert_eq!(si::state("1.0.0"), State::NotAppImage);
    assert!(si::install("1.0.0").is_err());

    unsafe { std::env::set_var("APPIMAGE", &fake) };
    assert_eq!(si::state("1.0.0"), State::NotInstalled);
    si::install("1.0.0").unwrap();
    assert!(si::installed_path().exists());
    assert!(home.file(".local/share/applications/havit-ms963wb.desktop").exists());
    assert_eq!(si::installed_version(), "1.0.0");
    assert_eq!(si::state("1.0.0"), State::InstalledSame);
    assert_eq!(si::state("1.1.0"), State::InstalledOlder);
    assert_eq!(si::state("0.9.0"), State::InstalledNewer);
    si::install("1.1.0").unwrap();
    assert_eq!(si::installed_version(), "1.1.0");
    unsafe { std::env::set_var("APPIMAGE", si::installed_path()) };
    assert_eq!(si::state("1.1.0"), State::RunningInstalled);

    std::fs::create_dir_all(home.file("cfg")).unwrap();
    si::uninstall(&home.file("cfg"), false).unwrap();
    assert!(!si::installed_path().exists());
    assert!(home.file("cfg").exists());
    si::uninstall(&home.file("cfg"), true).unwrap();
    assert!(!home.file("cfg").exists());
}
