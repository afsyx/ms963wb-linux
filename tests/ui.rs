// SPDX-License-Identifier: AGPL-3.0-only
mod common;

use std::rc::Rc;
use std::sync::Once;
use std::time::Duration;

use common::{FACTORY_DPI, State, TempDir, answer, device, mock_controller};
use ms963wb::controller::Event;
use ms963wb::keymap::key_code;
use ms963wb::labels;
use ms963wb::model::Model;
use ms963wb::protocol::{ButtonFunction as F, MacroEvent};
use ms963wb::storage;
use ms963wb::transport::Recorded;
use ms963wb::types::{Binding, modifier};
use ms963wb::ui::{DialogKind, Ui, about_text};

/// Servis ve kurulum yolları gerçek ev dizinine dokunmasın.
fn isolate() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let home = std::env::temp_dir().join(format!("ms963wb-uihome-{}", std::process::id()));
        // SAFETY: bütün testler ilk iş olarak burayı bekler; ortam sonra değişmez.
        unsafe {
            std::env::set_var("HOME", home);
            std::env::remove_var("APPIMAGE");
        }
    });
}

fn window(dir: &TempDir) -> (Rc<Ui>, State) {
    isolate();
    let (c, state) = mock_controller(dir.path(), vec![device()]);
    (Ui::new(c, None), state)
}

fn count(ui: &Ui, f: impl Fn(&Event) -> bool) -> usize {
    ui.history.borrow().iter().filter(|e| f(e)).count()
}
fn syncs(ui: &Ui) -> usize {
    count(ui, |e| matches!(e, Event::SyncFinished { ok: true }))
}
fn writes(ui: &Ui) -> usize {
    count(ui, |e| matches!(e, Event::ApplyFinished { written: true }))
}
fn active(ui: &Ui) -> ms963wb::types::Profile {
    ui.controller.borrow().model.active().clone()
}

const CTRL: i32 = 0x0400_0000;
const SHIFT: i32 = 0x0200_0000;
const ALT: i32 = 0x0800_0000;
const META: i32 = 0x1000_0000;
const KEY_ESC: i32 = 0x0100_0000;
const KEY_CTRL: i32 = 0x0100_0021;
const KEY_META: i32 = 0x0100_0022;
const KEY_MENU: i32 = 0x0100_0055;
const KEY_F1: i32 = 0x0100_0030;

#[test]
fn key_mapping() {
    for (key, keypad, code) in [
        ('A' as i32, false, Some(0x04)),
        ('I' as i32, false, Some(0x0C)),
        ('1' as i32, true, Some(0x1E)),
        ('/' as i32, true, Some(0x38)),
        ('-' as i32, false, Some(0x2D)),
        (' ' as i32, false, Some(0x2C)),
        ('*' as i32, true, Some(0x55)),
        ('+' as i32, true, Some(0x57)),
        ('!' as i32, false, None),
        ('Ş' as i32, false, None),
        (0x0100_0004, false, Some(0x28)),
        (0x0100_0005, true, Some(0x58)),
        (0x0100_0001, false, Some(0x2B)),
        (0x0100_0002, false, None),
        (KEY_F1 + 3, false, Some(0x3D)),
        (KEY_F1 + 12, false, Some(0x68)),
        (KEY_F1 + 23, false, Some(0x73)),
        (KEY_F1 + 24, false, None),
        (KEY_MENU, false, Some(0x65)),
        (KEY_CTRL, false, Some(0xE0)),
        (0x0100_1103, false, Some(0xE6)),
    ] {
        assert_eq!(key_code(key, keypad), code, "{key:#x}");
    }
}

#[test]
fn combo_capture() {
    let dir = TempDir::new("combo");
    let (ui, _) = window(&dir);
    ui.act("capture_combo", 0);
    assert_eq!(ui.window.dialog.get().kind, DialogKind::Combo);
    assert!(!ui.window.combo_valid.get());
    assert_eq!(ui.window.combo_preview.get(), "(Atanmamış)");
    let press = |key: i32, modifiers: i32| ui.key_event(key, modifiers, false, true);

    assert!(press('C' as i32, CTRL | SHIFT));
    assert_eq!(ui.combo(), (modifier::CTRL | modifier::SHIFT, 0x06));
    assert_eq!(ui.window.combo_preview.get(), "Ctrl + Shift + C");
    assert!(press(KEY_F1 + 3, ALT));
    assert_eq!(ui.combo(), (modifier::ALT, 0x3D));
    assert!(press(' ' as i32, 0));
    assert_eq!(ui.combo(), (0, 0x2C));
    assert!(press(KEY_MENU, 0));
    assert_eq!(ui.combo(), (0, 0x65));
    // Yalnız değiştirici: önceki tuş temizlenir.
    assert!(press(KEY_META, 0));
    assert_eq!(ui.combo(), (modifier::WIN, 0));
    assert!(press('D' as i32, META));
    assert!(press(KEY_CTRL, CTRL));
    assert_eq!(ui.combo(), (modifier::CTRL, 0));
    assert!(!press(KEY_ESC, 0), "Esc kutuyu kapatmaya kalır");
    assert!(press(KEY_ESC, CTRL));
    assert_eq!(ui.combo(), (modifier::CTRL, 0x29));

    ui.act("dialog_rejected", 0);
    assert!(active(&ui).buttons[0].is(F::LeftClick), "iptal atamayı değiştirmez");

    ui.window.button_index.set(3);
    ui.act("button_selected", 3);
    ui.act("capture_combo", 0);
    press('C' as i32, CTRL);
    ui.act("dialog_accepted", 0);
    assert_eq!(active(&ui).buttons[3], Binding::combo(modifier::CTRL, 0x06));
    assert_eq!(ui.window.dialog.get().kind, DialogKind::None);
}

#[test]
fn buttons_and_left_click_rule() {
    let dir = TempDir::new("buttons");
    let (ui, _) = window(&dir);
    let w = &ui.window;
    let row = |i: usize| w.button_rows.get()[i].join("  -  ");
    assert_eq!(row(0), "1. Sol Tık  -  Sol Tık");
    assert!(w.valid.get());

    w.basic.set(1); // Sağ Tık
    ui.act("binding_edited", 0);
    assert!(!w.valid.get());
    assert!(w.validation.get().contains("Sol Tık"));
    assert_eq!(row(0), "1. Sol Tık  -  Sağ Tık");

    w.button_index.set(3);
    ui.act("button_selected", 3);
    assert_eq!((w.category.get(), w.basic.get()), (0, 3));
    w.basic.set(0);
    ui.act("binding_edited", 0);
    assert!(w.valid.get());

    // Her kategori doğru atamayı üretir ve yeniden açılınca aynı yerde görünür.
    for (category, set, expected) in [
        (2, 4, Binding::new(F::VolumeUp)),
        (3, 1, Binding::new(F::Copy)),
        (5, 0, Binding::combo(0, 0x73)),
        (5, 12, Binding::combo(7, 0x45)),
        (4, 0, Binding::assigned_macro(0)),
    ] {
        w.button_index.set(4);
        w.category.set(category);
        match category {
            2 => w.media.set(set),
            3 => w.advanced.set(set),
            _ => w.preset.set(set),
        }
        ui.act("binding_edited", 0);
        assert_eq!(active(&ui).buttons[4], expected);
        w.category.set(0);
        ui.reload_buttons();
        assert_eq!(w.category.get(), category);
    }
    assert_eq!(row(4), "5. Geri (Yan Arka)  -  Makro: (Seçilmedi)");
    w.category.set(1);
    ui.act("binding_edited", 0);
    assert_eq!(w.combo_text.get(), "(Atanmamış - Yakala düğmesine basın)");

    let unknown = Binding::raw(0xEE);
    assert_eq!(labels::describe(&unknown, &Model::new()), "Özel (0xee)");
    assert_eq!(labels::describe(&Binding::combo(0, 0x73), &Model::new()), "KDE Tuşu: F24");
}

#[test]
fn macro_editor() {
    let dir = TempDir::new("macro");
    let (ui, _) = window(&dir);
    let w = &ui.window;
    ui.act("macro_new", 0);
    assert_eq!(w.dialog_text.get(), "Makro 1");
    w.dialog_text.set("ComboA".into());
    ui.act("dialog_accepted", 0);
    let id = ui.current_macro().unwrap().id;
    assert_eq!(w.records.get(), 0);

    for e in [MacroEvent::KeyDown(4), MacroEvent::Delay(25), MacroEvent::KeyUp(4), MacroEvent::Delay(30)] {
        ui.append_event(e);
    }
    assert_eq!(w.records.get(), 2);
    let cell = |r: usize, c: usize| w.event_rows.get()[r][c].clone();
    assert_eq!((cell(0, 0), cell(0, 1), cell(0, 2)), ("1".into(), "Bas".into(), "A".into()));
    assert_eq!((cell(1, 1), cell(1, 2)), ("Gecikme".into(), "25 ms".into()));

    // Taşı, düzenle, sil, ekle
    w.event_index.set(0);
    ui.act("event_move", 1);
    assert_eq!((w.event_index.get(), cell(0, 2)), (1, "25 ms".into()));
    ui.act("event_move", -1);
    w.event_index.set(1);
    ui.act("event_edit", 0);
    assert_eq!((w.dialog.get().kind, w.dialog_number.get()), (DialogKind::Number, 25));
    w.dialog_number.set(40);
    ui.act("dialog_accepted", 0);
    assert_eq!((cell(1, 2), w.event_index.get()), ("40 ms".into(), 1));
    w.event_index.set(3);
    ui.act("event_remove", 0);
    assert_eq!((w.event_rows.get().len(), w.event_index.get()), (3, 2));
    ui.act("event_add_key", 0);
    w.event_kind.set(1);
    w.event_key.set(1);
    ui.act("dialog_accepted", 0);
    assert_eq!(ui.current_macro().unwrap().events[3], MacroEvent::KeyUp(5));

    assert_eq!(w.event_index.get(), 3, "yeni satır seçilir");

    // Uzağa taşıma aradaki sırayı bozmaz; bas/bırak satırları birbirine bağlı değildir.
    let events = || ui.current_macro().unwrap().events;
    let (a, b, c, d) = (events()[0], events()[1], events()[2], events()[3]);
    ui.act("event_move", -3);
    assert_eq!((events(), w.event_index.get()), (vec![d, a, b, c], 0));
    ui.act("event_move", -1);
    ui.act("event_move", 4);
    assert_eq!(events(), [d, a, b, c], "liste dışına taşınmaz");
    ui.act("event_move", 3);
    assert_eq!((events(), w.event_index.get()), (vec![a, b, c, d], 3));
    // Satırın altına ekle
    ui.act("event_add_delay", 1);
    w.dialog_number.set(7);
    ui.act("dialog_accepted", 0);
    assert_eq!((events(), w.event_index.get()), (vec![a, MacroEvent::Delay(7), b, c, d], 1));
    ui.act("event_remove", 0);
    assert_eq!((events(), w.event_index.get()), (vec![a, b, c, d], 1));
    ui.act("event_add_key", 99);
    ui.act("dialog_accepted", 0);
    assert_eq!((events().len(), w.event_index.get()), (5, 4));
    ui.act("event_remove", 0);
    assert_eq!((events(), w.event_index.get()), (vec![a, b, c, d], 3));
    w.event_index.set(-1);
    ui.act("event_remove", 0);
    ui.act("event_move", 1);
    assert_eq!(events(), [a, b, c, d], "seçim yokken bir şey olmaz");

    w.loop_mode.set(1);
    w.loop_count.set(9);
    w.ignore_delay.set(true);
    ui.act("macro_options_edited", 0);
    let m = ui.current_macro().unwrap();
    assert_eq!((m.loop_mode.code(), m.loop_count, m.ignore_delay), (1, 9, true));
    w.ignore_delay.set(false);
    ui.act("macro_options_edited", 0);

    // Kayıt
    let before = ui.current_macro().unwrap().events.len();
    ui.act("record_toggled", 0);
    assert!(w.recording.get() && w.notice.get().contains("Kayıt aktif"));
    ui.record(5, true);
    std::thread::sleep(Duration::from_millis(15));
    ui.record(5, false);
    ui.act("record_toggled", 0);
    assert!(!w.recording.get() && w.notice.get().is_empty());
    let events = ui.current_macro().unwrap().events;
    assert_eq!(events.len(), before + 3, "ilk olaydan önce gecikme yok");
    assert_eq!(events[before], MacroEvent::KeyDown(5));
    assert!(matches!(events[before + 1], MacroEvent::Delay(15..=200)));

    let before = events.len();
    assert!(!ui.key_event('A' as i32, 0, false, true) && !ui.mouse_event(1, true), "kayıt dışında olay alınmaz");
    ui.act("record_toggled", 0);
    assert!(ui.key_event('A' as i32, 0, false, true));
    assert!(ui.key_event('A' as i32, 0, true, true), "tekrar yutulur, kaydedilmez");
    assert!(!ui.key_event('Ş' as i32, 0, false, true));
    assert!(ui.mouse_event(4, true) && !ui.mouse_event(8, true));
    ui.act("record_toggled", 0);
    let keys: Vec<_> = ui.current_macro().unwrap().events[before..].to_vec();
    let keys: Vec<_> = keys.into_iter().filter(|e| !matches!(e, MacroEvent::Delay(_))).collect();
    assert_eq!(keys, [MacroEvent::KeyDown(4), MacroEvent::KeyDown(0xF2)]);

    // Kullanımdaki makro silinemez
    ui.controller.borrow_mut().model.active_mut().buttons[3] = Binding::assigned_macro(id);
    ui.act("macro_delete", 0);
    assert!(w.notice.get().contains("silinemez") && w.notice_warning.get());
    assert_eq!(w.dialog.get().title, "Makro Silinemedi");
    ui.act("dialog_accepted", 0);
    ui.controller.borrow_mut().model.active_mut().buttons[3] = Binding::new(F::Forward);
    ui.act("macro_delete", 0);
    assert!(ui.current_macro().is_none() && !w.has_macro.get());

    ui.create_macro("Tek");
    ui.append_event(MacroEvent::KeyDown(4));
    w.event_index.set(0);
    ui.act("event_remove", 0);
    assert_eq!((w.event_rows.get().len(), w.event_index.get()), (0, -1));

    ui.create_macro("Big");
    for _ in 0..80 {
        ui.append_event(MacroEvent::KeyDown(4));
        ui.append_event(MacroEvent::Delay(10));
    }
    assert_eq!(w.records.get(), 71);
    assert_eq!(w.records_text.get(), "Donanım belleği: 71 / 71 kayıt (Uyarı: 80 tuş olayı, fazlası kırpılır!)");
}

#[test]
fn stage_click_then_full_apply() {
    let dir = TempDir::new("apply");
    let (ui, state) = window(&dir);
    assert!(ui.window.device_text.get().contains("Erişilebilir"));
    let id = ui.create_macro("TestMacro");
    for e in [MacroEvent::KeyDown(4), MacroEvent::Delay(20), MacroEvent::KeyUp(4), MacroEvent::Delay(20)] {
        ui.append_event(e);
    }
    ui.controller.borrow_mut().model.active_mut().buttons[3] = Binding::assigned_macro(id);
    ui.reload_buttons();

    // Kademe tıklaması anında yazar ama tuş haritasını göndermez (7 paket) ve onu yazılmış saymaz.
    ui.act("stage_chosen", 4);
    assert_eq!(writes(&ui), 1);
    {
        let s = state.lock().unwrap();
        assert_eq!(s.packets.len(), 7);
        assert_eq!(s.packets[5], Recorded::SetFeature(vec![7, 2, 4, 4, 0, 0, 0, 0]));
        assert!(matches!(&s.packets[6], Recorded::SetFeature(d) if d[1] == 0xFA));
    }
    state.lock().unwrap().packets.clear();
    ui.act("apply", 0);
    assert_eq!(state.lock().unwrap().packets.len(), 29);
    // Değişiklik yoksa tuş haritası yeniden gönderilmez.
    state.lock().unwrap().packets.clear();
    ui.act("apply", 0);
    assert_eq!(state.lock().unwrap().packets.len(), 7);

    let mut m = Model::new();
    storage::load_workspace(dir.path(), &mut m).unwrap();
    assert_eq!((m.macros().len(), m.macros()[0].name.as_str()), (1, "TestMacro"));
    assert_eq!(m.active().buttons[3], Binding::assigned_macro(id));
    assert_eq!(m.active().active_stage, 4);
}

#[test]
fn performance_and_led() {
    let dir = TempDir::new("perf");
    let (ui, _) = window(&dir);
    let w = &ui.window;
    w.dpi1.set(600);
    w.dpi6.set(8000);
    w.polling.set(3);
    w.fire.set(120);
    ui.act("performance_edited", 0);
    let p = active(&ui);
    assert_eq!((p.dpi[0], p.dpi[5], p.polling, p.lod, p.fire_ms), (600, 8000, 1, 2, 120));
    ui.act("led_chosen", 5);
    assert_eq!((active(&ui).led, w.led.get()), (5, 5));
    ui.act("reset_profile", 0);
    assert_eq!((w.dpi1.get(), w.led.get(), w.fire.get()), (800, 0, 40));
    w.profile.set(2);
    ui.act("profile_changed", 0);
    ui.act("led_chosen", 1);
    w.profile.set(0);
    ui.act("profile_changed", 0);
    assert_eq!(w.led.get(), 0);
}

#[test]
fn sync_import_export() {
    let dir = TempDir::new("sync");
    let (ui, state) = window(&dir);
    let w = &ui.window;
    answer(&state, 1, 1, 3, [4, 10, 18, 30, 46, 78], 8);
    ui.act("read_device", 0);
    assert_eq!(syncs(&ui), 1);
    assert_eq!((w.dpi1.get(), w.dpi6.get(), w.stage.get()), (600, 8000, 1));
    assert_eq!((w.polling.get(), w.lod.get(), w.fire.get(), w.led.get()), (3, 2, 80, 3), "1 kodu 1000 Hz satırıdır");
    assert_eq!(w.message.get(), "Cihazdan okundu (FW v25).");
    ui.advance(Duration::from_millis(5100));
    assert_eq!(w.message.get(), "");

    ui.controller.borrow_mut().model.active_mut().buttons[3] = Binding::combo(0, 0x73);
    ui.export_file(&dir.file("out.ini"));
    ui.act("reset_profile", 0);
    ui.import_file(&dir.file("out.ini"));
    assert_eq!(active(&ui).buttons[3].key, 0x73);
    assert_eq!(w.led.get(), 3);
    std::fs::write(dir.file("bad.ini"), "not a valid profile").unwrap();
    ui.import_file(&dir.file("bad.ini"));
    assert_eq!(w.dialog.get().title, "İçe Aktarma Hatası");
    assert_eq!(active(&ui).buttons[3].key, 0x73);
}

#[test]
fn direct_key_map_without_hold_service() {
    let dir = TempDir::new("hold");
    let (ui, state) = window(&dir);
    assert!(ui.window.hold_service.get());
    ui.controller.borrow_mut().model.active_mut().buttons[3] = Binding::combo(modifier::CTRL, 0x06);
    ui.window.hold_service.set(false);
    ui.act("hold_toggled", 0);
    ui.act("apply", 0);
    assert_eq!(writes(&ui), 1);
    let first = state.lock().unwrap().packets.iter().find_map(|p| match p {
        Recorded::SetOutput(d) => Some(d.clone()),
        _ => None,
    });
    // İleri düğmesi donanımda 4. sırada: Ctrl+C doğrudan yazılır.
    assert_eq!(first.unwrap()[17..21], 0x0006_0100u32.to_le_bytes());
    assert_eq!(std::fs::read_to_string(dir.file("hold.ini")).unwrap().trim(), "[Hold]");
    let mut m = Model::new();
    storage::load_workspace(dir.path(), &mut m).unwrap();
    assert!(!m.use_hold_service);
}

#[test]
fn silent_poll_keeps_unapplied_edits() {
    let dir = TempDir::new("poll");
    let (ui, state) = window(&dir);
    let w = &ui.window;
    answer(&state, 1, 2, 1, FACTORY_DPI, 4);
    ui.create_macro("m");
    ui.start_recording();
    ui.poll();
    assert_eq!(syncs(&ui), 0, "kayıt sürerken yoklama yok");
    ui.stop_recording();
    ui.poll();
    assert_eq!((syncs(&ui), w.led.get()), (1, 1));

    w.dpi1.set(1200);
    ui.act("performance_edited", 0);
    ui.poll();
    assert_eq!((syncs(&ui), w.dpi1.get()), (1, 1200));

    answer(&state, 1, 4, 5, FACTORY_DPI, 4);
    ui.poll();
    assert_eq!((syncs(&ui), w.led.get(), w.stage.get(), active(&ui).active_stage), (2, 5, 4, 4));
}

#[test]
fn reset_dpi_table_is_repaired_once() {
    let dir = TempDir::new("repair");
    let (ui, state) = window(&dir);
    answer(&state, 2, 2, 0, [0, 1, 2, 3, 4, 5], 4);
    let expected = [800, 1600, 2400, 3200, 4800, 8000];
    ui.sync();
    ui.advance(Duration::from_millis(5));
    assert_eq!(syncs(&ui), 1);
    assert_eq!((active(&ui).dpi, ui.window.dpi1.get(), active(&ui).active_stage), (expected, 800, 2));
    let dpi_writes = || {
        let s = state.lock().unwrap();
        s.packets.iter().filter(|p| **p == Recorded::SetFeature(vec![7, 4, 6, 14, 22, 30, 46, 78])).count()
    };
    assert_eq!(dpi_writes(), 1);
    ui.poll();
    ui.advance(Duration::from_millis(5));
    assert_eq!((dpi_writes(), active(&ui).dpi), (1, expected));
}

#[test]
fn own_apply_is_not_external_change() {
    let dir = TempDir::new("own");
    let (ui, state) = window(&dir);
    answer(&state, 2, 0, 0, FACTORY_DPI, 4);
    ui.poll();
    assert_eq!(syncs(&ui), 1);
    ui.act("stage_chosen", 3);
    answer(&state, 2, 3, 0, FACTORY_DPI, 4);
    ui.poll();
    assert_eq!((syncs(&ui), ui.window.stage.get()), (1, 3));
}

#[test]
fn about_language_and_controls() {
    let dir = TempDir::new("about");
    let (ui, _) = window(&dir);
    let w = &ui.window;
    let text = about_text();
    for t in ["Resmi olmayan topluluk yazılımıdır", "AGPL-3.0-only", "Firmware yazmaz veya güncellemez"] {
        assert!(text.contains(t));
    }
    ui.act("about", 0);
    assert!(w.dialog.get().title.contains(ms963wb::VERSION));
    ui.act("dialog_accepted", 0);

    ui.act("choose_language", 1);
    assert!(w.language_en.get() && !w.language_tr.get());
    assert!(w.dialog.get().text.contains("Restart the app"));
    ui.act("dialog_accepted", 0);
    let state = std::fs::read_to_string(dir.file("state.ini")).unwrap();
    assert!(state.contains("Language=en"), "{state}");
    ui.act("choose_language", 0);
    assert_eq!(w.dialog.get().kind, DialogKind::None, "geçerli dil seçilince ileti yok");

    ui.act("quit", 0);
    assert!(w.closed.get());
    assert!(ui.next_task_in().is_some_and(|d| d <= Duration::from_millis(600)));
}
