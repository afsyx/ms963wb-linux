// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/HidTransport.hpp"

struct hid_device_;
using hid_device = struct hid_device_;

namespace ms963wb {

class HidApiTransport final : public HidTransport {
public:
    HidApiTransport();
    ~HidApiTransport() override;

    HidApiTransport(const HidApiTransport&) = delete;
    HidApiTransport& operator=(const HidApiTransport&) = delete;

    std::vector<HidDeviceInfo> enumerate() override;
    bool open(const QString& path) override;
    bool openFirstSupported() override;
    void close() override;
    bool isOpen() const override;

    bool sendFeatureReport(const std::vector<uint8_t>& data) override;
    bool getFeatureReport(uint8_t reportId, std::vector<uint8_t>& outData, size_t length) override;
    bool sendOutputReport(const std::vector<uint8_t>& data) override;

    QString lastError() const override;

    // Linux usbhid çıkış raporlarını interrupt OUT ile yollar, cihaz bunu kabul etmez; USB kontrol
    // aktarımlı (usbfs) taşıyıcıyı yalnızca /dev/bus/usb düğümüne yazma izni varsa döndürür.
    std::unique_ptr<HidTransport> createWriteSessionTransport() override;

private:
    hid_device* handle_ = nullptr;
    QString lastError_;
};

}  // namespace ms963wb
