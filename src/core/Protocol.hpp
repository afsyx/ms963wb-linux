// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/HidTransport.hpp"
#include "core/Types.hpp"

#include <QString>
#include <array>
#include <cstdint>
#include <map>
#include <optional>
#include <vector>

namespace ms963wb {

struct PacketStep {
    enum class Type { SetFeature, SetOutput };
    Type type;
    std::vector<uint8_t> payload;
    QString description;
};

class Protocol {
public:
    // DPI conversion: raw == 0 -> disabled (0 DPI); raw >= 1 -> (raw + 2) * 100
    static uint8_t encodeDpi(uint16_t dpi);
    static uint16_t decodeDpi(uint8_t raw);
    // Fareye yazılacak DPI tablosu: kapalı (0) kademeler en yakın açık kademenin değeriyle doldurulur.
    static std::array<uint16_t, kDpiStageCount> deviceDpiTable(const std::array<uint16_t, kDpiStageCount>& dpi);

    // Hardware button slot index mapping (UI 3 <-> HW 4, UI 4 <-> HW 3)
    static size_t hardwareSlotForUiButton(size_t uiIndex);

    // Encode a single button binding to its 32-bit LE firmware code
    static uint32_t encodeButtonCode(const ButtonBinding& binding,
                                     const std::map<uint32_t, uint8_t>& macroIdToSlot);

    // Encode all 6 buttons into the 64-byte KeyMap buffer
    static std::array<uint8_t, kKeyMapSize> encodeKeyMap(
        const MouseProfile& profile,
        const std::map<uint32_t, uint8_t>& macroIdToSlot);

    // Encode a macro into the 288-byte hardware macro buffer
    static std::array<uint8_t, kMacroBufferSize> encodeMacro(
        uint8_t macroSlot,
        const MacroDefinition& macro,
        size_t* outRecordCount = nullptr);

    // Decode a 288-byte hardware macro buffer back into a MacroDefinition (for verification/tests)
    static std::optional<MacroDefinition> decodeMacro(const std::array<uint8_t, kMacroBufferSize>& buf);

    // Individual 8-byte Feature packets
    static std::vector<uint8_t> makeBeginWritePacket();
    static std::vector<uint8_t> makeCommitPacket();
    static std::vector<uint8_t> makePollingRatePacket(PollingRate rate);
    static std::vector<uint8_t> makeLodPacket(uint8_t lod);
    static std::vector<uint8_t> makeActiveDpiStagePacket(uint8_t stage);
    static std::vector<uint8_t> makeLedPacket(LedMode mode);
    static std::vector<uint8_t> makeDpiPacket(const std::array<uint16_t, kDpiStageCount>& dpiValues);
    static std::vector<uint8_t> makeFireSpeedPacket(uint16_t fireSpeedMs);
    static std::vector<uint8_t> makeGetCommandPacket(uint8_t getCmd);

    // Build full deterministic packet sequence for applying a profile (also used by CLI --dump-packets)
    static std::vector<PacketStep> buildApplySequence(
        const MouseProfile& profile,
        const std::vector<MacroDefinition>& macros,
        QString* errorOut = nullptr);

    // Execute full Apply sequence on a transport (includes 0x02 active DPI stage after 0x04)
    static bool applyProfile(HidTransport& transport,
                             const MouseProfile& profile,
                             const std::vector<MacroDefinition>& macros,
                             QString* errorOut = nullptr,
                             bool includeKeyMapAndMacros = true);

    // Read current settings from device (0x80, 0x81, 0x82, 0x83, 0x84, 0x86)
    static bool readDeviceStatus(HidTransport& transport, DeviceStatus& outStatus, QString* errorOut = nullptr);

    // Formatting helper
    static QString formatHex(const std::vector<uint8_t>& data);
};

}  // namespace ms963wb
