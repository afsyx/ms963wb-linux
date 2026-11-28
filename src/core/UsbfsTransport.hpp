// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/HidTransport.hpp"

#include <optional>

namespace ms963wb {

// Linux usbfs tabanlı taşıyıcı: HID raporlarını USB *kontrol aktarımı* (SET_REPORT / GET_REPORT)
// ile gönderir. Linux'un usbhid sürücüsü ise çıkış raporlarını interrupt OUT (EP5) ile gönderir ve cihaz bunu
// kabul etmez (zaman aşımı). Bu sınıf yalnızca yapılandırma arayüzünü (arayüz 1) oturum boyunca
// usbhid'den ayırır, close() ile geri bağlar. /dev/bus/usb/... yazma izni gerekir (udev kuralı).
class UsbfsTransport final : public HidTransport {
public:
    enum class ReportType : uint8_t { Input = 1, Output = 2, Feature = 3 };

    struct ControlRequest {
        uint8_t requestType = 0;
        uint8_t request = 0;
        uint16_t value = 0;
        uint16_t index = 0;
        std::vector<uint8_t> data;  // SET: gönderilecek yük; GET: alma tamponu (sıfırlı)
    };

    // SET_REPORT (bmRequestType 0x21, bRequest 0x09). data[0] = Report ID. Boş veri → nullopt.
    static std::optional<ControlRequest> makeSetReport(ReportType type,
                                                       const std::vector<uint8_t>& data,
                                                       uint16_t interfaceNumber);
    // GET_REPORT (bmRequestType 0xA1, bRequest 0x01). length == 0 → nullopt.
    static std::optional<ControlRequest> makeGetReport(ReportType type,
                                                       uint8_t reportId,
                                                       size_t length,
                                                       uint16_t interfaceNumber);

    UsbfsTransport();
    ~UsbfsTransport() override;

    UsbfsTransport(const UsbfsTransport&) = delete;
    UsbfsTransport& operator=(const UsbfsTransport&) = delete;

    std::vector<HidDeviceInfo> enumerate() override;
    bool open(const QString& path) override;
    bool openFirstSupported() override;
    void close() override;
    bool isOpen() const override;

    bool sendFeatureReport(const std::vector<uint8_t>& data) override;
    bool getFeatureReport(uint8_t reportId, std::vector<uint8_t>& outData, size_t length) override;
    bool sendOutputReport(const std::vector<uint8_t>& data) override;

    QString lastError() const override;

private:
    bool control(ControlRequest& req, std::vector<uint8_t>* received);

    int fd_ = -1;
    QString lastError_;
};

}  // namespace ms963wb
