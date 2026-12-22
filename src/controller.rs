// SPDX-License-Identifier: AGPL-3.0-only
//! Pencereden bağımsız uygulama mantığı: kaydetme, fareye yazma, okuma, 3 saniyelik yoklama.
//! Uzun cihaz işlemleri `Job` olarak verilir; arayüz onları ayrı iş parçacığında `Job::run` ile çalıştırıp
//! sonucu `Controller::finish` ile geri verir.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::i18n::{tr, trf};
use crate::model::{Model, validate_profile};
use crate::protocol::{self, DeviceStatus, Macro, device_dpi_table};
use crate::transport::{DeviceInfo, HidTransport};
use crate::types::Profile;
use crate::{hold_map, hold_service, messages, storage};

pub type SharedTransport = Arc<Mutex<Box<dyn HidTransport>>>;
pub type Enumerator = Box<dyn Fn() -> Vec<DeviceInfo>>;

const DPI_REPAIR_INTERVAL: Duration = Duration::from_secs(30);

pub enum Job {
    Apply { transport: SharedTransport, profile: Box<Profile>, macros: Vec<Macro>, key_map: bool },
    Read { transport: SharedTransport, silent: bool },
}

pub enum JobResult {
    Applied { result: Result<(), String>, profile: Box<Profile>, key_map: bool },
    Read { result: Result<DeviceStatus, String>, silent: bool },
}

fn ensure_open(t: &mut dyn HidTransport) -> Result<(), String> {
    if t.is_open() { Ok(()) } else { t.open_first() }
}

impl Job {
    pub fn run(self) -> JobResult {
        match self {
            Job::Apply { transport, profile, macros, key_map } => {
                let mut main = transport.lock().unwrap_or_else(|e| e.into_inner());
                let settings = profile.to_settings();
                let send = |t: &mut dyn HidTransport| {
                    protocol::apply(as_protocol(t), &settings, &macros, key_map).map_err(|e| messages::apply_error(&e))
                };
                // Tuş haritası/makro çıkış raporudur ve kontrol aktarımı ister; o yol yoksa normal yola düşülür.
                let mut session = if key_map { main.write_session() } else { None };
                if session.is_some() {
                    main.close(); // arayüz ayrılınca hidraw tutamacı geçersiz kalır
                }
                let session = session.as_mut().and_then(|s| s.open_first().is_ok().then_some(s));
                let result = match session {
                    Some(s) => {
                        let r = send(s.as_mut());
                        s.close(); // usbhid'i geri bağlar
                        r
                    }
                    None => ensure_open(main.as_mut()).and_then(|()| send(main.as_mut())),
                };
                JobResult::Applied { result, profile, key_map }
            }
            Job::Read { transport, silent } => {
                let mut main = transport.lock().unwrap_or_else(|e| e.into_inner());
                let result = ensure_open(main.as_mut()).and_then(|()| {
                    protocol::read_status(as_protocol(main.as_mut())).map_err(|e| messages::read_error(&e))
                });
                JobResult::Read { result, silent }
            }
        }
    }
}

fn as_protocol(t: &mut dyn HidTransport) -> &mut dyn protocol::Transport {
    t
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Durum çubuğu iletisi; `None` süre: yeni ileti gelene kadar kalır.
    Message(String, Option<u32>),
    ApplyFinished { written: bool },
    SyncFinished { ok: bool },
    /// Performans, LED ve Servisler sekmeleri modelden yeniden yüklenmeli.
    ReloadSettings,
    /// Başarılı yazma: yoklama sayacı baştan başlasın.
    RestartPoll,
    /// Bekleyen hızlı yazma, sıradaki olay döngüsünde `apply(false)` ile yapılmalı.
    RunPendingApply,
}

pub struct Controller {
    pub model: Model,
    config_dir: PathBuf,
    enumerate: Enumerator,
    transport: SharedTransport,
    pub detected: bool,
    pub accessible: bool,
    pub device_text: String,
    /// Düğmeler kilitli mi (sessiz yoklama kilitlemez).
    pub busy: bool,
    running: bool,
    pending_quick: bool,
    /// Açılışta doğrudur: ilk Uygula tuş haritasını da yazar (cihazdaki eski atamalar temizlenir).
    pub key_map_dirty: bool,
    last_status: Option<DeviceStatus>,
    last_repair: Option<Instant>,
    events: Vec<Event>,
}

impl Controller {
    pub fn new(config_dir: &Path, transport: Box<dyn HidTransport>, enumerate: Enumerator) -> Self {
        let mut c = Self {
            model: Model::new(),
            config_dir: config_dir.to_path_buf(),
            enumerate,
            transport: Arc::new(Mutex::new(transport)),
            detected: false,
            accessible: false,
            device_text: String::new(),
            busy: false,
            running: false,
            pending_quick: false,
            key_map_dirty: true,
            last_status: None,
            last_repair: None,
            events: Vec::new(),
        };
        let loaded = storage::load_workspace(config_dir, &mut c.model);
        c.refresh_device();
        if let Err(e) = loaded {
            c.message(trf("Uyarı: %1", &[&e]), 5000);
        }
        c
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    pub fn job_running(&self) -> bool {
        self.running
    }
    pub fn device_ready(&self) -> bool {
        self.detected && self.accessible
    }
    pub fn needs_udev(&self) -> bool {
        self.detected && !self.accessible
    }
    pub fn message(&mut self, text: impl Into<String>, ms: u32) {
        self.events.push(Event::Message(text.into(), Some(ms)));
    }

    pub fn refresh_device(&mut self) {
        let found = (self.enumerate)().into_iter().find(DeviceInfo::is_config);
        self.detected = found.is_some();
        self.accessible = found.as_ref().is_some_and(|d| d.accessible);
        self.device_text = match found {
            Some(d) => {
                let name = if d.product.is_empty() { "MS963WB" } else { &d.product };
                let summary = format!("{name} ({:04x}:{:04x}) - {}", d.vendor_id, d.product_id, d.path);
                if d.accessible {
                    trf("Bağlı: %1 (Erişilebilir)", &[&summary])
                } else {
                    trf("Cihaz bulundu: %1 - /dev/hidraw izni yok (udev kuralı gerekli)", &[&summary])
                }
            }
            None => tr("Cihaz bağlı değil (248a:5b49 / 248a:5b4a) - değişiklikler yerel olarak kaydedilir").to_owned(),
        };
    }

    fn fail_apply(&mut self, text: String) -> Option<Job> {
        self.message(text, 5000);
        self.events.push(Event::ApplyFinished { written: false });
        None
    }

    /// Önce diske, sonra fareye yazar. `key_map` yanlışsa yalnız küçük ayarlar gider (DPI kademesi tıklaması).
    pub fn apply(&mut self, key_map: bool) -> Option<Job> {
        if self.running {
            self.pending_quick |= !key_map;
            return None;
        }
        if let Err(e) = validate_profile(self.model.active()) {
            return self.fail_apply(e);
        }
        if let Err(e) = storage::save_workspace(&self.config_dir, &self.model) {
            return self.fail_apply(trf("Yerel kayıt hatası: %1", &[&e]));
        }
        if key_map {
            let r = if self.model.use_hold_service {
                hold_service::sync(&self.config_dir, &hold_map::from_profile(self.model.active()))
            } else {
                hold_service::disable(&self.config_dir)
            };
            if let Err(e) = r {
                self.message(e, 8000);
            }
        }
        self.refresh_device();
        if !self.device_ready() {
            let text = if self.detected {
                tr("Ayarlar yerel olarak kaydedildi (udev izni olmadığı için cihaza yazılmadı).")
            } else {
                tr("Ayarlar yerel olarak kaydedildi (cihaz bağlı değil).")
            };
            return self.fail_apply(text.to_owned());
        }
        self.busy = true;
        self.running = true;
        self.events.push(Event::Message(tr("Ayarlar fareye yazılıyor...").to_owned(), None));
        let active = self.model.active();
        let profile = if self.model.use_hold_service { hold_map::firmware_profile(active) } else { active.clone() };
        Some(Job::Apply {
            transport: self.transport.clone(),
            profile: Box::new(profile),
            macros: self.model.macros().to_vec(),
            key_map: key_map && self.key_map_dirty,
        })
    }

    pub fn sync(&mut self) -> Option<Job> {
        if self.running {
            return None;
        }
        self.refresh_device();
        if !self.device_ready() {
            let text = if self.detected {
                tr("Cihazdan okunamadı: /dev/hidraw erişim izni yok.")
            } else {
                tr("Cihazdan okunamadı: bağlı MS963WB yok.")
            };
            self.message(text, 5000);
            self.events.push(Event::SyncFinished { ok: false });
            return None;
        }
        self.busy = true;
        self.events.push(Event::Message(tr("Cihazdan mevcut ayarlar okunuyor...").to_owned(), None));
        self.read_job(false)
    }

    /// Sessiz yoklama. Pencerenin görünürlüğünü ve makro kaydını arayüz denetler.
    pub fn poll(&mut self) -> Option<Job> {
        if self.running || !self.device_ready() {
            return None;
        }
        self.read_job(true)
    }

    fn read_job(&mut self, silent: bool) -> Option<Job> {
        self.running = true;
        Some(Job::Read { transport: self.transport.clone(), silent })
    }

    pub fn finish(&mut self, result: JobResult) {
        self.running = false;
        match result {
            JobResult::Applied { result, profile, key_map } => self.finish_apply(result, &profile, key_map),
            JobResult::Read { result, silent } => self.finish_read(result, silent),
        }
        if std::mem::take(&mut self.pending_quick) {
            self.events.push(Event::RunPendingApply);
        }
    }

    fn finish_apply(&mut self, result: Result<(), String>, written: &Profile, key_map: bool) {
        self.busy = false;
        let ok = result.is_ok();
        if ok {
            if key_map {
                self.key_map_dirty = false;
            }
            // Yazılan değer "bilinen durum" olur; yoksa sonraki yoklama uygulamanın kendi değişikliğini
            // dışarıdan gelmiş sayıp modeli yeniden yüklerdi.
            self.last_status = Some(DeviceStatus {
                firmware: self.last_status.as_ref().map_or(0, |s| s.firmware),
                dpi: device_dpi_table(&written.dpi),
                active_stage: written.active_stage,
                polling: written.polling,
                fire_ms: (written.fire_ms / 10).min(30) * 10,
                led: written.led,
            });
            self.events.push(Event::RestartPoll);
        }
        let text = match result {
            Ok(()) => tr("Ayarlar yerel olarak kaydedildi ve fareye uygulandı.").to_owned(),
            Err(e) => trf("Yerel kaydedildi, donanıma yazılamadı: %1", &[&e]),
        };
        self.message(text, 5000);
        self.events.push(Event::ApplyFinished { written: ok });
    }

    fn finish_read(&mut self, result: Result<DeviceStatus, String>, silent: bool) {
        if !silent {
            self.busy = false;
        }
        let st = match result {
            Ok(st) => st,
            Err(e) => {
                if !silent {
                    self.message(trf("Cihazdan okuma hatası: %1", &[&e]), 5000);
                    self.events.push(Event::SyncFinished { ok: false });
                }
                return;
            }
        };
        // Ham 0 kodu (çok düşük DPI) içeren tablo sıfırlanmış sayılır (bkz. PROTOCOL.md 7.10).
        let table_ok = st.dpi.iter().all(|v| *v >= 300);
        let mut effective = st;
        if !table_ok {
            effective.dpi = match &self.last_status {
                Some(l) => l.dpi,
                None => device_dpi_table(&self.model.active().dpi),
            };
        }
        let changed = self.last_status.as_ref() != Some(&effective);
        self.last_status = Some(effective);
        let user_pending = self.pending_quick;
        if !table_ok && self.accessible && self.last_repair.is_none_or(|t| t.elapsed() > DPI_REPAIR_INTERVAL) {
            self.last_repair = Some(Instant::now());
            self.pending_quick = true;
            self.message(
                tr("Faredeki DPI tablosu sıfırlanmış görünüyor; kayıtlı DPI değerleri yeniden yazılıyor."),
                5000,
            );
        }
        // Henüz yazılmamış bir tıklama bekliyorsa model cihazdaki eski değerle ezilmez.
        if (!silent || changed) && !user_pending {
            let p = self.model.active_mut();
            if table_ok {
                p.dpi = st.dpi;
            }
            p.active_stage = st.active_stage;
            p.polling = st.polling;
            p.fire_ms = st.fire_ms;
            p.led = st.led;
            self.events.push(Event::ReloadSettings);
            self.message(trf("Cihazdan okundu (FW v%1).", &[&st.firmware]), 5000);
            self.events.push(Event::SyncFinished { ok: true });
        }
    }

    pub fn import_profile(&mut self, path: &Path) -> Result<(), String> {
        let mut p = storage::load_profile(path).map_err(|e| trf("Profil dosyası okunamadı (%1)", &[&e]))?;
        let active = self.model.active_mut();
        p.name = std::mem::take(&mut active.name);
        *active = p;
        Ok(())
    }

    pub fn export_profile(&self, path: &Path) -> Result<(), String> {
        storage::save_profile(path, self.model.active())
    }
}
