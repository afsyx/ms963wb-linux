// SPDX-License-Identifier: AGPL-3.0-only
//! Arayüzden bağımsız çekirdek: ayar dosyaları, model, HID taşıyıcıları, servisler ve denetleyici.
pub mod cli;
pub mod controller;
pub mod hold_map;
pub mod hold_service;
pub mod i18n;
pub mod ini;
pub mod keymap;
pub mod labels;
pub mod messages;
pub mod model;
pub mod self_install;
pub mod storage;
pub mod transport;
pub mod types;
pub mod ui;
pub mod window;

pub use ms963wb_protocol as protocol;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
