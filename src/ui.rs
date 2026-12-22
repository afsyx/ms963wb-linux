// SPDX-License-Identifier: AGPL-3.0-only
//! Pencerenin mantığı: `Window` durumu ile `Controller` arasındaki bağ. Arayüz kütüphanesi kullanmaz;
//! QML tarafı `edit`, `act`, `key_event`, `mouse_event` ve `tick` ile sürer.
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::controller::{Controller, Event, Job, JobResult};
use crate::i18n::{self, Language, tr, trf};
use crate::ini::Ini;
use crate::keymap;
use crate::labels::{self, ADVANCED, BASIC, Category, LED, MEDIA, PRESETS};
use crate::protocol::{ButtonFunction, LoopMode, MAX_MACRO_RECORDS, Macro, MacroEvent, encode_macro, key_name, key_table};
use crate::types::{BUTTON_COUNT, Binding, DPI_STAGE_COUNT, PROFILE_COUNT, modifier};
pub use crate::window::{DialogKind, DialogSpec, Window};
use crate::{VERSION, hold_service, model, self_install, storage, transport};

const POLL_INTERVAL: Duration = Duration::from_secs(3);
const CLOSE_WAIT: Duration = Duration::from_secs(5);
const MAX_DELAY_MS: u32 = 6_553_500;
/// Listedeki sırayla (125, 250, 500, 1000 Hz) farenin raporlama hızı kodları.
const POLLING_CODES: [u8; 4] = [8, 4, 2, 1];
const MOUSE_LEFT: u8 = 0xF0;
const MOUSE_RIGHT: u8 = 0xF1;
const MOUSE_MIDDLE: u8 = 0xF2;

/// Açık iletişim kutusu kapanınca yapılacak iş.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Pending {
    #[default]
    None,
    Info,
    NewMacro,
    RenameMacro,
    /// Yeni satırın yeri; `None` sona ekler.
    AddKey(Option<usize>),
    AddDelay(Option<usize>),
    EditKey(usize),
    EditDelay(usize),
    Combo(usize),
    InstallPrompt {
        update: bool,
    },
    Uninstall,
    UninstallSettings,
}

/// QML'den gelen ekleme yeri: 0 sona, `n` ise `n` numaralı satırın altına.
fn insert_at(arg: i32) -> Option<usize> {
    usize::try_from(arg).ok().filter(|n| *n > 0)
}

#[derive(Default)]
struct Recording {
    active: bool,
    last: Option<Instant>,
}

/// Zamanı gelince yapılacak iş. Aynı iş yeniden planlanınca eskisi düşer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    Poll,
    ClearMessage,
    PromptInstall,
    PendingApply,
}

pub type UiJob = Box<dyn FnOnce(&Rc<Ui>) + Send>;
/// Başka iş parçacığından gelen işi arayüzün iş parçacığında çalıştırır.
pub type Poster = Arc<dyn Fn(UiJob) + Send + Sync>;

pub struct Ui {
    pub window: Window,
    pub controller: RefCell<Controller>,
    /// Yalnız gerçek pencerede vardır; yoklama ve iş parçacıkları da yalnız o zaman çalışır.
    poster: Option<Poster>,
    selected_macro: Cell<u32>,
    macro_choices: RefCell<Vec<u32>>,
    recording: RefCell<Recording>,
    pending: Cell<Pending>,
    worker: RefCell<Option<JoinHandle<()>>>,
    file_dialog: Cell<bool>,
    tasks: RefCell<Vec<(Instant, Task)>>,
    /// Testlerin ileri aldığı süre.
    skipped: Cell<Duration>,
    /// Olay geçmişi (testler için).
    pub history: RefCell<Vec<Event>>,
}

fn strings<'a>(items: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    items.into_iter().map(|t| tr(t).to_owned()).collect()
}

/// Kombinasyon listesindeki klavye tuşları; 0. satır "(Tuş Yok)".
fn combo_keys() -> impl Iterator<Item = u8> {
    key_table().iter().map(|k| k.code).filter(|c| (0x04..=0x73).contains(c))
}

pub fn about_text() -> String {
    [
        "Resmi olmayan topluluk yazılımıdır; Havit veya Telink ile bağlantısı, onayı ya da sponsorluğu yoktur. Marka adları yalnızca uyumlu donanımı belirtmek için kullanılır.",
        "Yazılım AGPL-3.0-only lisansı altında \"olduğu gibi\" (AS-IS), hiçbir açık veya zımni garanti verilmeksizin sunulur; kullanımdan doğabilecek sorumluluk kullanıcıya aittir.",
        "Firmware yazmaz veya güncellemez; yalnızca standart USB HID yapılandırma komutlarını kullanır.",
    ]
    .iter()
    .enumerate()
    .map(|(i, t)| format!("{}. {}", i + 1, tr(t)))
    .collect::<Vec<_>>()
    .join("\n\n")
}

impl Ui {
    pub fn new(controller: Controller, poster: Option<Poster>) -> Rc<Self> {
        let ui = Rc::new(Self {
            window: Window::default(),
            controller: RefCell::new(controller),
            poster,
            selected_macro: Cell::new(0),
            macro_choices: RefCell::default(),
            recording: RefCell::default(),
            pending: Cell::default(),
            worker: RefCell::default(),
            file_dialog: Cell::new(false),
            tasks: RefCell::default(),
            skipped: Cell::default(),
            history: RefCell::default(),
        });
        ui.fill_static();
        ui.window.profile.set(ui.controller.borrow().model.active_index() as i32);
        ui.reload_macros();
        ui.reload_buttons();
        ui.reload_settings();
        ui.drain();
        if ui.live() {
            ui.schedule(Task::Poll, Duration::ZERO);
        }
        ui.schedule(Task::PromptInstall, Duration::from_millis(600));
        ui
    }

    fn live(&self) -> bool {
        self.poster.is_some()
    }

    // --- zamanlama ---

    fn now(&self) -> Instant {
        Instant::now() + self.skipped.get()
    }

    fn schedule(&self, task: Task, after: Duration) {
        let mut tasks = self.tasks.borrow_mut();
        tasks.retain(|t| t.1 != task);
        tasks.push((self.now() + after, task));
    }

    /// Sıradaki işe kalan süre.
    pub fn next_task_in(&self) -> Option<Duration> {
        let now = self.now();
        self.tasks.borrow().iter().map(|t| t.0.saturating_duration_since(now)).min()
    }

    /// Zamanı gelen işleri yapar.
    pub fn tick(self: &Rc<Self>) {
        let now = self.now();
        let mut due = Vec::new();
        self.tasks.borrow_mut().retain(|t| {
            if t.0 <= now {
                due.push(*t);
            }
            t.0 > now
        });
        due.sort_by_key(|t| t.0);
        for (_, task) in due {
            match task {
                Task::Poll => {
                    self.schedule(Task::Poll, POLL_INTERVAL);
                    self.poll();
                }
                Task::ClearMessage => self.window.message.set(String::new()),
                Task::PromptInstall => self.prompt_install(),
                Task::PendingApply => self.apply(false),
            }
        }
    }

    /// Testler için: süre geçmiş gibi davranır.
    pub fn advance(self: &Rc<Self>, by: Duration) {
        self.skipped.set(self.skipped.get() + by);
        self.tick();
    }

    // --- arayüzden gelenler ---

    /// Adıyla bir düğme ya da menü işi. Bilinmeyen ad yok sayılır.
    pub fn act(self: &Rc<Self>, name: &str, arg: i32) {
        let w = &self.window;
        match name {
            "profile_changed" => self.profile_changed(),
            "read_device" => self.sync(),
            "reset_profile" => self.reset_profile(),
            "apply" => self.apply(true),
            "refresh_device" => {
                self.controller.borrow_mut().refresh_device();
                self.drain();
            }
            "udev_copied" => self.show_message(tr("udev kurulum komutu panoya kopyalandı."), Some(4000)),
            "import_profile" => self.pick_file(true),
            "export_profile" => self.pick_file(false),
            "about" => self.info(&trf("%1 %2", &[&tr("Havit MS963WB Kontrol Merkezi"), &VERSION]), &about_text()),
            "quit" => w.closed.set(true),
            "choose_language" => self.choose_language(arg != 0),
            "install" => self.install(),
            "uninstall" => self.ask(
                Pending::Uninstall,
                "Sistemden kaldır",
                "Uygulama kopyası, menü kısayolu ve basılı tutma servisi silinsin mi?",
            ),

            "button_selected" => self.populate_editor(),
            "binding_edited" => self.binding_edited(),
            "capture_combo" => self.capture_combo(),

            "macro_selected" => self.macro_selected(),
            "macro_new" => {
                let n = self.controller.borrow().model.macros().len() + 1;
                self.ask_text(Pending::NewMacro, "Yeni Makro", "Makro adı:", &trf("Makro %1", &[&n]));
            }
            "macro_rename" => {
                if let Some(m) = self.current_macro() {
                    self.ask_text(Pending::RenameMacro, "Makroyu Yeniden Adlandır", "Yeni ad:", &m.name);
                }
            }
            "macro_delete" => {
                self.delete_macro();
            }
            "record_toggled" if self.is_recording() => self.stop_recording(),
            "record_toggled" => self.start_recording(),
            "event_add_key" => self.ask_event(Pending::AddKey(insert_at(arg)), MacroEvent::KeyDown(0x04)),
            "event_add_delay" => self.ask_delay(Pending::AddDelay(insert_at(arg)), "Gecikme Ekle", 50),
            "event_edit" => self.edit_event(),
            "event_remove" => self.remove_event(),
            "event_move" => self.move_event(arg),
            "macro_options_edited" => self.macro_options_edited(),

            "stage_chosen" => self.choose_stage(arg),
            "performance_edited" => self.performance_edited(),
            "led_chosen" => self.choose_led(arg),
            "hold_toggled" => {
                let mut c = self.controller.borrow_mut();
                c.model.use_hold_service = w.hold_service.get();
                c.key_map_dirty = true;
            }
            "bounce_toggled" => {
                if let Err(e) = hold_service::set_bounce(w.bounce_service.get()) {
                    w.bounce_service.set(hold_service::bounce_enabled());
                    self.info(tr("Orta tuş filtresi"), &e);
                }
            }

            "dialog_accepted" => self.dialog_accepted(),
            "dialog_rejected" => self.dialog_rejected(),
            "dialog_extra" => self.dialog_extra(),
            "combo_edited" => self.combo_edited(),
            _ => {}
        }
    }

    fn fill_static(&self) {
        let w = &self.window;
        let options = |o: &[(ButtonFunction, &'static str)]| strings(o.iter().map(|(_, t)| *t));
        w.profiles.set((1..=PROFILE_COUNT).map(|i| trf("Profil %1", &[&i])).collect::<Vec<_>>());
        w.basic_options.set(options(BASIC));
        w.media_options.set(options(MEDIA));
        w.advanced_options.set(options(ADVANCED));
        w.preset_options.set(strings(PRESETS.iter().map(|p| p.2)));
        w.led_titles.set(strings(LED.iter().map(|l| l.0)));
        w.led_descriptions.set(strings(LED.iter().map(|l| l.1)));
        w.combo_keys.set(std::iter::once(tr("(Tuş Yok)").to_owned()).chain(combo_keys().map(key_name)).collect::<Vec<_>>());
        w.event_keys.set(key_table().iter().map(|k| k.name.to_owned()).collect::<Vec<_>>());
        w.udev_command.set(transport::UDEV_INSTALL_CMD.into());
        w.bounce_service.set(hold_service::bounce_enabled());
        self.show_language(i18n::language());
        w.can_install.set(self_install::state(VERSION) != self_install::State::NotAppImage);
        w.can_uninstall.set(self_install::installed_path().exists());
    }

    // --- cihaz işleri ---

    fn start(self: &Rc<Self>, job: Option<Job>) {
        self.drain();
        let Some(job) = job else { return };
        let Some(post) = self.poster.clone() else {
            let result = job.run();
            self.finished(result);
            return;
        };
        *self.worker.borrow_mut() = Some(std::thread::spawn(move || {
            let result = job.run();
            post(Box::new(move |ui| ui.finished(result)));
        }));
    }

    fn finished(self: &Rc<Self>, result: JobResult) {
        self.controller.borrow_mut().finish(result);
        self.drain();
    }

    /// Denetleyicinin biriktirdiği olayları ekrana yansıtır.
    fn drain(self: &Rc<Self>) {
        let events = self.controller.borrow_mut().take_events();
        for e in events {
            match &e {
                Event::Message(text, ms) => self.show_message(text, *ms),
                Event::ReloadSettings => self.reload_settings(),
                Event::RestartPoll if self.live() => self.schedule(Task::Poll, POLL_INTERVAL),
                Event::RunPendingApply => self.schedule(Task::PendingApply, Duration::ZERO),
                _ => {}
            }
            self.history.borrow_mut().push(e);
        }
        let c = self.controller.borrow();
        self.window.busy.set(c.busy);
        self.window.device_text.set(c.device_text.as_str().into());
        self.window.needs_udev.set(c.needs_udev());
    }

    fn show_message(&self, text: &str, ms: Option<u32>) {
        self.window.message.set(text.into());
        self.tasks.borrow_mut().retain(|t| t.1 != Task::ClearMessage);
        if let Some(ms) = ms {
            self.schedule(Task::ClearMessage, Duration::from_millis(ms.into()));
        }
    }

    pub fn apply(self: &Rc<Self>, key_map: bool) {
        if !self.controller.borrow().job_running() {
            self.stop_recording();
        }
        let job = self.controller.borrow_mut().apply(key_map);
        self.start(job);
    }

    pub fn sync(self: &Rc<Self>) {
        let job = self.controller.borrow_mut().sync();
        self.start(job);
    }

    pub fn poll(self: &Rc<Self>) {
        if self.is_recording() {
            return;
        }
        let job = self.controller.borrow_mut().poll();
        self.start(job);
    }

    /// Pencere kapanırken: fareye yazılan iş yarıda kalmasın.
    pub fn wait_for_worker(&self) {
        let Some(worker) = self.worker.borrow_mut().take() else { return };
        let end = Instant::now() + CLOSE_WAIT;
        while !worker.is_finished() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    // --- profil ---

    fn profile_changed(self: &Rc<Self>) {
        self.controller.borrow_mut().model.set_active_index(self.window.profile.get().max(0) as usize);
        self.reload_profile();
    }

    fn reload_profile(self: &Rc<Self>) {
        self.reload_buttons();
        self.reload_settings();
    }

    fn reset_profile(self: &Rc<Self>) {
        {
            let mut c = self.controller.borrow_mut();
            let i = c.model.active_index();
            c.model.reset_profile(i);
        }
        self.reload_profile();
        self.show_message(tr("Aktif profil fabrika varsayılanlarına sıfırlandı."), Some(4000));
    }

    fn pick_file(self: &Rc<Self>, import: bool) {
        let Some(post) = self.poster.clone() else { return };
        if self.file_dialog.replace(true) {
            return;
        }
        let mut dialog = rfd::FileDialog::new();
        dialog = if import {
            dialog
                .set_title(tr("Profil İçe Aktar"))
                .add_filter(tr("Profil Dosyaları (*.ini)"), &["ini"])
                .add_filter(tr("Tüm Dosyalar (*)"), &["*"])
        } else {
            dialog
                .set_title(tr("Profil Dışa Aktar"))
                .add_filter(tr("Profil Dosyası (*.ini)"), &["ini"])
                .set_file_name("profile.ini")
        };
        std::thread::spawn(move || {
            let path: Option<PathBuf> = if import { dialog.pick_file() } else { dialog.save_file() };
            post(Box::new(move |ui| {
                ui.file_dialog.set(false);
                if let Some(p) = path {
                    if import { ui.import_file(&p) } else { ui.export_file(&p) }
                }
            }));
        });
    }

    pub fn import_file(self: &Rc<Self>, path: &Path) {
        let r = self.controller.borrow_mut().import_profile(path);
        match r {
            Ok(()) => {
                self.reload_profile();
                self.show_message(&trf("Profil içe aktarıldı: %1", &[&path.display()]), Some(4000));
            }
            Err(e) => self.info(tr("İçe Aktarma Hatası"), &e),
        }
    }

    pub fn export_file(self: &Rc<Self>, path: &Path) {
        let r = self.controller.borrow().export_profile(path);
        match r {
            Ok(()) => self.show_message(&trf("Profil dışa aktarıldı: %1", &[&path.display()]), Some(4000)),
            Err(e) => self.info(tr("Dışa Aktarma Hatası"), &e),
        }
    }

    // --- Tuşlar ---

    fn button_index(&self) -> usize {
        (self.window.button_index.get().max(0) as usize).min(BUTTON_COUNT - 1)
    }

    pub fn reload_buttons(&self) {
        self.reload_macro_choices();
        self.window.button_index.set(self.button_index() as i32);
        self.populate_editor();
        self.refresh_validation();
    }

    fn refresh_button_rows(&self) {
        let c = self.controller.borrow();
        let rows: Vec<Vec<String>> = c
            .model
            .active()
            .buttons
            .iter()
            .enumerate()
            .map(|(i, b)| vec![labels::button_name(i).to_owned(), labels::describe(b, &c.model)])
            .collect();
        self.window.button_rows.set(rows);
    }

    fn refresh_validation(&self) {
        let error = model::validate_profile(self.controller.borrow().model.active()).err();
        self.window.valid.set(error.is_none());
        self.window.validation.set(error.unwrap_or_default());
    }

    fn reload_macro_choices(&self) {
        let previous = self.chosen_macro();
        let macros: Vec<(u32, String)> =
            self.controller.borrow().model.macros().iter().map(|m| (m.id, m.name.clone())).collect();
        let w = &self.window;
        w.has_macros.set(!macros.is_empty());
        w.macro_options.set(if macros.is_empty() {
            strings(["(Kayıtlı makro yok - Makro sekmesinden oluşturun)"])
        } else {
            macros.iter().map(|m| m.1.clone()).collect()
        });
        let index = macros.iter().position(|m| m.0 == previous).unwrap_or(0);
        *self.macro_choices.borrow_mut() = macros.into_iter().map(|m| m.0).collect();
        w.macro_choice.set(index as i32);
        self.refresh_button_rows();
    }

    fn chosen_macro(&self) -> u32 {
        self.macro_choices.borrow().get(self.window.macro_choice.get().max(0) as usize).copied().unwrap_or(0)
    }

    fn populate_editor(&self) {
        let i = self.button_index();
        let b = self.controller.borrow().model.active().buttons[i];
        let w = &self.window;
        w.selected_button.set(trf("Seçili Tuş: %1", &[&labels::button_name(i)]));
        let category = labels::category(&b);
        w.category.set(category as i32);
        let index = |options| labels::index_of(options, &b).unwrap_or(0) as i32;
        match category {
            Category::Basic => w.basic.set(index(BASIC)),
            Category::Combo => w.combo_text.set(labels::combo(b.modifiers, b.key)),
            Category::Media => w.media.set(index(MEDIA)),
            Category::Advanced => w.advanced.set(index(ADVANCED)),
            Category::Macro => {
                if let Some(p) = self.macro_choices.borrow().iter().position(|id| *id == b.macro_id) {
                    w.macro_choice.set(p as i32);
                }
            }
            Category::Preset => w.preset.set(labels::preset_index(&b).unwrap_or(0) as i32),
        }
    }

    fn binding_edited(&self) {
        let w = &self.window;
        let pick = |options: &[(ButtonFunction, &str)], i: i32| {
            Binding::new(options[(i.max(0) as usize).min(options.len() - 1)].0)
        };
        let i = self.button_index();
        let mut b = self.controller.borrow().model.active().buttons[i];
        match w.category.get() {
            0 => b = pick(BASIC, w.basic.get()),
            1 => {
                b.func = Binding::new(ButtonFunction::KeyCombo).func;
                b.macro_id = 0;
                w.combo_text.set(if b.modifiers == 0 && b.key == 0 {
                    tr("(Atanmamış - Yakala düğmesine basın)").into()
                } else {
                    labels::combo(b.modifiers, b.key)
                });
            }
            2 => b = pick(MEDIA, w.media.get()),
            3 => b = pick(ADVANCED, w.advanced.get()),
            4 => b = Binding::assigned_macro(self.chosen_macro()),
            _ => {
                let p = PRESETS[(w.preset.get().max(0) as usize).min(PRESETS.len() - 1)];
                b = Binding::combo(p.0, p.1);
            }
        }
        self.assign(i, b);
    }

    fn assign(&self, i: usize, b: Binding) {
        {
            let mut c = self.controller.borrow_mut();
            c.model.active_mut().buttons[i] = b;
            c.key_map_dirty = true;
        }
        self.refresh_button_rows();
        self.refresh_validation();
    }

    // --- kombinasyon kutusu ---

    fn capture_combo(self: &Rc<Self>) {
        let i = self.button_index();
        let b = self.controller.borrow().model.active().buttons[i];
        self.set_combo(b.modifiers, b.key);
        self.open(
            Pending::Combo(i),
            DialogKind::Combo,
            "Tuş Kombinasyonu",
            "Klavyenizde atamak istediğiniz tuşa (veya Ctrl/Shift/Alt ile kombinasyona) basın. Doğru görününce Tamam'a tıklayın. Esc: iptal. Listeden de seçebilirsiniz:",
        );
    }

    pub fn set_combo(&self, mods: u8, key: u8) {
        let w = &self.window;
        w.combo_ctrl.set(mods & modifier::CTRL != 0);
        w.combo_shift.set(mods & modifier::SHIFT != 0);
        w.combo_alt.set(mods & modifier::ALT != 0);
        w.combo_win.set(mods & modifier::WIN != 0);
        w.combo_key.set(combo_keys().position(|c| c == key).map_or(0, |p| p as i32 + 1));
        self.combo_edited();
    }

    /// Kutudaki seçim: (değiştiriciler, tuş).
    pub fn combo(&self) -> (u8, u8) {
        let w = &self.window;
        let mods = [
            (w.combo_ctrl.get(), modifier::CTRL),
            (w.combo_shift.get(), modifier::SHIFT),
            (w.combo_alt.get(), modifier::ALT),
            (w.combo_win.get(), modifier::WIN),
        ]
        .iter()
        .filter(|(on, _)| *on)
        .fold(0, |m, (_, bit)| m | bit);
        let key = usize::try_from(w.combo_key.get() - 1).ok().and_then(|i| combo_keys().nth(i)).unwrap_or(0);
        (mods, key)
    }

    fn combo_edited(&self) {
        let (mods, key) = self.combo();
        self.window.combo_preview.set(labels::combo(mods, key));
        self.window.combo_valid.set(mods != 0 || key != 0);
    }

    /// Yakalama kutusu açıkken basılan tuş. `true`: tuş işlendi, pencereye gitmesin.
    pub fn combo_key_pressed(&self, key: i32, keypad: bool, mods: u8) -> bool {
        if key == keymap::ESCAPE && mods == 0 {
            return false;
        }
        if let Some(bit) = keymap::modifier_bit(key) {
            // Önceki tuş temizlenir; yoksa eski tuş yeni değiştiriciyle karışırdı.
            self.set_combo(mods | bit, 0);
            return true;
        }
        match keymap::key_code(key, keypad) {
            Some(code) if (0x04..=0x73).contains(&code) => {
                self.set_combo(mods, code);
                true
            }
            _ => false,
        }
    }

    // --- Makro ---

    pub fn current_macro(&self) -> Option<Macro> {
        self.controller.borrow().model.find_macro(self.selected_macro.get()).cloned()
    }

    pub fn reload_macros(&self) {
        let list: Vec<(u32, String)> =
            self.controller.borrow().model.macros().iter().map(|m| (m.id, m.name.clone())).collect();
        let row = list.iter().position(|m| m.0 == self.selected_macro.get()).or((!list.is_empty()).then_some(0));
        self.selected_macro.set(row.map_or(0, |r| list[r].0));
        self.window.macro_rows.set(list.into_iter().map(|m| m.1).collect::<Vec<_>>());
        self.window.macro_index.set(row.map_or(-1, |r| r as i32));
        self.refresh_events(None);
    }

    fn macro_selected(&self) {
        self.stop_recording();
        let id = usize::try_from(self.window.macro_index.get())
            .ok()
            .and_then(|i| self.controller.borrow().model.macros().get(i).map(|m| m.id));
        self.selected_macro.set(id.unwrap_or(0));
        self.refresh_events(None);
    }

    /// Makro veya makro listesi değişti: atama listesi yenilenir, sonraki Uygula tuş haritasını da yazar.
    fn macros_changed(&self) {
        self.controller.borrow_mut().key_map_dirty = true;
        self.reload_macro_choices();
    }

    pub fn create_macro(&self, name: &str) -> u32 {
        let name = if name.trim().is_empty() { tr("Yeni Makro") } else { name.trim() };
        let id = self.controller.borrow_mut().model.add_macro(Macro {
            id: 0,
            name: name.to_owned(),
            loop_mode: LoopMode::Times,
            loop_count: 1,
            ignore_delay: false,
            events: Vec::new(),
        });
        self.selected_macro.set(id);
        self.reload_macros();
        self.macros_changed();
        id
    }

    pub fn delete_macro(self: &Rc<Self>) -> bool {
        if self.selected_macro.get() == 0 {
            return false;
        }
        self.stop_recording();
        let r = self.controller.borrow_mut().model.remove_macro(self.selected_macro.get());
        if let Err(e) = r {
            self.set_notice(&e, true);
            self.info(tr("Makro Silinemedi"), &e);
            return false;
        }
        self.selected_macro.set(0);
        self.set_notice("", false);
        self.reload_macros();
        self.macros_changed();
        true
    }

    fn set_notice(&self, text: &str, warning: bool) {
        self.window.notice.set(text.into());
        self.window.notice_warning.set(warning);
    }

    fn change_macro(&self, f: impl FnOnce(&mut Macro)) -> bool {
        let mut c = self.controller.borrow_mut();
        c.model.find_macro_mut(self.selected_macro.get()).map(f).is_some()
    }

    fn change_events(&self, select: Option<usize>, f: impl FnOnce(&mut Vec<MacroEvent>)) {
        if self.change_macro(|m| f(&mut m.events)) {
            self.refresh_events(select);
            self.macros_changed();
        }
    }

    pub fn append_event(&self, e: MacroEvent) {
        self.change_events(None, |events| events.push(e));
    }

    fn insert_event(&self, at: Option<usize>, e: MacroEvent) {
        let len = self.current_macro().map_or(0, |m| m.events.len());
        let at = at.unwrap_or(len).min(len);
        self.change_events(Some(at), |events| events.insert(at, e));
    }

    fn event_row(&self) -> Option<usize> {
        let row = usize::try_from(self.window.event_index.get()).ok()?;
        (row < self.current_macro()?.events.len()).then_some(row)
    }

    fn edit_event(&self) {
        let (Some(row), Some(m)) = (self.event_row(), self.current_macro()) else { return };
        match m.events[row] {
            MacroEvent::Delay(ms) => self.ask_delay(Pending::EditDelay(row), "Gecikmeyi Düzenle", ms),
            e => self.ask_event(Pending::EditKey(row), e),
        }
    }

    fn remove_event(&self) {
        let (Some(row), Some(m)) = (self.event_row(), self.current_macro()) else { return };
        // Seçim sıradaki satıra geçer; klavyeyle art arda silinebilir.
        let next = m.events.len().checked_sub(2).map(|last| row.min(last));
        self.change_events(next, |e| {
            e.remove(row);
        });
    }

    /// Seçili satırı `by` satır kaydırır; aradaki satırların sırası değişmez.
    fn move_event(&self, by: i32) {
        let (Some(row), Some(m)) = (self.event_row(), self.current_macro()) else { return };
        if let Some(to) = row.checked_add_signed(by as isize).filter(|t| *t < m.events.len()) {
            self.change_events(Some(to), |e| {
                let event = e.remove(row);
                e.insert(to, event);
            });
        }
    }

    fn macro_options_edited(&self) {
        let w = &self.window;
        let changed = self.change_macro(|m| {
            m.ignore_delay = w.ignore_delay.get();
            m.loop_mode = LoopMode::from_code(w.loop_mode.get() as u8).unwrap_or(LoopMode::Times);
            m.loop_count = w.loop_count.get().clamp(1, 0xFFFD) as u16;
        });
        if changed {
            self.refresh_records();
            self.macros_changed();
        }
    }

    fn refresh_events(&self, select: Option<usize>) {
        let w = &self.window;
        let m = self.current_macro();
        w.has_macro.set(m.is_some());
        let mut table: Vec<Vec<String>> = Vec::new();
        if let Some(m) = &m {
            for (i, e) in m.events.iter().enumerate() {
                let (kind, value) = match e {
                    MacroEvent::KeyDown(k) => (tr("Bas"), key_name(*k)),
                    MacroEvent::KeyUp(k) => (tr("Bırak"), key_name(*k)),
                    MacroEvent::Delay(ms) => (tr("Gecikme"), format!("{ms} ms")),
                };
                table.push(vec![(i + 1).to_string(), kind.to_owned(), value]);
            }
            w.ignore_delay.set(m.ignore_delay);
            w.loop_mode.set(m.loop_mode.code().into());
            w.loop_count.set(m.loop_count.into());
        }
        w.event_rows.set(table);
        w.event_index.set(select.map_or(-1, |s| s as i32));
        self.refresh_records();
    }

    fn refresh_records(&self) {
        let m = self.current_macro();
        let used = m.as_ref().map_or(0, |m| encode_macro(0, m).records);
        let keys = m.map_or(0, |m| m.events.iter().filter(|e| !matches!(e, MacroEvent::Delay(_))).count());
        self.window.records.set(used.min(MAX_MACRO_RECORDS) as i32);
        self.window.records_text.set(
            if keys > MAX_MACRO_RECORDS {
                trf("Donanım belleği: %1 / 71 kayıt (Uyarı: %2 tuş olayı, fazlası kırpılır!)", &[&used, &keys])
            } else {
                trf("Donanım belleği: %1 / 71 kayıt", &[&used])
            },
        );
    }

    pub fn is_recording(&self) -> bool {
        self.recording.borrow().active
    }

    pub fn start_recording(&self) {
        if self.is_recording() || self.current_macro().is_none() {
            return;
        }
        *self.recording.borrow_mut() = Recording { active: true, ..Default::default() };
        self.window.recording.set(true);
        self.set_notice(
            tr("Kayıt aktif: Klavye ve fare tuşları kaydediliyor. Bitirmek için 'Kaydı Durdur' düğmesine tıklayın."),
            false,
        );
    }

    pub fn stop_recording(&self) {
        if !std::mem::take(&mut *self.recording.borrow_mut()).active {
            return;
        }
        self.window.recording.set(false);
        self.set_notice("", false);
        self.macros_changed();
    }

    pub fn record(&self, code: u8, pressed: bool) {
        let now = Instant::now();
        let last = self.recording.borrow_mut().last.replace(now);
        self.change_macro(|m| {
            if let (Some(last), false) = (last, m.ignore_delay) {
                let ms = now.duration_since(last).as_millis().min(MAX_DELAY_MS.into()) as u32;
                if ms > 0 {
                    m.events.push(MacroEvent::Delay(ms));
                }
            }
            m.events.push(if pressed { MacroEvent::KeyDown(code) } else { MacroEvent::KeyUp(code) });
        });
        self.refresh_events(None);
    }

    // --- pencere olayları: kayıt ve yakalama ---

    /// Kayıt ya da kombinasyon yakalama sürerken gelen tuş; `key` ve `modifiers` Qt'nin değerleridir.
    /// `true`: tuş işlendi, başka yere gitmesin.
    pub fn key_event(&self, key: i32, modifiers: i32, repeat: bool, pressed: bool) -> bool {
        let keypad = keymap::is_keypad(modifiers);
        if self.is_recording() {
            let code = keymap::key_code(key, keypad);
            if let (Some(code), false) = (code, repeat) {
                self.record(code, pressed);
            }
            repeat || code.is_some()
        } else if pressed && matches!(self.pending.get(), Pending::Combo(_)) {
            repeat || self.combo_key_pressed(key, keypad, keymap::modifier_mask(modifiers))
        } else {
            false
        }
    }

    /// Kayıt sürerken "Kaydı Durdur" düğmesi dışında basılan fare düğmesi (Qt değeri).
    pub fn mouse_event(&self, button: i32, pressed: bool) -> bool {
        let code = match button {
            1 => MOUSE_LEFT,
            2 => MOUSE_RIGHT,
            4 => MOUSE_MIDDLE,
            _ => return false,
        };
        if self.is_recording() {
            self.record(code, pressed);
        }
        self.is_recording()
    }

    // --- Performans, LED, Servisler ---

    pub fn reload_settings(&self) {
        let c = self.controller.borrow();
        let p = c.model.active();
        let w = &self.window;
        for (prop, dpi) in w.dpi().iter().zip(p.dpi) {
            if dpi > 0 {
                prop.set(i32::from(dpi).clamp(300, 12000));
            }
        }
        w.stage.set(i32::from(p.active_stage).min(DPI_STAGE_COUNT as i32 - 1));
        w.polling.set(POLLING_CODES.iter().position(|c| *c == p.polling).unwrap_or(2) as i32);
        w.lod.set(if p.lod < 4 { p.lod.into() } else { 2 });
        w.fire.set(i32::from(p.fire_ms).clamp(10, 300));
        w.led.set(if (p.led as usize) < LED.len() { p.led.into() } else { 0 });
        w.hold_service.set(c.model.use_hold_service);
    }

    fn performance_edited(&self) {
        let w = &self.window;
        let mut c = self.controller.borrow_mut();
        let p = c.model.active_mut();
        p.dpi = w.dpi().map(|v| v.get().clamp(300, 12000) as u16);
        p.active_stage = w.stage.get() as u8;
        p.polling = POLLING_CODES[w.polling.get().clamp(0, 3) as usize];
        p.lod = w.lod.get().max(0) as u8;
        p.fire_ms = w.fire.get().clamp(10, 300) as u16;
    }

    fn choose_stage(self: &Rc<Self>, i: i32) {
        self.window.stage.set(i);
        self.controller.borrow_mut().model.active_mut().active_stage = i as u8;
        self.apply(false);
    }

    fn choose_led(&self, i: i32) {
        self.window.led.set(i);
        self.controller.borrow_mut().model.active_mut().led = i as u8;
    }

    // --- iletişim kutuları ---

    fn open(&self, pending: Pending, kind: DialogKind, title: &str, text: &str) {
        self.open_with(pending, kind, title, text, ("Tamam", if pending == Pending::Info { "" } else { "İptal" }, ""));
    }

    fn open_with(&self, pending: Pending, kind: DialogKind, title: &str, text: &str, buttons: (&str, &str, &str)) {
        self.pending.set(pending);
        self.window.dialog.set(DialogSpec {
            kind,
            title: tr(title).into(),
            text: tr(text).into(),
            accept: tr(buttons.0).into(),
            reject: tr(buttons.1).into(),
            extra: tr(buttons.2).into(),
        });
    }

    fn info(&self, title: &str, text: &str) {
        self.open(Pending::Info, DialogKind::Message, title, text);
    }

    fn ask(&self, pending: Pending, title: &str, text: &str) {
        self.open_with(pending, DialogKind::Message, title, text, ("Evet", "Hayır", ""));
    }

    fn ask_text(&self, pending: Pending, title: &str, label: &str, value: &str) {
        self.window.dialog_text.set(value.into());
        self.open(pending, DialogKind::Text, title, label);
    }

    fn ask_delay(&self, pending: Pending, title: &str, ms: u32) {
        self.window.dialog_number.set(ms.min(MAX_DELAY_MS) as i32);
        self.open(pending, DialogKind::Number, title, "Gecikme süresi (ms):");
    }

    fn ask_event(&self, pending: Pending, e: MacroEvent) {
        let (kind, key) = match e {
            MacroEvent::KeyUp(k) => (1, k),
            MacroEvent::KeyDown(k) => (0, k),
            MacroEvent::Delay(_) => (0, 0),
        };
        self.window.event_kind.set(kind);
        self.window.event_key.set(key_table().iter().position(|k| k.code == key).unwrap_or(0) as i32);
        self.open(pending, DialogKind::Event, "Tuş / Fare Olayı", "");
    }

    fn close_dialog(&self) -> Pending {
        self.window.dialog.set(DialogSpec::default());
        self.pending.take()
    }

    fn dialog_accepted(self: &Rc<Self>) {
        let w = &self.window;
        let text = w.dialog_text.get().trim().to_owned();
        let delay = MacroEvent::Delay(w.dialog_number.get().max(0) as u32);
        let code = key_table().get(w.event_key.get().max(0) as usize).map_or(0, |k| k.code);
        let key = if w.event_kind.get() == 1 { MacroEvent::KeyUp(code) } else { MacroEvent::KeyDown(code) };
        let (mods, combo_key) = self.combo();
        match self.close_dialog() {
            Pending::None | Pending::Info => {}
            Pending::NewMacro => {
                if !text.is_empty() {
                    self.create_macro(&text);
                }
            }
            Pending::RenameMacro => {
                if !text.is_empty() && self.change_macro(|m| m.name = text) {
                    self.reload_macros();
                    self.macros_changed();
                }
            }
            Pending::AddKey(at) => self.insert_event(at, key),
            Pending::AddDelay(at) => self.insert_event(at, delay),
            Pending::EditKey(row) => self.change_events(Some(row), |e| e[row] = key),
            Pending::EditDelay(row) => self.change_events(Some(row), |e| e[row] = delay),
            Pending::Combo(i) => {
                w.combo_text.set(labels::combo(mods, combo_key));
                self.assign(i, Binding::combo(mods, combo_key));
            }
            Pending::InstallPrompt { .. } => self.install(),
            Pending::Uninstall => self.ask(
                Pending::UninstallSettings,
                "Ayarlar",
                "Profillerin ve ayarların da silinsin mi? (Hayır: ayarların korunur)",
            ),
            Pending::UninstallSettings => self.uninstall(true),
        }
    }

    fn dialog_rejected(&self) {
        if self.close_dialog() == Pending::UninstallSettings {
            self.uninstall(false);
        }
    }

    fn dialog_extra(&self) {
        let Pending::InstallPrompt { update } = self.close_dialog() else { return };
        let c = self.controller.borrow();
        let _ = if update {
            storage::set_state(c.config_dir(), &[("SkippedUpdateVersion", &VERSION)])
        } else {
            storage::set_state(c.config_dir(), &[("InstallPromptDisabled", &true)])
        };
    }

    // --- dil, kurulum ---

    fn show_language(&self, l: Language) {
        self.window.language_tr.set(l == Language::Turkish);
        self.window.language_en.set(l == Language::English);
    }

    fn choose_language(&self, english: bool) {
        let l = if english { Language::English } else { Language::Turkish };
        self.show_language(l);
        let code = if english { "en" } else { "tr" };
        let _ = storage::set_state(self.controller.borrow().config_dir(), &[("Language", &code)]);
        if l != i18n::language() {
            self.info(
                "Dil / Language",
                "Dil değişikliği uygulamayı yeniden başlatınca geçerli olur / Restart the app to apply the language change.",
            );
        }
    }

    fn prompt_install(self: &Rc<Self>) {
        use self_install::State;
        let update = match self_install::state(VERSION) {
            State::NotInstalled => false,
            State::InstalledOlder => true,
            _ => return,
        };
        if self.pending.get() != Pending::None {
            self.schedule(Task::PromptInstall, Duration::from_millis(600));
            return;
        }
        let state = Ini::load_lenient(&storage::state_file(self.controller.borrow().config_dir()));
        if update && state.string("SkippedUpdateVersion").as_deref() == Some(VERSION)
            || !update && state.boolean("InstallPromptDisabled", false)
        {
            return;
        }
        let pending = Pending::InstallPrompt { update };
        if update {
            let text = trf(
                "Kurulu sürüm %1, bu sürüm %2. Kurulu sürüm güncellensin mi?",
                &[&self_install::installed_version(), &VERSION],
            );
            let buttons = ("Güncelle", "Şimdi değil", "Bu sürümü atla");
            self.open_with(pending, DialogKind::Message, "Güncelle", &text, buttons);
        } else {
            let text = "Uygulama uygulama menüsüne eklensin mi? Eklenince bu AppImage dosyasına artık ihtiyaç kalmaz.";
            self.open_with(pending, DialogKind::Message, "Sisteme ekle", text, ("Ekle", "Şimdi değil", "Bir daha sorma"));
        }
    }

    fn install(&self) {
        let update = self_install::state(VERSION) == self_install::State::InstalledOlder;
        match self_install::install(VERSION) {
            Ok(()) if update => self.info("Tamam", "Güncellendi. Yeni sürüm bir sonraki açılışta kullanılır."),
            Ok(()) => self.info(
                "Tamam",
                "Eklendi. Artık uygulama menüsünden açabilirsin; indirdiğin AppImage dosyasını silebilirsin.",
            ),
            Err(e) => self.info("Hata", &e),
        }
    }

    fn uninstall(&self, remove_settings: bool) {
        let r = self_install::uninstall(self.controller.borrow().config_dir(), remove_settings);
        match r {
            Ok(()) => self.info("Tamam", "Kaldırıldı."),
            Err(e) => self.info("Hata", &e),
        }
    }
}
