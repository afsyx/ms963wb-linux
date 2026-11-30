// SPDX-License-Identifier: AGPL-3.0-only
#include "core/MockTransport.hpp"
#include "core/I18n.hpp"
#include "core/Types.hpp"

namespace ms963wb {

std::vector<HidDeviceInfo> MockTransport::enumerate() {
    return devices_;
}

bool MockTransport::open(const QString& path) {
    if (path.isEmpty()) {
        lastError_ = TR(u"Boş cihaz yolu");
        return false;
    }
    open_ = true;
    lastError_.clear();
    return true;
}

bool MockTransport::openFirstSupported() {
    for (const auto& d : devices_) {
        if (d.usagePage == kConfigUsagePage || d.interfaceNumber == 1) {
            return open(d.path);
        }
    }
    lastError_ = QStringLiteral("Sahte cihaz listesinde desteklenen cihaz yok");
    return false;
}

void MockTransport::close() {
    open_ = false;
}

bool MockTransport::isOpen() const {
    return open_;
}

bool MockTransport::sendFeatureReport(const std::vector<uint8_t>& data) {
    if (!open_) {
        lastError_ = TR(u"Cihaz açık değil");
        return false;
    }
    if (failNextWrite_) {
        failNextWrite_ = false;
        lastError_ = QStringLiteral("Simüle edilmiş yazma hatası");
        return false;
    }
    if (data.size() >= 2) {
        lastFeatureCmd_ = data[1];
    }
    packets_.push_back({RecordedPacket::Kind::SetFeature, data});
    return true;
}

bool MockTransport::getFeatureReport(uint8_t reportId, std::vector<uint8_t>& outData, size_t length) {
    if (!open_) {
        lastError_ = TR(u"Cihaz açık değil");
        return false;
    }
    auto qit = featureResponseQueues_.find(lastFeatureCmd_);
    if (qit != featureResponseQueues_.end() && !qit->second.empty()) {
        outData = std::move(qit->second.front());
        qit->second.pop_front();
    } else {
        auto it = featureResponses_.find(lastFeatureCmd_);
        if (it == featureResponses_.end()) {
            lastError_ = QStringLiteral("Tanımlı sahte yanıt yok (cmd=0x%1)")
                             .arg(lastFeatureCmd_, 2, 16, QLatin1Char('0'));
            return false;
        }
        outData = it->second;
    }
    if (outData.size() < length) {
        outData.resize(length, 0);
    }
    outData[0] = reportId;
    packets_.push_back({RecordedPacket::Kind::GetFeature, outData});
    return true;
}

bool MockTransport::sendOutputReport(const std::vector<uint8_t>& data) {
    if (!open_) {
        lastError_ = TR(u"Cihaz açık değil");
        return false;
    }
    if (failNextWrite_) {
        failNextWrite_ = false;
        lastError_ = QStringLiteral("Simüle edilmiş output yazma hatası");
        return false;
    }
    packets_.push_back({RecordedPacket::Kind::SetOutput, data});
    return true;
}

void MockTransport::sleepMs(uint32_t ms) {
    totalSleptMs_ += ms;
}

QString MockTransport::lastError() const {
    return lastError_;
}

void MockTransport::setSimulatedDevices(std::vector<HidDeviceInfo> devices) {
    devices_ = std::move(devices);
}

void MockTransport::setFeatureResponse(uint8_t cmd, std::vector<uint8_t> response) {
    featureResponseQueues_.erase(cmd);
    featureResponses_[cmd] = std::move(response);
}

void MockTransport::enqueueFeatureResponse(uint8_t cmd, std::vector<uint8_t> response) {
    featureResponseQueues_[cmd].push_back(std::move(response));
}

void MockTransport::setFailNextWrite(bool fail) {
    failNextWrite_ = fail;
}

}  // namespace ms963wb
