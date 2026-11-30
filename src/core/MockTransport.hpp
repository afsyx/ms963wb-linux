// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/HidTransport.hpp"

#include <deque>
#include <map>
#include <vector>

namespace ms963wb {

struct RecordedPacket {
    enum class Kind { SetFeature, GetFeature, SetOutput };
    Kind kind;
    std::vector<uint8_t> data;
};

class MockTransport final : public HidTransport {
public:
    std::vector<HidDeviceInfo> enumerate() override;
    bool open(const QString& path) override;
    bool openFirstSupported() override;
    void close() override;
    bool isOpen() const override;

    bool sendFeatureReport(const std::vector<uint8_t>& data) override;
    bool getFeatureReport(uint8_t reportId, std::vector<uint8_t>& outData, size_t length) override;
    bool sendOutputReport(const std::vector<uint8_t>& data) override;
    void sleepMs(uint32_t ms) override;
    QString lastError() const override;

    void setSimulatedDevices(std::vector<HidDeviceInfo> devices);
    void setFeatureResponse(uint8_t cmd, std::vector<uint8_t> response);
    void enqueueFeatureResponse(uint8_t cmd, std::vector<uint8_t> response);
    void setFailNextWrite(bool fail);

    const std::vector<RecordedPacket>& recordedPackets() const { return packets_; }
    void clearRecordedPackets() { packets_.clear(); }
    uint32_t totalSleptMs() const { return totalSleptMs_; }

private:
    bool open_ = false;
    bool failNextWrite_ = false;
    uint8_t lastFeatureCmd_ = 0;
    uint32_t totalSleptMs_ = 0;
    QString lastError_;
    std::vector<HidDeviceInfo> devices_;
    std::map<uint8_t, std::vector<uint8_t>> featureResponses_;
    std::map<uint8_t, std::deque<std::vector<uint8_t>>> featureResponseQueues_;
    std::vector<RecordedPacket> packets_;
};

}  // namespace ms963wb
