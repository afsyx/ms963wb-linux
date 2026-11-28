// SPDX-License-Identifier: AGPL-3.0-only
#include "core/UsbfsTransport.hpp"
#include "core/I18n.hpp"
#include "core/Types.hpp"

#include <QDir>
#include <QFile>

#include <cerrno>
#include <cstring>
#include <fcntl.h>
#include <linux/usbdevice_fs.h>
#include <sys/ioctl.h>
#include <unistd.h>

namespace ms963wb {

namespace {

constexpr unsigned kConfigInterface = 1;  // Yapılandırma (Usage Page 0xFF01) arayüzü
constexpr unsigned kControlTimeoutMs = 1500;

QString readSysfs(const QString& path) {
    QFile f(path);
    if (!f.open(QIODevice::ReadOnly)) {
        return {};
    }
    return QString::fromUtf8(f.readAll()).trimmed();
}

bool isSupportedPid(uint16_t pid) {
    return pid == kProductIdWired || pid == kProductIdWireless;
}

}  // namespace

std::optional<UsbfsTransport::ControlRequest> UsbfsTransport::makeSetReport(
    ReportType type, const std::vector<uint8_t>& data, uint16_t interfaceNumber) {
    if (data.empty()) {
        return std::nullopt;
    }
    ControlRequest r;
    r.requestType = 0x21;  // Host→Device, Class, Interface
    r.request = 0x09;      // SET_REPORT
    r.value = static_cast<uint16_t>((static_cast<uint16_t>(type) << 8) | data[0]);
    r.index = interfaceNumber;
    r.data = data;
    return r;
}

std::optional<UsbfsTransport::ControlRequest> UsbfsTransport::makeGetReport(
    ReportType type, uint8_t reportId, size_t length, uint16_t interfaceNumber) {
    if (length == 0) {
        return std::nullopt;
    }
    ControlRequest r;
    r.requestType = 0xA1;  // Device→Host, Class, Interface
    r.request = 0x01;      // GET_REPORT
    r.value = static_cast<uint16_t>((static_cast<uint16_t>(type) << 8) | reportId);
    r.index = interfaceNumber;
    r.data.assign(length, 0);
    return r;
}

UsbfsTransport::UsbfsTransport() = default;

UsbfsTransport::~UsbfsTransport() {
    close();
}

std::vector<HidDeviceInfo> UsbfsTransport::enumerate() {
    std::vector<HidDeviceInfo> out;
    const QDir usbDir(QStringLiteral("/sys/bus/usb/devices"));
    const QStringList entries = usbDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot, QDir::Name);
    for (const QString& entry : entries) {
        const QString dir = usbDir.filePath(entry);
        bool okV = false;
        bool okP = false;
        const uint16_t vid = readSysfs(dir + QStringLiteral("/idVendor")).toUShort(&okV, 16);
        const uint16_t pid = readSysfs(dir + QStringLiteral("/idProduct")).toUShort(&okP, 16);
        if (!okV || !okP || vid != kVendorId || !isSupportedPid(pid)) {
            continue;
        }
        bool okB = false;
        bool okD = false;
        const int bus = readSysfs(dir + QStringLiteral("/busnum")).toInt(&okB);
        const int dev = readSysfs(dir + QStringLiteral("/devnum")).toInt(&okD);
        if (!okB || !okD) {
            continue;
        }
        HidDeviceInfo info;
        info.vendorId = vid;
        info.productId = pid;
        info.usagePage = kConfigUsagePage;
        info.interfaceNumber = static_cast<int>(kConfigInterface);
        info.path = QStringLiteral("/dev/bus/usb/%1/%2")
                        .arg(bus, 3, 10, QLatin1Char('0'))
                        .arg(dev, 3, 10, QLatin1Char('0'));
        info.productName = readSysfs(dir + QStringLiteral("/product"));
        info.accessible = ::access(info.path.toLocal8Bit().constData(), R_OK | W_OK) == 0;
        out.push_back(info);
    }
    return out;
}

bool UsbfsTransport::open(const QString& path) {
    close();
    const int fd = ::open(path.toLocal8Bit().constData(), O_RDWR | O_CLOEXEC);
    if (fd < 0) {
        lastError_ = TR(u"%1 açılamadı: %2").arg(path, QString::fromLocal8Bit(std::strerror(errno)));
        return false;
    }
    usbdevfs_disconnect_claim dc;
    std::memset(&dc, 0, sizeof(dc));
    dc.interface = kConfigInterface;
    dc.flags = 0;  // Bağlı sürücü (usbhid) ne olursa olsun ayır ve arayüzü al
    if (::ioctl(fd, USBDEVFS_DISCONNECT_CLAIM, &dc) < 0) {
        lastError_ = TR(u"Arayüz %1 alınamadı: %2")
                         .arg(kConfigInterface)
                         .arg(QString::fromLocal8Bit(std::strerror(errno)));
        ::close(fd);
        return false;
    }
    fd_ = fd;
    return true;
}

bool UsbfsTransport::openFirstSupported() {
    lastError_.clear();
    for (const auto& d : enumerate()) {
        if (d.accessible && open(d.path)) {
            return true;
        }
    }
    if (lastError_.isEmpty()) {
        lastError_ = TR(u"USB cihaz düğümüne yazma izni yok veya cihaz bulunamadı");
    }
    return false;
}

void UsbfsTransport::close() {
    if (fd_ < 0) {
        return;
    }
    unsigned ifnum = kConfigInterface;
    ::ioctl(fd_, USBDEVFS_RELEASEINTERFACE, &ifnum);
    // usbhid'i geri bağla (libusb attach_kernel_driver ile aynı)
    usbdevfs_ioctl ioc;
    std::memset(&ioc, 0, sizeof(ioc));
    ioc.ifno = static_cast<int>(kConfigInterface);
    ioc.ioctl_code = USBDEVFS_CONNECT;
    ioc.data = nullptr;
    ::ioctl(fd_, USBDEVFS_IOCTL, &ioc);
    ::close(fd_);
    fd_ = -1;
}

bool UsbfsTransport::isOpen() const {
    return fd_ >= 0;
}

bool UsbfsTransport::control(ControlRequest& req, std::vector<uint8_t>* received) {
    if (fd_ < 0) {
        lastError_ = TR(u"Cihaz açık değil");
        return false;
    }
    usbdevfs_ctrltransfer ct;
    std::memset(&ct, 0, sizeof(ct));
    ct.bRequestType = req.requestType;
    ct.bRequest = req.request;
    ct.wValue = req.value;
    ct.wIndex = req.index;
    ct.wLength = static_cast<uint16_t>(req.data.size());
    ct.timeout = kControlTimeoutMs;
    ct.data = req.data.data();
    const int res = ::ioctl(fd_, USBDEVFS_CONTROL, &ct);
    if (res < 0) {
        lastError_ = TR(u"USB kontrol aktarımı hatası: %1").arg(QString::fromLocal8Bit(std::strerror(errno)));
        return false;
    }
    if (received) {
        req.data.resize(static_cast<size_t>(res));
        *received = req.data;
    }
    return true;
}

bool UsbfsTransport::sendFeatureReport(const std::vector<uint8_t>& data) {
    auto req = makeSetReport(ReportType::Feature, data, kConfigInterface);
    if (!req) {
        lastError_ = TR(u"Boş rapor");
        return false;
    }
    return control(*req, nullptr);
}

bool UsbfsTransport::getFeatureReport(uint8_t reportId, std::vector<uint8_t>& outData, size_t length) {
    auto req = makeGetReport(ReportType::Feature, reportId, length, kConfigInterface);
    if (!req) {
        lastError_ = TR(u"Geçersiz uzunluk");
        return false;
    }
    return control(*req, &outData);
}

bool UsbfsTransport::sendOutputReport(const std::vector<uint8_t>& data) {
    auto req = makeSetReport(ReportType::Output, data, kConfigInterface);
    if (!req) {
        lastError_ = TR(u"Boş rapor");
        return false;
    }
    return control(*req, nullptr);
}

QString UsbfsTransport::lastError() const {
    return lastError_;
}

}  // namespace ms963wb
