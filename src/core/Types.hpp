// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QString>
#include <array>
#include <cstdint>
#include <vector>

namespace ms963wb {

inline constexpr uint16_t kVendorId = 0x248a;
inline constexpr uint16_t kProductIdWired = 0x5b49;
inline constexpr uint16_t kProductIdWireless = 0x5b4a;
inline constexpr uint16_t kConfigUsagePage = 0xFF01;
inline constexpr uint16_t kConfigUsage = 0x04;
inline constexpr uint8_t kReportId = 0x07;
inline constexpr size_t kFeatureReportSize = 8;  // Report ID + 7 bytes
inline constexpr size_t kOutputReportSize = 33;  // Report ID + 32 bytes
inline constexpr size_t kKeyMapSize = 64;
inline constexpr size_t kMacroBufferSize = 288;  // 9 * 32 bytes
inline constexpr size_t kMaxHardwareMacroRecords = 71;  // (288 - 4) / 4
inline constexpr size_t kButtonCount = 6;
inline constexpr size_t kDpiStageCount = 6;
inline constexpr size_t kProfileCount = 5;

enum class PollingRate : uint8_t {
    Hz1000 = 0x01,
    Hz500  = 0x02,
    Hz250  = 0x04,
    Hz125  = 0x08,
};

enum class LedMode : uint8_t {
    Neon      = 0x00,
    Breathing = 0x01,
    Flicker   = 0x02,
    FlowWater = 0x03,
    Ambilight = 0x04,
    Off       = 0x05,
};

enum class MacroLoopMode : uint8_t {
    CycleUntilReleased = 0x00,
    RunUntilClick      = 0x01,
    LoopTimes          = 0x02,
};

enum class MacroEventKind : uint8_t {
    KeyDown = 0xC0,
    KeyUp   = 0xE0,
    Delay   = 0xA0,
};

struct MacroEvent {
    MacroEventKind kind = MacroEventKind::Delay;
    uint32_t value = 0;  // HID Usage ID (for KeyDown/KeyUp) or milliseconds (for Delay)

    bool operator==(const MacroEvent&) const = default;
};

struct MacroDefinition {
    uint32_t id = 0;
    QString name;
    MacroLoopMode loopMode = MacroLoopMode::LoopTimes;
    uint16_t loopCount = 1;
    bool ignoreDelay = false;
    std::vector<MacroEvent> events;

    bool operator==(const MacroDefinition&) const = default;
};

enum class ButtonFuncId : uint32_t {
    LeftClick    = 0x01,
    RightClick   = 0x02,
    MiddleClick  = 0x04,
    KeyCombo     = 0x05,
    Macro        = 0x06,
    Forward      = 0x08,
    ScrollUp     = 0x0B,
    Backward     = 0x10,
    Disable      = 0x13,
    ScrollDown   = 0x16,
    MediaPlay    = 0x20,
    MediaStop    = 0x21,
    MediaPrev    = 0x22,
    MediaNext    = 0x23,
    VolumeUp     = 0x25,
    VolumeDown   = 0x26,
    VolumeMute   = 0x27,
    MediaPlayer  = 0x28,
    Cut          = 0x40,
    Copy         = 0x41,
    Paste        = 0x42,
    Undo         = 0x43,
    SelectAll    = 0x44,
    Find         = 0x45,
    NewDoc       = 0x46,
    Print        = 0x47,
    Save         = 0x48,
    CloseWindow  = 0x51,
    LockPc       = 0x52,
    RunDialog    = 0x54,
    ShowDesktop  = 0x55,
    WinKey       = 0x7A,
    MinimizeAll  = 0x7B,
    AltTab       = 0x7C,
    WinSearch    = 0x7D,
    ZoomIn       = 0x7E,
    ZoomOut      = 0x7F,
    DpiDown      = 0x8A,
    DpiCycle     = 0x8B,
    DpiUp        = 0x8D,
    Fire         = 0x8F,
};

enum ModifierMask : uint8_t {
    ModNone  = 0x00,
    ModCtrl  = 0x01,
    ModShift = 0x02,
    ModAlt   = 0x04,
    ModWin   = 0x08,
};

struct ButtonBinding {
    ButtonFuncId funcId = ButtonFuncId::LeftClick;
    uint32_t macroId = 0;         // Used when funcId == Macro
    uint8_t comboModifiers = 0;   // Used when funcId == KeyCombo (ModifierMask)
    uint8_t comboHidKey = 0;      // Used when funcId == KeyCombo (USB HID Usage ID)
    uint32_t customCode = 0;      // Used when funcId == Disable (0x00000000)

    bool operator==(const ButtonBinding&) const = default;
};

struct MouseProfile {
    QString name;
    std::array<ButtonBinding, kButtonCount> buttons{};
    std::array<uint16_t, kDpiStageCount> dpiValues{800, 1600, 2400, 3200, 4800, 8000};
    uint8_t activeDpiStage = 0;  // 0..5 (Kırmızı, Yeşil, Mavi, Pembe, Sarı, Turkuaz)
    PollingRate pollingRate = PollingRate::Hz500;
    uint8_t lod = 2;             // 0..3
    uint16_t fireSpeedMs = 40;   // 10..300 ms (10 ms steps)
    LedMode ledMode = LedMode::Neon;

    bool operator==(const MouseProfile&) const = default;
};

struct DeviceStatus {
    uint32_t firmwareVersion = 0;
    PollingRate pollingRate = PollingRate::Hz500;
    uint8_t lod = 2;
    uint8_t activeDpiStage = 0;  // 0..5 (0x82 GET)
    LedMode ledMode = LedMode::Neon;
    uint16_t fireSpeedMs = 40;
    std::array<uint16_t, kDpiStageCount> dpiValues{};

    bool operator==(const DeviceStatus&) const = default;
};

struct ValidationResult {
    bool ok = true;
    QString error;
};

}  // namespace ms963wb
