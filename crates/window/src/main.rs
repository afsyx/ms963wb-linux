// SPDX-License-Identifier: AGPL-3.0-only
mod bridge;

use std::process::ExitCode;
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use cxx_qt_lib::{QByteArray, QGuiApplication, QQmlApplicationEngine, QString, QUrl};

use ms963wb::cli::{self, Parsed, Spec};
use ms963wb::controller::Controller;
use ms963wb::i18n::{self, tr};
use ms963wb::ini::Ini;
use ms963wb::transport::{HidrawTransport, enumerate_hidraw};
use ms963wb::ui::{Poster, Ui};
use ms963wb::{VERSION, storage};

struct Start {
    at: Instant,
    smoke: bool,
}

static START: OnceLock<Start> = OnceLock::new();
static OPENED: AtomicBool = AtomicBool::new(false);

fn rss_kb() -> i64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:"))?.split_whitespace().nth(1)?.parse().ok())
        .unwrap_or(-1)
}

fn system_locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .find(|v| !v.is_empty())
        .unwrap_or_default()
}

fn main() -> ExitCode {
    let started = Instant::now();
    let config = storage::default_config_dir();
    let saved = Ini::load_lenient(&storage::state_file(&config)).string("Language").unwrap_or_default();
    i18n::set_language(i18n::choose(&saved, &system_locale()));

    let spec = Spec {
        name: "havit-ms963wb",
        version: VERSION,
        description: tr("Havit MS963WB Kontrol Uygulaması"),
        options: &[("smoke-test", tr("Pencereyi aç, başlangıç süresi ve bellek kullanımını yazıp çık"))],
    };
    let options = match cli::parse(&spec, std::env::args()) {
        Parsed::Run(o) => o,
        Parsed::Exit(code) => return ExitCode::from(code),
    };

    let _ = START.set(Start { at: started, smoke: options.iter().any(|o| o == "smoke-test") });

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("havit-ms963wb: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Arayüzün QML tarafından istenen mantığı.
fn open_ui(post: Poster) -> Rc<Ui> {
    let config = storage::default_config_dir();
    let controller = Controller::new(&config, Box::new(HidrawTransport::default()), Box::new(enumerate_hidraw));
    OPENED.store(true, Ordering::Relaxed);
    Ui::new(controller, Some(post))
}

fn run() -> Result<(), &'static str> {
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    {
        let mut app = app.as_mut().ok_or("Qt")?;
        app.as_mut().set_application_name(&QString::from("havit-ms963wb"));
        app.set_application_version(&QString::from(VERSION));
    }
    // Masaüstü pencereyi simgesi ve menü kaydıyla bu kimlikten eşleştirir.
    QGuiApplication::set_desktop_file_name(&QString::from("havit-ms963wb"));
    bridge::ffi::set_window_icon(&QByteArray::from(&include_bytes!("../../../packaging/havit-ms963wb.svg")[..]));
    let url = QUrl::from("qrc:/qt/qml/MS963WB/qml/Main.qml");
    engine.as_mut().ok_or("QML")?.load(&url);
    if !OPENED.load(Ordering::Relaxed) {
        return Err("window could not be created");
    }
    app.as_mut().ok_or("Qt")?.exec();
    Ok(())
}
