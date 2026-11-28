// SPDX-License-Identifier: AGPL-3.0-only
#include "core/HidApiTransport.hpp"
#include "core/I18n.hpp"
#include "core/Types.hpp"
#include "core/UsbfsTransport.hpp"

#include <QDir>
#include <QFile>
#include <QRegularExpression>
#include <hidapi/hidapi.h>
#include <unistd.h>

namespace ms963wb {

namespace {

bool isSupportedPid(uint16_t pid) {
    return pid == kProductIdWired || pid == kProductIdWireless;
}

bool descriptorHasConfigUsage(const QByteArray& desc) {
    // Matches Usage Page 0xFF01 (0x06, 0x01, 0xFF) and Report ID 0x07 (0x85, 0x07)
    const QByteArray usagePageFF01("\x06\x01\xff", 3);
    const QByteArray reportId07("\x85\x07", 2);
    return desc.contains(usagePageFF01) && desc.contains(reportId07);
}

QString hidErrorToQString(hid_device* dev) {
    const wchar_t* err = hid_error(dev);
    if (!err) {
        return TR(u"Bilinmeyen HID hatası");
    }
    return QString::fromWCharArray(err);
}

std::vector<HidDeviceInfo> enumerateFromSysfs() {
    std::vector<HidDeviceInfo> out;
    QDir hidDir(QStringLiteral("/sys/bus/hid/devices"));
    if (!hidDir.exists()) {
        return out;
    }

    const QRegularExpression re(QStringLiteral("^0003:([0-9A-Fa-f]{4}):([0-9A-Fa-f]{4})\\."));
    const QStringList entries = hidDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot, QDir::Name);
    for (const QString& entry : entries) {
        const auto m = re.match(entry);
        if (!m.hasMatch()) {
            continue;
        }
        bool okV = false;
        bool okP = false;
        const uint16_t vid = m.captured(1).toUShort(&okV, 16);
        const uint16_t pid = m.captured(2).toUShort(&okP, 16);
        if (!okV || !okP || vid != kVendorId || !isSupportedPid(pid)) {
            continue;
        }

        const QString devDir = hidDir.filePath(entry);
        HidDeviceInfo info;
        info.vendorId = vid;
        info.productId = pid;

        QFile uevent(devDir + QStringLiteral("/uevent"));
        if (uevent.open(QIODevice::ReadOnly)) {
            const QString content = QString::fromUtf8(uevent.readAll());
            for (const QString& line : content.split(QLatin1Char('\n'))) {
                if (line.startsWith(QStringLiteral("HID_NAME="))) {
                    info.productName = line.mid(9).trimmed();
                } else if (line.startsWith(QStringLiteral("HID_UNIQ="))) {
                    info.serialNumber = line.mid(9).trimmed();
                } else if (line.startsWith(QStringLiteral("HID_PHYS="))) {
                    const int idx = line.indexOf(QStringLiteral("/input"));
                    if (idx >= 0) {
                        info.interfaceNumber = line.mid(idx + 6).trimmed().toInt();
                    }
                }
            }
        }

        QFile rdesc(devDir + QStringLiteral("/report_descriptor"));
        if (rdesc.open(QIODevice::ReadOnly)) {
            const QByteArray desc = rdesc.readAll();
            if (descriptorHasConfigUsage(desc)) {
                info.usagePage = kConfigUsagePage;
                info.usage = kConfigUsage;
            }
        }

        QDir hidrawDir(devDir + QStringLiteral("/hidraw"));
        const QStringList hidraws = hidrawDir.entryList(QDir::Dirs | QDir::NoDotAndDotDot, QDir::Name);
        if (!hidraws.isEmpty()) {
            info.path = QStringLiteral("/dev/") + hidraws.first();
            info.accessible = (::access(info.path.toLocal8Bit().constData(), R_OK | W_OK) == 0);
        }

        out.push_back(info);
    }
    return out;
}

}  // namespace

HidApiTransport::HidApiTransport() {
    hid_init();
}

HidApiTransport::~HidApiTransport() {
    close();
    hid_exit();
}

std::vector<HidDeviceInfo> HidApiTransport::enumerate() {
    std::vector<HidDeviceInfo> result;

    hid_device_info* devs = hid_enumerate(kVendorId, 0);
    for (hid_device_info* cur = devs; cur != nullptr; cur = cur->next) {
        if (!isSupportedPid(cur->product_id)) {
            continue;
        }
        HidDeviceInfo info;
        info.vendorId = cur->vendor_id;
        info.productId = cur->product_id;
        info.usagePage = cur->usage_page;
        info.usage = cur->usage;
        info.interfaceNumber = cur->interface_number;
        if (cur->path) {
            info.path = QString::fromLocal8Bit(cur->path);
            info.accessible = (::access(cur->path, R_OK | W_OK) == 0);
        }
        if (cur->product_string) {
            info.productName = QString::fromWCharArray(cur->product_string);
        }
        if (cur->serial_number) {
            info.serialNumber = QString::fromWCharArray(cur->serial_number);
        }
        result.push_back(info);
    }
    if (devs) {
        hid_free_enumeration(devs);
    }

    // Merge sysfs information (usage_page from report_descriptor is readable even without /dev/hidraw permissions)
    const auto sysfsDevs = enumerateFromSysfs();
    for (const auto& s : sysfsDevs) {
        bool merged = false;
        for (auto& r : result) {
            if (!s.path.isEmpty() && r.path == s.path) {
                if (r.usagePage == 0 && s.usagePage != 0) {
                    r.usagePage = s.usagePage;
                    r.usage = s.usage;
                }
                if (r.productName.isEmpty()) {
                    r.productName = s.productName;
                }
                if (r.serialNumber.isEmpty()) {
                    r.serialNumber = s.serialNumber;
                }
                if (r.interfaceNumber < 0) {
                    r.interfaceNumber = s.interfaceNumber;
                }
                merged = true;
                break;
            }
        }
        if (!merged) {
            result.push_back(s);
        }
    }

    return result;
}

bool HidApiTransport::open(const QString& path) {
    close();
    if (path.isEmpty()) {
        lastError_ = TR(u"Boş cihaz yolu");
        return false;
    }
    handle_ = hid_open_path(path.toLocal8Bit().constData());
    if (!handle_) {
        lastError_ = TR(u"Cihaz açılamadı (%1): %2").arg(path, hidErrorToQString(nullptr));
        return false;
    }
    lastError_.clear();
    return true;
}

bool HidApiTransport::openFirstSupported() {
    const auto devs = enumerate();
    for (const auto& d : devs) {
        if (d.usagePage == kConfigUsagePage || d.interfaceNumber == 1) {
            if (!d.accessible) {
                lastError_ = TR(u"Cihaz tespit edildi (%1, %2:%3) ancak %1 için okuma/yazma izni yok. "
                    u"udev kuralını kurun: sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/ && "
                    u"sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw")
                                 .arg(d.path)
                                 .arg(d.vendorId, 4, 16, QLatin1Char('0'))
                                 .arg(d.productId, 4, 16, QLatin1Char('0'));
                return false;
            }
            return open(d.path);
        }
    }
    lastError_ = TR(u"Desteklenen Havit MS963WB cihazı bulunamadı (248a:5b49 / 248a:5b4a)");
    return false;
}

void HidApiTransport::close() {
    if (handle_) {
        hid_close(handle_);
        handle_ = nullptr;
    }
}

bool HidApiTransport::isOpen() const {
    return handle_ != nullptr;
}

bool HidApiTransport::sendFeatureReport(const std::vector<uint8_t>& data) {
    if (!handle_) {
        lastError_ = TR(u"Cihaz açık değil");
        return false;
    }
    const int res = hid_send_feature_report(handle_, data.data(), data.size());
    if (res < 0) {
        lastError_ = TR(u"hid_send_feature_report hatası: %1").arg(hidErrorToQString(handle_));
        return false;
    }
    return true;
}

bool HidApiTransport::getFeatureReport(uint8_t reportId, std::vector<uint8_t>& outData, size_t length) {
    if (!handle_) {
        lastError_ = TR(u"Cihaz açık değil");
        return false;
    }
    outData.assign(length, 0);
    outData[0] = reportId;
    const int res = hid_get_feature_report(handle_, outData.data(), outData.size());
    if (res < 0) {
        lastError_ = TR(u"hid_get_feature_report hatası: %1").arg(hidErrorToQString(handle_));
        return false;
    }
    outData.resize(static_cast<size_t>(res));
    return true;
}

bool HidApiTransport::sendOutputReport(const std::vector<uint8_t>& data) {
    if (!handle_) {
        lastError_ = TR(u"Cihaz açık değil");
        return false;
    }
    const int res = hid_write(handle_, data.data(), data.size());
    if (res < 0) {
        lastError_ = TR(u"hid_write hatası: %1").arg(hidErrorToQString(handle_));
        return false;
    }
    return true;
}

QString HidApiTransport::lastError() const {
    return lastError_;
}

std::unique_ptr<HidTransport> HidApiTransport::createWriteSessionTransport() {
    auto usb = std::make_unique<UsbfsTransport>();
    for (const auto& d : usb->enumerate()) {
        if (d.accessible) {
            return usb;
        }
    }
    return nullptr;
}

}  // namespace ms963wb
