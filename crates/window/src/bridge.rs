// SPDX-License-Identifier: AGPL-3.0-only
//! QML ile Rust arasındaki tek nesne. Durum değişiklikleri ad ve JSON olarak QML'e gider.
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use ms963wb::i18n::tr;
use ms963wb::ui::{Ui, UiJob};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;
        include!("icon.h");
        #[rust_name = "set_window_icon"]
        fn setWindowIcon(svg: &QByteArray);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Bridge = super::BridgeRust;

        /// Değişen durum değeri.
        #[qsignal]
        fn changed(self: Pin<&mut Bridge>, name: &QString, json: &QString);

        /// Bu kadar milisaniye sonra `tick` çağrılmalı.
        #[qsignal]
        fn wake(self: Pin<&mut Bridge>, ms: i32);

        #[qinvokable]
        fn start(self: Pin<&mut Bridge>);
        #[qinvokable]
        fn tick(self: Pin<&mut Bridge>);
        #[qinvokable]
        fn edit(self: Pin<&mut Bridge>, name: &QString, text: &QString);
        #[qinvokable]
        fn act(self: Pin<&mut Bridge>, name: &QString, arg: i32);
        #[qinvokable]
        fn key(self: Pin<&mut Bridge>, key: i32, modifiers: i32, repeat: bool, pressed: bool) -> bool;
        #[qinvokable]
        fn mouse(self: Pin<&mut Bridge>, button: i32, pressed: bool) -> bool;
        #[qinvokable]
        fn closing(self: &Bridge);
        #[qinvokable]
        fn translate(self: &Bridge, text: &QString) -> QString;
        #[qinvokable]
        fn smoke(self: &Bridge) -> bool;
        #[qinvokable]
        fn smoke_done(self: &Bridge, width: i32, height: i32);
        /// Pencereyi süren deneme betiği; yalnız geliştirme derlemesinde vardır.
        #[qinvokable]
        fn test_script(self: &Bridge) -> QString;
    }

    impl cxx_qt::Threading for Bridge {}
}

#[derive(Default)]
pub struct BridgeRust {
    ui: Option<Rc<Ui>>,
}

impl ffi::Bridge {
    fn start(mut self: Pin<&mut Self>) {
        let thread = self.qt_thread();
        let post = Arc::new(move |job: UiJob| {
            // Pencere bu arada kapandıysa iş düşer.
            let _ = thread.queue(move |bridge| bridge.with(|ui| job(ui)));
        });
        self.as_mut().rust_mut().ui = Some(crate::open_ui(post));
        self.with(|_| ());
    }

    /// İşi yapar, sonra değişenleri QML'e bildirir.
    fn with<T: Default>(mut self: Pin<&mut Self>, f: impl FnOnce(&Rc<Ui>) -> T) -> T {
        let Some(ui) = self.rust().ui.clone() else { return T::default() };
        let result = f(&ui);
        for (name, json) in ui.window.take_changes() {
            self.as_mut().changed(&QString::from(name), &QString::from(&json));
        }
        if let Some(after) = ui.next_task_in() {
            self.wake(i32::try_from(after.as_millis() + 1).unwrap_or(i32::MAX));
        }
        result
    }

    fn tick(self: Pin<&mut Self>) {
        self.with(|ui| ui.tick());
    }

    fn edit(self: Pin<&mut Self>, name: &QString, text: &QString) {
        self.with(|ui| ui.window.edit(&name.to_string(), &text.to_string()));
    }

    fn act(self: Pin<&mut Self>, name: &QString, arg: i32) {
        self.with(|ui| ui.act(&name.to_string(), arg));
    }

    fn key(self: Pin<&mut Self>, key: i32, modifiers: i32, repeat: bool, pressed: bool) -> bool {
        self.with(|ui| ui.key_event(key, modifiers, repeat, pressed))
    }

    fn mouse(self: Pin<&mut Self>, button: i32, pressed: bool) -> bool {
        self.with(|ui| ui.mouse_event(button, pressed))
    }

    fn closing(&self) {
        if let Some(ui) = &self.rust().ui {
            ui.wait_for_worker();
        }
    }

    fn translate(&self, text: &QString) -> QString {
        QString::from(tr(&text.to_string()))
    }

    fn test_script(&self) -> QString {
        let path = if cfg!(debug_assertions) { std::env::var("MS963WB_TEST_QML").ok() } else { None };
        QString::from(&path.unwrap_or_default())
    }

    fn smoke(&self) -> bool {
        crate::START.get().is_some_and(|s| s.smoke)
    }

    fn smoke_done(&self, width: i32, height: i32) {
        let Some(start) = crate::START.get() else { return };
        let kb = crate::rss_kb();
        let status = self.rust().ui.as_ref().map(|ui| ui.controller.borrow().device_text.clone()).unwrap_or_default();
        println!(
            "SMOKE_OK startup_ms={} rss_kb={kb} rss_mb={:.1} size={width}x{height} status=\"{status}\"",
            Instant::now().duration_since(start.at).as_millis(),
            kb as f64 / 1024.0,
        );
    }
}
