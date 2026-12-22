// SPDX-License-Identifier: AGPL-3.0-only
mod common;

use std::path::Path;

use common::{FACTORY_DPI, TempDir, answer, device, mock_controller};
use ms963wb::controller::{Controller, Event, Job};
use ms963wb::hold_map::{self, HoldEntry};
use ms963wb::model::{Model, validate_macro, validate_profile};
use ms963wb::protocol::{self, ButtonFunction as F, ReadError, Transport};
use ms963wb::transport::{HidTransport, MockTransport, Recorded, ReportType, get_report, set_report};
use ms963wb::types::{Binding, LoopMode, Macro, Profile, modifier};
use ms963wb::{messages, storage};
use protocol::MacroEvent::{Delay, KeyDown, KeyUp};

fn mac(name: &str, events: Vec<protocol::MacroEvent>) -> Macro {
    Macro { id: 0, name: name.into(), loop_mode: LoopMode::Times, loop_count: 1, ignore_delay: false, events }
}

fn run(c: &mut Controller, job: Option<Job>) -> Vec<Event> {
    if let Some(j) = job {
        let r = j.run();
        c.finish(r);
    }
    c.take_events()
}

#[test]
fn hold_map_entries() {
    let mut p = Profile::factory("");
    p.buttons[3] = Binding::combo(modifier::WIN, 0);
    p.buttons[4] = Binding::combo(0, 0x65);
    p.buttons[2] = Binding::new(F::Copy);
    let e = |button, keys: &[u16]| HoldEntry { button, keys: keys.to_vec() };
    assert_eq!(hold_map::from_profile(&p), [e(0x112, &[29, 46]), e(0x114, &[125]), e(0x113, &[127])]);

    let fw = hold_map::firmware_profile(&p);
    assert!(fw.buttons[0].is(F::LeftClick));
    assert!(fw.buttons[2].is(F::MiddleClick));
    assert!(fw.buttons[3].is(F::Forward));
    assert!(fw.buttons[4].is(F::Backward));

    let mut q = Profile::factory("");
    q.buttons[2] = Binding::assigned_macro(1);
    q.buttons[3] = Binding::new(F::VolumeUp);
    q.buttons[4] = Binding::combo(0, 0x7F); // eşlenemeyen tuş
    q.buttons[5] = Binding::combo(0, 0x04); // DPI düğmesi evdev düğmesi üretmez
    assert!(hold_map::from_profile(&q).is_empty());
    assert_eq!(hold_map::linux_key(0x7F), None);
    assert_eq!(hold_map::evdev_button(0), None);
}

#[test]
fn usb_control_requests() {
    let f5 = [7, 0xF5, 0, 0, 0, 0, 0, 0];
    let r = set_report(ReportType::Feature, &f5, 1).unwrap();
    assert_eq!((r.request_type, r.request, r.value, r.index, r.data.len()), (0x21, 0x09, 0x0307, 1, 8));
    let mut out = [0xAB; 33];
    out[0] = 7;
    let r = set_report(ReportType::Output, &out, 1).unwrap();
    assert_eq!((r.value, r.data.len(), r.data[1]), (0x0207, 33, 0xAB));
    let r = get_report(ReportType::Feature, 7, 8, 1).unwrap();
    assert_eq!((r.request_type, r.request, r.value, r.data.len()), (0xA1, 0x01, 0x0307, 8));
    assert!(set_report(ReportType::Output, &[], 1).is_none());
    assert!(get_report(ReportType::Feature, 7, 0, 1).is_none());
    assert!(MockTransport::default().write_session().is_none());
}

#[test]
fn model_rules() {
    let mut m = Model::new();
    assert!(validate_profile(m.active()).is_ok());
    let mut no_left = m.active().clone();
    no_left.buttons[0] = Binding::new(F::RightClick);
    assert!(validate_profile(&no_left).unwrap_err().contains("Sol Tık"));

    let id = m.add_macro(mac("Burst", vec![KeyDown(4), KeyUp(4)]));
    m.active_mut().buttons[3] = Binding::assigned_macro(id);
    assert!(m.is_macro_in_use(id));
    assert!(m.remove_macro(id).unwrap_err().contains("silinemez"));
    m.active_mut().buttons[3] = Binding::new(F::Forward);
    assert!(m.remove_macro(id).is_ok());
    assert!(m.remove_macro(id).is_err());

    assert!(validate_macro(&mac("a", vec![KeyDown(4)])).is_ok());
    assert!(validate_macro(&mac(" ", vec![KeyDown(4)])).is_err());
    assert!(validate_macro(&mac("a", vec![])).is_err());
}

#[test]
fn files_round_trip() {
    let dir = TempDir::new("files");
    let mut p = Profile::factory("FPS");
    p.polling = 1;
    p.lod = 1;
    p.led = 3;
    p.fire_ms = 80;
    p.dpi = [400, 800, 1600, 3200, 6400, 0];
    p.active_stage = 4;
    p.buttons[3] = Binding::assigned_macro(7);
    p.buttons[4] = Binding::combo(modifier::CTRL | modifier::ALT, 0x07);
    storage::save_profile(&dir.file("p.ini"), &p).unwrap();
    assert_eq!(storage::load_profile(&dir.file("p.ini")).unwrap(), p);

    let m = Macro {
        id: 7,
        loop_mode: LoopMode::UntilPressedAgain,
        loop_count: 3,
        ..mac("Şarjör; \"çğıİöşü\" = %1, 日本", vec![KeyDown(0x15), Delay(30), KeyUp(0x15), Delay(6_553_500)])
    };
    storage::save_macros(&dir.file("macros.ini"), std::slice::from_ref(&m)).unwrap();
    assert_eq!(storage::load_macros(&dir.file("macros.ini")).unwrap(), [m]);

    std::fs::write(dir.file("bad.ini"), "not a valid profile").unwrap();
    assert!(storage::load_profile(&dir.file("bad.ini")).is_err());
    assert!(storage::load_profile(&dir.file("missing.ini")).is_err());
    assert!(storage::load_macros(&dir.file("missing.ini")).unwrap().is_empty());
}

#[test]
fn old_macro_files_open() {
    let dir = TempDir::new("oldmacros");
    // C++ sürümünün yazdığı biçim; bilinmeyen olay türü atlanır.
    std::fs::write(
        dir.file("macros.ini"),
        "[Macros]\n1\\Id=2\n1\\Name=Eski\n1\\LoopMode=0\n1\\LoopCount=4\n1\\IgnoreDelay=true\n\
         1\\Events\\1\\Kind=192\n1\\Events\\1\\Value=4\n1\\Events\\2\\Kind=160\n1\\Events\\2\\Value=25\n\
         1\\Events\\3\\Kind=7\n1\\Events\\3\\Value=1\n1\\Events\\4\\Kind=224\n1\\Events\\4\\Value=4\n\
         1\\Events\\size=4\nsize=1\n",
    )
    .unwrap();
    let m = &storage::load_macros(&dir.file("macros.ini")).unwrap()[0];
    assert_eq!((m.id, m.name.as_str(), m.loop_mode, m.loop_count, m.ignore_delay), (2, "Eski", LoopMode::UntilReleased, 4, true));
    assert_eq!(m.events, [KeyDown(4), Delay(25), KeyUp(4)]);
}

#[test]
fn full_apply_and_read() {
    let mut mock = MockTransport::default();
    let state = mock.state.clone();
    state.lock().unwrap().devices = vec![device()];
    mock.open_first().unwrap();
    let mut m = Model::new();
    let id = m.add_macro(mac("QuickBuy", vec![KeyDown(5), Delay(20), KeyUp(5), Delay(20)]));
    m.active_mut().buttons[3] = Binding::assigned_macro(id);
    protocol::apply(&mut mock, &m.active().to_settings(), m.macros(), true).unwrap();
    {
        let s = state.lock().unwrap();
        assert_eq!(s.packets.len(), 29);
        assert!(matches!(&s.packets[0], Recorded::SetFeature(d) if d[1] == 0xF5));
        assert!(matches!(&s.packets[28], Recorded::SetFeature(d) if d[1] == 0xFA));
    }
    answer(&state, 1, 5, 1, FACTORY_DPI, 4);
    let st = protocol::read_status(&mut mock).unwrap();
    assert_eq!((st.firmware, st.polling, st.active_stage, st.led, st.fire_ms), (25, 1, 5, 1, 40));
    assert_eq!(st.dpi, [800, 1600, 2400, 3200, 4800, 8000]);

    // 0x84 yerine kalıcı olarak 0x83 yanıtı gelirse reddedilir; bir kez gelirse yeniden okunur.
    for _ in 0..4 {
        state.lock().unwrap().enqueue(0x84, &[7, 0x83, 1, 0, 0, 0, 0, 0]);
    }
    let e = protocol::read_status(&mut mock).unwrap_err();
    assert_eq!(e, ReadError::UnexpectedReply { command: 0x84 });
    assert!(messages::read_error(&e).contains("beklenmeyen komut yanıtı"));
    state.lock().unwrap().enqueue(0x84, &[7, 0x83, 1, 0, 0, 0, 0, 0]);
    assert!(protocol::read_status(&mut mock).is_ok());

    // Yazma hatası yarıda keser ve adımı bildirir.
    state.lock().unwrap().packets.clear();
    state.lock().unwrap().fail_next_write = true;
    let e = protocol::apply(&mut mock, &m.active().to_settings(), m.macros(), true).unwrap_err();
    assert!(messages::apply_error(&e).contains("Adım 1/29"));
    mock.send_feature(&[7, 0xFA, 0, 0, 0, 0, 0, 0]).unwrap();
}

/// Yazma yarıda kesilince başka paket gönderilmez.
struct FailAt {
    left: usize,
    sent: Vec<u8>,
}
impl Transport for FailAt {
    fn send_feature(&mut self, r: &[u8]) -> Result<(), String> {
        self.sent.push(r[1]);
        self.left = self.left.wrapping_sub(1);
        if self.left == 0 { Err("koptu".into()) } else { Ok(()) }
    }
    fn send_output(&mut self, _: &[u8]) -> Result<(), String> {
        Ok(())
    }
    fn get_feature(&mut self, _: u8, _: usize) -> Result<Vec<u8>, String> {
        Err("yok".into())
    }
    fn sleep_ms(&mut self, _: u32) {}
}

#[test]
fn failed_apply_stops() {
    let mut t = FailAt { left: 3, sent: Vec::new() };
    assert!(protocol::apply(&mut t, &Profile::factory("").to_settings(), &[], true).is_err());
    assert_eq!(t.sent.len(), 3);
}

#[test]
fn controller_without_device_saves_locally() {
    let dir = TempDir::new("nodev");
    let (mut c, _) = mock_controller(dir.path(), vec![]);
    c.model.active_mut().led = 5;
    let job = c.apply(false);
    assert!(job.is_none());
    let ev = c.take_events();
    assert!(ev.contains(&Event::ApplyFinished { written: false }));
    assert!(ev.iter().any(|e| matches!(e, Event::Message(t, _) if t.contains("cihaz bağlı değil"))));
    let mut m = Model::new();
    storage::load_workspace(dir.path(), &mut m).unwrap();
    assert_eq!(m.active().led, 5);
}

#[test]
fn controller_queues_quick_apply() {
    let dir = TempDir::new("queue");
    let (mut c, state) = mock_controller(dir.path(), vec![device()]);
    answer(&state, 2, 0, 0, FACTORY_DPI, 4);
    let job = c.poll().unwrap();
    c.model.active_mut().active_stage = 3;
    assert!(c.apply(false).is_none(), "okuma sürerken tıklama kuyruğa girer");
    c.finish(job.run());
    assert_eq!(c.model.active().active_stage, 3, "bekleyen tıklama eski değerle ezilmez");
    assert!(c.take_events().contains(&Event::RunPendingApply));
    let job = c.apply(false);
    let ev = run(&mut c, job);
    assert!(ev.contains(&Event::ApplyFinished { written: true }));
}

#[test]
fn unreadable_folder_is_reported() {
    let (mut c, _) = mock_controller(Path::new("/proc/yok/olamaz"), vec![]);
    c.take_events();
    assert!(c.apply(false).is_none());
    assert!(c.take_events().contains(&Event::ApplyFinished { written: false }));
}
