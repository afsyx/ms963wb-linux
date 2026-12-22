// SPDX-License-Identifier: AGPL-3.0-only
//! HID tanı ve paket doğrulama aracı. Cihaza ayar yazmaz.
use std::process::ExitCode;

use ms963wb::cli::{self, Parsed};
use ms963wb::messages::{build_error, read_error, step_text};
use ms963wb::model::Model;
use ms963wb::protocol::{self, DPI_STAGE_COUNT, LoopMode, Macro, MacroEvent, Packet};
use ms963wb::transport::{HidTransport, HidrawTransport, enumerate_hidraw};
use ms963wb::types::Binding;

fn polling_text(code: u8) -> &'static str {
    match code {
        1 => "1000 Hz",
        2 => "500 Hz",
        4 => "250 Hz",
        8 => "125 Hz",
        _ => "Bilinmeyen",
    }
}

fn led_text(code: u8) -> &'static str {
    ["Neon", "Breathing", "Flicker", "Flow Water", "Ambilight", "Off"].get(code as usize).copied().unwrap_or("Bilinmeyen")
}

fn main() -> ExitCode {
    let spec = cli::Spec {
        name: "ms963wb-cli",
        version: ms963wb::VERSION,
        description: "Havit MS963WB HID tanı ve paket doğrulama aracı",
        options: &[
            ("list", "Bağlı MS963WB HID arayüzlerini listele"),
            ("info", "Bağlı cihazdan mevcut ayarları oku (salt-okunur)"),
            ("dump-packets", "Örnek profil+makro için Apply paket sekansını yazdır\n(dry-run)"),
        ],
    };
    let set = match cli::parse(&spec, std::env::args()) {
        Parsed::Run(set) => set,
        Parsed::Exit(code) => return ExitCode::from(code),
    };
    if set.is_empty() {
        print!("{}", cli::help(&spec, &std::env::args().next().unwrap_or_default()));
        return ExitCode::SUCCESS;
    }
    let has = |o: &str| set.iter().any(|s| s == o);
    for (name, action) in [("list", list as fn() -> u8), ("info", info), ("dump-packets", dump)] {
        if has(name) {
            let code = action();
            if code != 0 {
                return ExitCode::from(code);
            }
        }
    }
    ExitCode::SUCCESS
}

fn list() -> u8 {
    let devices = enumerate_hidraw();
    if devices.is_empty() {
        println!("Desteklenen Havit MS963WB cihazı bulunamadı (248a:5b49 / 248a:5b4a).");
        return 1;
    }
    for d in &devices {
        println!(
            "{:04x}:{:04x}  iface={}  usage_page=0x{:04x}  path={}  accessible={}  name=\"{}\"  serial=\"{}\"{}",
            d.vendor_id,
            d.product_id,
            d.interface,
            d.usage_page,
            if d.path.is_empty() { "-" } else { &d.path },
            if d.accessible { "yes" } else { "no" },
            d.product,
            d.serial,
            if d.is_config() { "  [CONFIG]" } else { "" }
        );
    }
    let mut config = devices.iter().filter(|d| d.is_config()).peekable();
    if config.peek().is_some() && !config.any(|d| d.accessible) {
        println!(
            "\nNot: Yapılandırma kanalı (UsagePage 0xFF01) tespit edildi ancak /dev/hidraw* erişim izni yok.\n\
             udev kuralını kurmak için:\n  {}",
            ms963wb::transport::UDEV_INSTALL_CMD
        );
    }
    0
}

fn info() -> u8 {
    let mut t = HidrawTransport::default();
    if let Err(e) = t.open_first() {
        eprintln!("Hata: {e}");
        return 2;
    }
    let st = match protocol::read_status(&mut t) {
        Ok(st) => st,
        Err(e) => {
            eprintln!("Okuma hatası: {}", read_error(&e));
            return 3;
        }
    };
    println!("Firmware Version : {}", st.firmware);
    println!("Polling Rate     : {}", polling_text(st.polling));
    println!("LOD              : {}", st.active_stage.min(3));
    println!("LED Mode         : {}", led_text(st.led));
    println!("Fire Speed       : {} ms", st.fire_ms);
    let dpi: Vec<String> = st.dpi[..DPI_STAGE_COUNT].iter().map(u16::to_string).collect();
    println!("DPI Stages       : {}", dpi.join(", "));
    0
}

fn dump() -> u8 {
    let mut model = Model::new();
    let id = model.add_macro(Macro {
        id: 0,
        name: "DemoMacro".into(),
        loop_mode: LoopMode::Times,
        loop_count: 2,
        ignore_delay: false,
        events: vec![MacroEvent::KeyDown(0x04), MacroEvent::Delay(25), MacroEvent::KeyUp(0x04), MacroEvent::Delay(50)],
    });
    let mut profile = model.active().clone();
    profile.buttons[3] = Binding::assigned_macro(id);
    let steps = match protocol::build_sequence(&profile.to_settings(), model.macros(), true) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Paket sekansı oluşturulamadı: {}", build_error(&e));
            return 4;
        }
    };
    println!("Toplam {} HID paketi (dry-run):", steps.len());
    for (i, s) in steps.iter().enumerate() {
        let kind = if matches!(s.packet, Packet::Feature(_)) { "SET_FEATURE" } else { "SET_OUTPUT " };
        let bytes = s.packet.bytes();
        let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
        println!("[{:02}] {kind} ({:2}B) {:<38}  | {}", i + 1, bytes.len(), step_text(s.kind), hex.join(" "));
    }
    0
}
