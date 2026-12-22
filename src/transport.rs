// SPDX-License-Identifier: AGPL-3.0-only
//! Cihaza erişim: hidraw (okuma ve küçük ayarlar), usbfs kontrol aktarımı (tuş haritası/makro) ve testler
//! için sahte taşıyıcı. Yalnız Linux çekirdeğinin arayüzleri kullanılır.
use std::collections::{HashMap, VecDeque};
use std::ffi::CStr;
use std::fs;
use std::os::fd::{AsRawFd, OwnedFd};
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::i18n::{tr, trf};
use crate::protocol::{CONFIG_USAGE_PAGE, PRODUCT_ID_WIRED, PRODUCT_ID_WIRELESS, Transport, VENDOR_ID};

pub const UDEV_INSTALL_CMD: &str = "sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/ && \
sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw";

const CONFIG_INTERFACE: u32 = 1;
const CONTROL_TIMEOUT_MS: u32 = 1500;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub interface: i32,
    pub path: String,
    pub product: String,
    pub serial: String,
    pub accessible: bool,
}

impl DeviceInfo {
    pub fn is_config(&self) -> bool {
        self.usage_page == CONFIG_USAGE_PAGE || self.interface == CONFIG_INTERFACE as i32
    }
}

/// Açılıp kapanabilen taşıyıcı.
pub trait HidTransport: Transport + Send {
    fn open_first(&mut self) -> Result<(), String>;
    fn close(&mut self);
    fn is_open(&self) -> bool;
    /// Çıkış raporlarını kontrol aktarımıyla gönderebilen ayrı yazma oturumu (yoksa `None`).
    fn write_session(&self) -> Option<Box<dyn HidTransport>> {
        None
    }
}

fn supported(vid: u16, pid: u16) -> bool {
    vid == VENDOR_ID && (pid == PRODUCT_ID_WIRED || pid == PRODUCT_ID_WIRELESS)
}

fn errno_text() -> String {
    let code = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
    // SAFETY: strerror her zaman geçerli, NUL ile biten bir metin döndürür.
    unsafe { CStr::from_ptr(libc::strerror(code)) }.to_string_lossy().into_owned()
}

fn accessible(path: &str) -> bool {
    std::ffi::CString::new(path).is_ok_and(|p| {
        // SAFETY: p geçerli bir C metnidir.
        unsafe { libc::access(p.as_ptr(), libc::R_OK | libc::W_OK) == 0 }
    })
}

fn open_rw(path: &str) -> Result<OwnedFd, String> {
    fs::OpenOptions::new().read(true).write(true).open(path).map(OwnedFd::from).map_err(|_| errno_text())
}

fn sorted_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

fn read_trim(path: impl AsRef<Path>) -> String {
    fs::read(path).map(|b| String::from_utf8_lossy(&b).trim().to_owned()).unwrap_or_default()
}

/// HID rapor tanımlayıcısındaki en üst düzey koleksiyonların (Usage Page, Usage) çiftleri.
pub fn top_level_usages(desc: &[u8]) -> Vec<(u16, u16)> {
    let (mut page, mut usage, mut depth) = (0u16, None::<u16>, 0i32);
    let mut out = Vec::new();
    let mut i = 0;
    while i < desc.len() {
        let key = desc[i];
        if key == 0xFE {
            i += 3 + desc.get(i + 1).copied().unwrap_or(0) as usize;
            continue;
        }
        let len = [0usize, 1, 2, 4][(key & 3) as usize];
        let data = desc.get(i + 1..i + 1 + len).unwrap_or(&[]);
        let value = data.iter().rev().fold(0u32, |v, b| v << 8 | *b as u32);
        match key & 0xFC {
            0x04 => page = value as u16,
            0x08 if depth == 0 => {
                usage.get_or_insert(value as u16);
                if len == 4 {
                    page = (value >> 16) as u16;
                }
            }
            0xA0 => {
                if depth == 0 {
                    out.push((page, usage.unwrap_or(0)));
                }
                usage = None;
                depth += 1;
            }
            0xC0 => {
                depth -= 1;
                usage = None;
            }
            _ => {}
        }
        i += 1 + len;
    }
    out
}

/// Desteklenen farenin bütün hidraw arayüzleri (üst düzey koleksiyon başına bir satır). `/dev/hidraw*`
/// izni gerekmez; bilgiler sysfs'ten okunur.
pub fn enumerate_hidraw() -> Vec<DeviceInfo> {
    let root = Path::new("/sys/bus/hid/devices");
    let mut out = Vec::new();
    for entry in sorted_names(root) {
        // "0003:VID:PID.SIRA" (0003 = USB)
        let Some(ids) = entry.strip_prefix("0003:") else { continue };
        let hex = |r| ids.get(r).and_then(|h: &str| u16::from_str_radix(h, 16).ok());
        let (Some(vid), Some(pid)) = (hex(0..4), hex(5..9)) else { continue };
        if !supported(vid, pid) {
            continue;
        }
        let dir = root.join(&entry);
        let mut info = DeviceInfo { vendor_id: vid, product_id: pid, interface: -1, ..Default::default() };
        for line in read_trim(dir.join("uevent")).lines() {
            if let Some(v) = line.strip_prefix("HID_NAME=") {
                info.product = v.trim().to_owned();
            } else if let Some(v) = line.strip_prefix("HID_UNIQ=") {
                info.serial = v.trim().to_owned();
            } else if line.starts_with("HID_PHYS=")
                && let Some((_, n)) = line.split_once("/input")
            {
                info.interface = n.trim().parse().unwrap_or(0);
            }
        }
        if let Ok(real) = fs::canonicalize(&dir)
            && let Some(iface) = real.parent()
        {
            if let Ok(n) = i32::from_str_radix(&read_trim(iface.join("bInterfaceNumber")), 16) {
                info.interface = n;
            }
            let product = iface.parent().map(|usb| read_trim(usb.join("product"))).unwrap_or_default();
            if !product.is_empty() {
                info.product = product;
            }
        }
        if let Some(raw) = sorted_names(&dir.join("hidraw")).first() {
            info.path = format!("/dev/{raw}");
            info.accessible = accessible(&info.path);
        }
        let usages = top_level_usages(&fs::read(dir.join("report_descriptor")).unwrap_or_default());
        if usages.is_empty() {
            out.push(info);
        } else {
            out.extend(usages.into_iter().map(|(usage_page, usage)| DeviceInfo { usage_page, usage, ..info.clone() }));
        }
    }
    out
}

// --- hidraw ---

#[derive(Default)]
pub struct HidrawTransport {
    fd: Option<OwnedFd>,
}

/// `_IOC(READ|WRITE, 'H', nr, len)`
fn hidraw_ioctl(nr: u32, len: usize) -> libc::c_ulong {
    (3u32 << 30 | (len as u32) << 16 | (b'H' as u32) << 8 | nr) as libc::c_ulong
}

impl HidrawTransport {
    fn fd(&self) -> Result<i32, String> {
        self.fd.as_ref().map(AsRawFd::as_raw_fd).ok_or_else(|| tr("Cihaz açık değil").to_owned())
    }
    fn open(&mut self, path: &str) -> Result<(), String> {
        self.close();
        if path.is_empty() {
            return Err(tr("Boş cihaz yolu").to_owned());
        }
        let fd = open_rw(path).map_err(|e| {
            trf("Cihaz açılamadı (%1): %2", &[&path, &format!("Failed to open a device with path '{path}': {e}")])
        })?;
        self.fd = Some(fd);
        Ok(())
    }
}

impl Transport for HidrawTransport {
    fn send_feature(&mut self, report: &[u8]) -> Result<(), String> {
        let fd = self.fd()?;
        let mut buf = report.to_vec();
        // SAFETY: HIDIOCSFEATURE, uzunluğu istekte kodlanmış geçerli bir tampon okur.
        if unsafe { libc::ioctl(fd, hidraw_ioctl(0x06, buf.len()) as _, buf.as_mut_ptr()) } < 0 {
            return Err(trf("hid_send_feature_report hatası: %1", &[&format!("ioctl (SFEATURE): {}", errno_text())]));
        }
        Ok(())
    }
    fn get_feature(&mut self, report_id: u8, len: usize) -> Result<Vec<u8>, String> {
        let fd = self.fd()?;
        let mut buf = vec![0u8; len.max(1)];
        buf[0] = report_id;
        // SAFETY: HIDIOCGFEATURE, uzunluğu istekte kodlanmış geçerli bir tampona yazar.
        let n = unsafe { libc::ioctl(fd, hidraw_ioctl(0x07, buf.len()) as _, buf.as_mut_ptr()) };
        if n < 0 {
            return Err(trf("hid_get_feature_report hatası: %1", &[&format!("ioctl (GFEATURE): {}", errno_text())]));
        }
        buf.truncate(n as usize);
        Ok(buf)
    }
    fn send_output(&mut self, report: &[u8]) -> Result<(), String> {
        let fd = self.fd()?;
        // SAFETY: geçerli tampon ve uzunluk.
        if unsafe { libc::write(fd, report.as_ptr().cast(), report.len()) } < 0 {
            return Err(trf("hid_write hatası: %1", &[&errno_text()]));
        }
        Ok(())
    }
    fn sleep_ms(&mut self, ms: u32) {
        std::thread::sleep(std::time::Duration::from_millis(ms.into()));
    }
}

impl HidTransport for HidrawTransport {
    fn open_first(&mut self) -> Result<(), String> {
        match enumerate_hidraw().into_iter().find(DeviceInfo::is_config) {
            Some(d) if d.accessible => self.open(&d.path),
            Some(d) => Err(trf(
                "Cihaz tespit edildi (%1, %2:%3) ancak %1 için okuma/yazma izni yok. udev kuralını kurun: sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw",
                &[&d.path, &format!("{:04x}", d.vendor_id), &format!("{:04x}", d.product_id)],
            )),
            None => Err(tr("Desteklenen Havit MS963WB cihazı bulunamadı (248a:5b49 / 248a:5b4a)").to_owned()),
        }
    }
    fn close(&mut self) {
        self.fd = None;
    }
    fn is_open(&self) -> bool {
        self.fd.is_some()
    }
    fn write_session(&self) -> Option<Box<dyn HidTransport>> {
        enumerate_usb().iter().any(|d| d.accessible).then(|| Box::new(UsbfsTransport::default()) as _)
    }
}

// --- usbfs ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportType {
    Output = 2,
    Feature = 3,
}

/// USB HID sınıf isteği (SET_REPORT / GET_REPORT).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlRequest {
    pub request_type: u8,
    pub request: u8,
    pub value: u16,
    pub index: u16,
    pub data: Vec<u8>,
}

pub fn set_report(kind: ReportType, data: &[u8], interface: u16) -> Option<ControlRequest> {
    let id = *data.first()?;
    Some(ControlRequest {
        request_type: 0x21,
        request: 0x09,
        value: (kind as u16) << 8 | id as u16,
        index: interface,
        data: data.to_vec(),
    })
}

pub fn get_report(kind: ReportType, id: u8, len: usize, interface: u16) -> Option<ControlRequest> {
    (len > 0).then(|| ControlRequest {
        request_type: 0xA1,
        request: 0x01,
        value: (kind as u16) << 8 | id as u16,
        index: interface,
        data: vec![0; len],
    })
}

pub fn enumerate_usb() -> Vec<DeviceInfo> {
    let root = Path::new("/sys/bus/usb/devices");
    let mut out = Vec::new();
    for entry in sorted_names(root) {
        let dir = root.join(entry);
        let hex = |n: &str| u16::from_str_radix(&read_trim(dir.join(n)), 16).ok();
        let (Some(vid), Some(pid)) = (hex("idVendor"), hex("idProduct")) else { continue };
        if !supported(vid, pid) {
            continue;
        }
        let num = |n: &str| read_trim(dir.join(n)).parse::<u32>().ok();
        let (Some(bus), Some(dev)) = (num("busnum"), num("devnum")) else { continue };
        let path = format!("/dev/bus/usb/{bus:03}/{dev:03}");
        out.push(DeviceInfo {
            vendor_id: vid,
            product_id: pid,
            usage_page: CONFIG_USAGE_PAGE,
            interface: CONFIG_INTERFACE as i32,
            accessible: accessible(&path),
            path,
            product: read_trim(dir.join("product")),
            ..Default::default()
        });
    }
    out
}

// linux/usbdevice_fs.h
#[repr(C)]
struct CtrlTransfer {
    request_type: u8,
    request: u8,
    value: u16,
    index: u16,
    length: u16,
    timeout: u32,
    data: *mut libc::c_void,
}
#[repr(C)]
struct DisconnectClaim {
    interface: u32,
    flags: u32,
    driver: [u8; 256],
}
#[repr(C)]
struct UsbIoctl {
    ifno: i32,
    ioctl_code: i32,
    data: *mut libc::c_void,
}

const fn usb_ioc(dir: u32, nr: u32, size: usize) -> libc::c_ulong {
    (dir << 30 | (size as u32) << 16 | (b'U' as u32) << 8 | nr) as libc::c_ulong
}
const USBDEVFS_CONTROL: libc::c_ulong = usb_ioc(3, 0, size_of::<CtrlTransfer>());
const USBDEVFS_RELEASEINTERFACE: libc::c_ulong = usb_ioc(2, 16, 4);
const USBDEVFS_IOCTL: libc::c_ulong = usb_ioc(3, 18, size_of::<UsbIoctl>());
const USBDEVFS_CONNECT: libc::c_ulong = usb_ioc(0, 23, 0);
const USBDEVFS_DISCONNECT_CLAIM: libc::c_ulong = usb_ioc(2, 27, size_of::<DisconnectClaim>());

/// Yazma oturumu: arayüz 1'i `usbhid`den alır, kapanınca geri verir.
#[derive(Default)]
pub struct UsbfsTransport {
    fd: Option<OwnedFd>,
}

impl UsbfsTransport {
    fn open(&mut self, path: &str) -> Result<(), String> {
        self.close();
        let fd = open_rw(path).map_err(|e| trf("%1 açılamadı: %2", &[&path, &e]))?;
        let mut claim = DisconnectClaim { interface: CONFIG_INTERFACE, flags: 0, driver: [0; 256] };
        // SAFETY: çekirdek yapısıyla aynı düzende, geçerli bir gösterge.
        if unsafe { libc::ioctl(fd.as_raw_fd(), USBDEVFS_DISCONNECT_CLAIM as _, &mut claim) } < 0 {
            return Err(trf("Arayüz %1 alınamadı: %2", &[&CONFIG_INTERFACE, &errno_text()]));
        }
        self.fd = Some(fd);
        Ok(())
    }

    fn control(&mut self, mut req: ControlRequest) -> Result<Vec<u8>, String> {
        let Some(fd) = &self.fd else { return Err(tr("Cihaz açık değil").to_owned()) };
        let mut ct = CtrlTransfer {
            request_type: req.request_type,
            request: req.request,
            value: req.value,
            index: req.index,
            length: req.data.len() as u16,
            timeout: CONTROL_TIMEOUT_MS,
            data: req.data.as_mut_ptr().cast(),
        };
        // SAFETY: ct ve gösterdiği tampon çağrı boyunca geçerlidir.
        let n = unsafe { libc::ioctl(fd.as_raw_fd(), USBDEVFS_CONTROL as _, &mut ct) };
        if n < 0 {
            return Err(trf("USB kontrol aktarımı hatası: %1", &[&errno_text()]));
        }
        req.data.truncate(n as usize);
        Ok(req.data)
    }
}

impl Transport for UsbfsTransport {
    fn send_feature(&mut self, report: &[u8]) -> Result<(), String> {
        let req = set_report(ReportType::Feature, report, CONFIG_INTERFACE as u16);
        self.control(req.ok_or_else(|| tr("Boş rapor").to_owned())?).map(drop)
    }
    fn send_output(&mut self, report: &[u8]) -> Result<(), String> {
        let req = set_report(ReportType::Output, report, CONFIG_INTERFACE as u16);
        self.control(req.ok_or_else(|| tr("Boş rapor").to_owned())?).map(drop)
    }
    fn get_feature(&mut self, report_id: u8, len: usize) -> Result<Vec<u8>, String> {
        let req = get_report(ReportType::Feature, report_id, len, CONFIG_INTERFACE as u16);
        self.control(req.ok_or_else(|| tr("Geçersiz uzunluk").to_owned())?)
    }
    fn sleep_ms(&mut self, ms: u32) {
        std::thread::sleep(std::time::Duration::from_millis(ms.into()));
    }
}

impl HidTransport for UsbfsTransport {
    fn open_first(&mut self) -> Result<(), String> {
        let mut last = None;
        for d in enumerate_usb().iter().filter(|d| d.accessible) {
            match self.open(&d.path) {
                Ok(()) => return Ok(()),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| tr("USB cihaz düğümüne yazma izni yok veya cihaz bulunamadı").to_owned()))
    }
    fn close(&mut self) {
        if let Some(fd) = self.fd.take() {
            let mut interface = CONFIG_INTERFACE;
            let mut connect = UsbIoctl {
                ifno: CONFIG_INTERFACE as i32,
                ioctl_code: USBDEVFS_CONNECT as i32,
                data: std::ptr::null_mut(),
            };
            // SAFETY: çekirdek yapılarıyla aynı düzende, geçerli göstergeler.
            unsafe {
                libc::ioctl(fd.as_raw_fd(), USBDEVFS_RELEASEINTERFACE as _, &mut interface);
                libc::ioctl(fd.as_raw_fd(), USBDEVFS_IOCTL as _, &mut connect);
            }
        }
    }
    fn is_open(&self) -> bool {
        self.fd.is_some()
    }
}

impl Drop for UsbfsTransport {
    fn drop(&mut self) {
        self.close();
    }
}

// --- sahte cihaz (testler) ---

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recorded {
    SetFeature(Vec<u8>),
    GetFeature(Vec<u8>),
    SetOutput(Vec<u8>),
}

#[derive(Default)]
pub struct MockState {
    pub devices: Vec<DeviceInfo>,
    pub packets: Vec<Recorded>,
    pub fail_next_write: bool,
    pub slept_ms: u32,
    responses: HashMap<u8, Vec<u8>>,
    queued: HashMap<u8, VecDeque<Vec<u8>>>,
    last_command: u8,
}

impl MockState {
    pub fn respond(&mut self, response: &[u8]) {
        self.queued.remove(&response[1]);
        self.responses.insert(response[1], response.to_vec());
    }
    pub fn enqueue(&mut self, command: u8, response: &[u8]) {
        self.queued.entry(command).or_default().push_back(response.to_vec());
    }
}

#[derive(Clone, Default)]
pub struct MockTransport {
    pub state: Arc<Mutex<MockState>>,
    open: bool,
}

impl MockTransport {
    fn write(&mut self, packet: Recorded) -> Result<(), String> {
        if !self.open {
            return Err(tr("Cihaz açık değil").to_owned());
        }
        let mut s = self.state.lock().unwrap();
        if std::mem::take(&mut s.fail_next_write) {
            return Err("Simüle edilmiş yazma hatası".to_owned());
        }
        if let Recorded::SetFeature(d) = &packet {
            s.last_command = d[1];
        }
        s.packets.push(packet);
        Ok(())
    }
}

impl Transport for MockTransport {
    fn send_feature(&mut self, report: &[u8]) -> Result<(), String> {
        self.write(Recorded::SetFeature(report.to_vec()))
    }
    fn send_output(&mut self, report: &[u8]) -> Result<(), String> {
        self.write(Recorded::SetOutput(report.to_vec()))
    }
    fn get_feature(&mut self, _report_id: u8, _len: usize) -> Result<Vec<u8>, String> {
        let mut s = self.state.lock().unwrap();
        let cmd = s.last_command;
        let data = match s.queued.get_mut(&cmd).and_then(VecDeque::pop_front) {
            Some(d) => d,
            None => s.responses.get(&cmd).cloned().ok_or(format!("Tanımlı sahte yanıt yok (cmd=0x{cmd:02x})"))?,
        };
        s.packets.push(Recorded::GetFeature(data.clone()));
        Ok(data)
    }
    fn sleep_ms(&mut self, ms: u32) {
        self.state.lock().unwrap().slept_ms += ms;
    }
}

impl HidTransport for MockTransport {
    fn open_first(&mut self) -> Result<(), String> {
        self.open = self.state.lock().unwrap().devices.iter().any(DeviceInfo::is_config);
        if self.open { Ok(()) } else { Err("Sahte cihaz listesinde desteklenen cihaz yok".to_owned()) }
    }
    fn close(&mut self) {
        self.open = false;
    }
    fn is_open(&self) -> bool {
        self.open
    }
}
