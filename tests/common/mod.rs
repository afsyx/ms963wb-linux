// SPDX-License-Identifier: AGPL-3.0-only
#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ms963wb::controller::Controller;
use ms963wb::protocol::{CONFIG_USAGE, CONFIG_USAGE_PAGE, PRODUCT_ID_WIRELESS, VENDOR_ID};
use ms963wb::transport::{DeviceInfo, MockState, MockTransport};

/// Test bitince silinen geçici dizin.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new(name: &str) -> Self {
        let nanos = std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos();
        let p = std::env::temp_dir().join(format!("ms963wb-{name}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub type State = Arc<Mutex<MockState>>;

pub fn device() -> DeviceInfo {
    DeviceInfo {
        vendor_id: VENDOR_ID,
        product_id: PRODUCT_ID_WIRELESS,
        usage_page: CONFIG_USAGE_PAGE,
        usage: CONFIG_USAGE,
        interface: 1,
        path: "/dev/hidraw_mock".into(),
        product: "Telink MS963WB".into(),
        serial: "TLSR8278".into(),
        accessible: true,
    }
}

pub fn mock_controller(dir: &Path, devices: Vec<DeviceInfo>) -> (Controller, State) {
    let mock = MockTransport::default();
    let state = mock.state.clone();
    state.lock().unwrap().devices = devices;
    let listed = state.clone();
    let enumerate = Box::new(move || listed.lock().unwrap().devices.clone());
    (Controller::new(dir, Box::new(mock), enumerate), state)
}

/// 0x80..0x86 yanıtları; DPI ham kodlarla.
pub fn answer(state: &State, polling: u8, stage: u8, led: u8, dpi: [u8; 6], fire: u8) {
    let mut s = state.lock().unwrap();
    s.respond(&[7, 0x80, 2, 5, 0, 0, 0, 0]); // FW 25
    s.respond(&[7, 0x81, polling, 0, 0, 0, 0, 0]);
    s.respond(&[7, 0x82, stage, 0, 0, 0, 0, 0]);
    s.respond(&[7, 0x83, led, 0, 0, 0, 0, 0]);
    s.respond(&[7, 0x84, dpi[0], dpi[1], dpi[2], dpi[3], dpi[4], dpi[5]]);
    s.respond(&[7, 0x86, fire, 0, 0, 0, 0, 0]);
}

pub const FACTORY_DPI: [u8; 6] = [6, 14, 22, 30, 46, 78];
