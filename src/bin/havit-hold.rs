// SPDX-License-Identifier: AGPL-3.0-only
//! havit-hold: fare düğmelerini (BTN_*) gerçek "basılı tutma" ile klavye tuşlarına/kombinasyonlarına çevirir.
//! Fare, klavye atamalarını yalnız tek vuruş olarak çalıştırır; bu yardımcı düğmenin basılı kalma süresini tuşa
//! aynen aktarır. Ayarlar `~/.config/havit-ms963wb/hold.ini` dosyasındadır ("<BTN>=<KEY>,<KEY>"), değişince
//! kendiliğinden yeniden okunur. Ayar boşsa fare yakalanmaz.
//!
//! `--bounce-middle`: yalnız orta tuş çift basma filtresi. Ayrı servis olarak çalışır; açıksa atama servisi
//! `--dev "havit-bounce virtual mouse"` ile onun sanal faresini dinler.
use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::fs;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use libc::{c_int, c_ulong, input_event};

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_REL: u16 = 2;
const EV_MSC: u16 = 4;
const EV_MAX: usize = 0x1f;
const KEY_MAX: usize = 0x2ff;
const REL_MAX: usize = 0x0f;
const MSC_MAX: usize = 0x07;
const BTN_MIDDLE: u16 = 0x112;
const BUS_VIRTUAL: u16 = 0x06;

const fn ioc(dir: u32, kind: u8, nr: u32, size: usize) -> c_ulong {
    (dir << 30 | (size as u32) << 16 | (kind as u32) << 8 | nr) as c_ulong
}
const EVIOCGRAB: c_ulong = ioc(1, b'E', 0x90, 4);
const UI_DEV_CREATE: c_ulong = ioc(0, b'U', 1, 0);
const UI_DEV_DESTROY: c_ulong = ioc(0, b'U', 2, 0);
const UI_DEV_SETUP: c_ulong = ioc(1, b'U', 3, size_of::<libc::uinput_setup>());
const UI_SET_EVBIT: c_ulong = ioc(1, b'U', 100, 4);
const UI_SET_KEYBIT: c_ulong = ioc(1, b'U', 101, 4);
const UI_SET_RELBIT: c_ulong = ioc(1, b'U', 102, 4);
const UI_SET_MSCBIT: c_ulong = ioc(1, b'U', 104, 4);

/// Sahte aralıklar 4-29 ms, gerçek aralıklar en az 40 ms ölçüldü.
const MIDDLE_BOUNCE_US: i64 = 40_000;

static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn on_signal(_: c_int) {
    STOP.store(true, Ordering::Relaxed);
}

type HoldMap = BTreeMap<u16, Vec<u16>>;

fn config_path() -> String {
    match std::env::var("XDG_CONFIG_HOME") {
        Ok(x) if !x.is_empty() => format!("{x}/havit-ms963wb/hold.ini"),
        _ => format!("{}/.config/havit-ms963wb/hold.ini", std::env::var("HOME").unwrap_or_else(|_| ".".into())),
    }
}

/// Baştaki sayıyı okur (sonrası yok sayılır); sayı yoksa 0.
fn number(s: &str) -> usize {
    let s = s.trim_start();
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    s[..end].parse().unwrap_or(0)
}

fn parse_config(text: &str) -> HoldMap {
    let mut map = HoldMap::new();
    for line in text.lines() {
        let Some((button, keys)) = line.split_once('=') else { continue };
        let keys: Vec<u16> =
            keys.split(',').map(number).filter(|k| *k > 0 && *k < KEY_MAX).map(|k| k as u16).collect();
        if let (Ok(b @ 1..), false) = (u16::try_from(number(button)), keys.is_empty()) {
            map.insert(b, keys);
        }
    }
    map
}

fn perror(what: &str) {
    eprintln!("{what}: {}", last_error());
}
fn last_error() -> String {
    let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
    // SAFETY: strerror geçerli bir C metni döndürür.
    unsafe { CStr::from_ptr(libc::strerror(code)) }.to_string_lossy().into_owned()
}

/// Ad sysfs'ten okunur: düğümü açma yetkisi olmasa da fare bulunur ve hata doğru bildirilir.
fn find_device(wanted: &str) -> Option<String> {
    fs::read_dir("/dev/input").ok()?.flatten().filter_map(|e| e.file_name().into_string().ok()).find_map(|n| {
        if !n.starts_with("event") {
            return None;
        }
        let name = fs::read_to_string(format!("/sys/class/input/{n}/device/name")).ok()?;
        (name.lines().next() == Some(wanted)).then(|| format!("/dev/input/{n}"))
    })
}

fn open(path: &str, flags: c_int) -> Option<OwnedFd> {
    let p = CString::new(path).ok()?;
    // SAFETY: geçerli C metni; başarılı fd'nin sahipliği alınır.
    unsafe {
        let fd = libc::open(p.as_ptr(), flags | libc::O_CLOEXEC);
        (fd >= 0).then(|| OwnedFd::from_raw_fd(fd))
    }
}

fn ioctl_int(fd: &OwnedFd, request: c_ulong, value: c_int) -> c_int {
    // SAFETY: bu istekler tamsayı (ya da hiç) argüman alır.
    unsafe { libc::ioctl(fd.as_raw_fd(), request as _, value) }
}

fn event_bits(fd: &OwnedFd, kind: usize) -> [u8; KEY_MAX / 8 + 1] {
    let mut bits = [0u8; KEY_MAX / 8 + 1];
    let request = ioc(2, b'E', 0x20 + kind as u32, bits.len());
    // SAFETY: EVIOCGBIT, uzunluğu istekte kodlanmış tampona yazar.
    unsafe { libc::ioctl(fd.as_raw_fd(), request as _, bits.as_mut_ptr()) };
    bits
}
fn has_bit(bits: &[u8], n: usize) -> bool {
    bits[n / 8] >> (n % 8) & 1 == 1
}

/// Sanal fare: kaynağın yetenekleri + sıradan klavye tuşları. Düşerken basılı tuşları bırakır.
struct Virtual {
    fd: OwnedFd,
    held: BTreeMap<u16, bool>,
}

impl Virtual {
    fn create(source: &OwnedFd, name: &str) -> Option<Self> {
        let Some(fd) = open("/dev/uinput", libc::O_WRONLY | libc::O_NONBLOCK) else {
            perror("/dev/uinput");
            return None;
        };
        let types = event_bits(source, 0);
        for t in (1..EV_MAX).filter(|t| has_bit(&types, *t)) {
            ioctl_int(&fd, UI_SET_EVBIT, t as c_int);
            let (max, request) = match t as u16 {
                EV_KEY => (KEY_MAX, UI_SET_KEYBIT),
                EV_REL => (REL_MAX, UI_SET_RELBIT),
                EV_MSC => (MSC_MAX, UI_SET_MSCBIT),
                _ => continue,
            };
            let bits = event_bits(source, t);
            for c in (0..max).filter(|c| has_bit(&bits, *c)) {
                ioctl_int(&fd, request, c as c_int);
            }
        }
        ioctl_int(&fd, UI_SET_EVBIT, EV_KEY as c_int);
        for k in 1..249 {
            ioctl_int(&fd, UI_SET_KEYBIT, k);
        }
        // SAFETY: yapı düz veridir; tüm sıfır geçerli bir değerdir.
        let mut setup: libc::uinput_setup = unsafe { std::mem::zeroed() };
        setup.id = libc::input_id { bustype: BUS_VIRTUAL, vendor: 0x248a, product: 0xffff, version: 1 };
        for (d, s) in setup.name.iter_mut().zip(name.bytes()) {
            *d = s as _;
        }
        // SAFETY: setup geçerli bir gösterge.
        let ok = unsafe { libc::ioctl(fd.as_raw_fd(), UI_DEV_SETUP as _, &setup) } >= 0
            && ioctl_int(&fd, UI_DEV_CREATE, 0) >= 0;
        if !ok {
            perror("uinput setup");
            return None;
        }
        Some(Self { fd, held: BTreeMap::new() })
    }

    fn emit(&self, kind: u16, code: u16, value: i32) {
        // SAFETY: input_event düz veridir; tam boyutu yazılır.
        unsafe {
            let mut ev: input_event = std::mem::zeroed();
            ev.type_ = kind;
            ev.code = code;
            ev.value = value;
            let n = libc::write(self.fd.as_raw_fd(), (&raw const ev).cast(), size_of::<input_event>());
            if n < 0 && std::io::Error::last_os_error().raw_os_error() != Some(libc::EAGAIN) {
                perror("uinput write");
            }
        }
    }
    fn key(&mut self, code: u16, down: bool) {
        self.emit(EV_KEY, code, down as i32);
        self.held.insert(code, down);
    }
    fn sync(&self) {
        self.emit(EV_SYN, 0, 0);
    }
    fn release_all(&mut self) {
        for (key, down) in std::mem::take(&mut self.held) {
            if down {
                self.emit(EV_KEY, key, 0);
                self.sync();
            }
        }
    }
}

impl Drop for Virtual {
    fn drop(&mut self) {
        self.release_all();
        ioctl_int(&self.fd, UI_DEV_DESTROY, 0);
    }
}

/// Orta tuş: bırakmadan kısa süre sonra gelen basış ve onun bırakması yok sayılır.
#[derive(Default)]
struct BounceFilter {
    last_up_us: Option<i64>,
    suppressed: bool,
}

impl BounceFilter {
    /// Olay düşürülecekse `true`.
    fn drops(&mut self, value: i32, now_us: i64) -> bool {
        match value {
            1 => {
                self.suppressed = self.last_up_us.is_some_and(|t| now_us - t < MIDDLE_BOUNCE_US);
                self.suppressed
            }
            0 => {
                if std::mem::take(&mut self.suppressed) {
                    return true;
                }
                self.last_up_us = Some(now_us);
                false
            }
            _ => false,
        }
    }
}

struct Args {
    device: String,
    config: String,
    bounce_only: bool,
}

fn parse_args() -> Option<Args> {
    let mut a = Args { device: "Telink MS963WB Mouse".into(), config: config_path(), bounce_only: false };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dev" => a.device = args.next()?,
            "--config" => a.config = args.next()?,
            "--bounce-middle" => a.bounce_only = true,
            _ => return None,
        }
    }
    Some(a)
}

fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn main() -> ExitCode {
    let Some(args) = parse_args() else {
        let me = std::env::args().next().unwrap_or_default();
        eprintln!("kullanım: {me} [--dev ADI] [--config DOSYA] [--bounce-middle]");
        return ExitCode::from(2);
    };
    let virtual_name = if args.bounce_only { "havit-bounce virtual mouse" } else { "havit-hold virtual mouse" };
    // SAFETY: işleyici yalnız atomik bir bayrak yazar. SA_RESTART yok: poll sinyalle kesilir.
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = on_signal as extern "C" fn(c_int) as usize;
        libc::sigaction(libc::SIGINT, &sa, std::ptr::null_mut());
        libc::sigaction(libc::SIGTERM, &sa, std::ptr::null_mut());
    }

    let mut map = HoldMap::new();
    let mut config_time = None;
    let mut source: Option<OwnedFd> = None;
    let mut output: Option<Virtual> = None;
    let mut grabbed = false;
    let mut last_open_error = 0;
    let mut filter = BounceFilter::default();

    while !STOP.load(Ordering::Relaxed) {
        if !args.bounce_only {
            let time = Some(fs::metadata(&args.config).and_then(|m| m.modified()).ok());
            if time != config_time {
                config_time = time;
                if let Some(o) = &mut output {
                    o.release_all();
                }
                map = parse_config(&fs::read(&args.config).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default());
                eprintln!("havit-hold: {} düğme ataması yüklendi", map.len());
            }
            // Yakalama yalnız atama varken yapılır; yoksa fare sistemin denetiminde kalır.
            if map.is_empty() {
                if let Some(s) = source.as_ref().filter(|_| grabbed) {
                    ioctl_int(s, EVIOCGRAB, 0);
                    grabbed = false;
                }
                pause(500);
                continue;
            }
        }

        if source.is_none() {
            let path = find_device(&args.device);
            // O_NONBLOCK: olaylar bitince read() EAGAIN döner; yoksa sonraki olaya kadar kapanmaz.
            source = path.as_deref().and_then(|p| open(p, libc::O_RDONLY | libc::O_NONBLOCK));
            if source.is_none() {
                let text = last_error();
                let code = match &path {
                    Some(_) => std::io::Error::last_os_error().raw_os_error().unwrap_or(0),
                    None => libc::ENODEV,
                };
                if code != last_open_error {
                    last_open_error = code;
                    match path.filter(|_| code != libc::ENODEV) {
                        Some(p) => eprintln!("havit-hold: fare açılamadı ({p}): {text} - udev kuralı kurulu mu?"),
                        None => eprintln!("havit-hold: fare bulunamadı, bekleniyor"),
                    }
                }
                pause(2000);
                continue;
            }
        }
        let Some(input) = &source else { continue };
        if output.is_none() {
            output = Virtual::create(input, virtual_name);
        }
        let Some(out) = &mut output else {
            source = None;
            grabbed = false;
            pause(2000);
            continue;
        };
        if !grabbed {
            if ioctl_int(input, EVIOCGRAB, 1) < 0 {
                perror("EVIOCGRAB");
                source = None;
                pause(2000);
                continue;
            }
            grabbed = true;
        }

        let mut pfd = libc::pollfd { fd: input.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: tek geçerli pollfd.
        if unsafe { libc::poll(&mut pfd, 1, 500) } <= 0 {
            continue;
        }
        let lost = loop {
            // SAFETY: input_event düz veridir; çekirdek tam olay yazar.
            let (n, ev) = unsafe {
                let mut ev: input_event = std::mem::zeroed();
                let n = libc::read(input.as_raw_fd(), (&raw mut ev).cast(), size_of::<input_event>());
                (n, ev)
            };
            if n != size_of::<input_event>() as isize {
                let e = std::io::Error::last_os_error().raw_os_error();
                break n < 0 && e != Some(libc::EAGAIN) && e != Some(libc::EINTR);
            }
            if ev.type_ == EV_KEY {
                if ev.code == BTN_MIDDLE
                    && filter.drops(ev.value, ev.time.tv_sec * 1_000_000 + ev.time.tv_usec)
                {
                    continue;
                }
                if let Some(keys) = map.get(&ev.code) {
                    match ev.value {
                        2 => continue, // tuşun tekrarını sistem üretir
                        1 => keys.iter().for_each(|k| out.key(*k, true)),
                        _ => keys.iter().rev().for_each(|k| out.key(*k, false)),
                    }
                    out.sync();
                    continue;
                }
            }
            out.emit(ev.type_, ev.code, ev.value);
        };
        if lost {
            // Fare çıkarıldı.
            output = None;
            source = None;
            grabbed = false;
        }
    }

    if let Some(o) = &mut output {
        o.release_all();
    }
    if let Some(s) = &source {
        ioctl_int(s, EVIOCGRAB, 0);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_lines() {
        let m = parse_config("[Hold]\n276=125\n275=29,46\nxx=5\n277=\n278=0,9999,30\n0=4\n");
        assert_eq!(m, HoldMap::from([(276, vec![125]), (275, vec![29, 46]), (278, vec![30])]));
        assert!(parse_config("").is_empty());
    }

    #[test]
    fn middle_bounce() {
        let mut f = BounceFilter::default();
        assert!(!f.drops(1, 0));
        assert!(!f.drops(0, 50_000));
        // 20 ms sonra gelen sahte basış ve bırakması düşer
        assert!(f.drops(1, 70_000));
        assert!(f.drops(0, 75_000));
        // Filtre süresi ilk gerçek bırakmadan sayılır: 40 ms sonrası geçer
        assert!(!f.drops(1, 90_000));
        assert!(!f.drops(0, 95_000));
    }
}
