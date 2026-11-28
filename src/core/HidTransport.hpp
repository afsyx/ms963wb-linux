// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QString>
#include <cstdint>
#include <memory>
#include <vector>

namespace ms963wb {

struct HidDeviceInfo {
    uint16_t vendorId = 0;
    uint16_t productId = 0;
    uint16_t usagePage = 0;
    uint16_t usage = 0;
    int interfaceNumber = -1;
    QString path;
    QString productName;
    QString serialNumber;
    bool accessible = false;
};

class HidTransport {
public:
    virtual ~HidTransport() = default;

    virtual std::vector<HidDeviceInfo> enumerate() = 0;
    virtual bool open(const QString& path) = 0;
    virtual bool openFirstSupported() = 0;
    virtual void close() = 0;
    virtual bool isOpen() const = 0;

    virtual bool sendFeatureReport(const std::vector<uint8_t>& data) = 0;
    virtual bool getFeatureReport(uint8_t reportId, std::vector<uint8_t>& outData, size_t length) = 0;
    virtual bool sendOutputReport(const std::vector<uint8_t>& data) = 0;

    virtual void sleepMs(uint32_t ms);
    virtual QString lastError() const = 0;

    // Tuş haritası/makro (çıkış raporu) yazımı için alternatif taşıyıcı. Çıkış raporlarının
    // kontrol aktarımıyla gönderilmesi gereken donanımda döner; yoksa nullptr (varsayılan).
    virtual std::unique_ptr<HidTransport> createWriteSessionTransport();
};

}  // namespace ms963wb
