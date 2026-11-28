// SPDX-License-Identifier: AGPL-3.0-only
#include "core/HoldMap.hpp"

#include "core/Protocol.hpp"

#include <QFile>
#include <QSaveFile>
#include <QTextStream>
#include <map>

namespace ms963wb {

namespace {

// Linux input-event-codes.h değerleri (çekirdek ABI'si, sabit).
constexpr int kKeyLeftCtrl = 29;
constexpr int kKeyLeftShift = 42;
constexpr int kKeyLeftAlt = 56;
constexpr int kKeyLeftMeta = 125;
constexpr int kBtnRight = 0x111;
constexpr int kBtnMiddle = 0x112;
constexpr int kBtnSide = 0x113;   // Geri
constexpr int kBtnExtra = 0x114;  // İleri

const std::map<uint8_t, int>& hidToLinux() {
    static const std::map<uint8_t, int> kMap = {
        {0x04, 30}, {0x05, 48}, {0x06, 46}, {0x07, 32}, {0x08, 18}, {0x09, 33}, {0x0A, 34}, {0x0B, 35},
        {0x0C, 23}, {0x0D, 36}, {0x0E, 37}, {0x0F, 38}, {0x10, 50}, {0x11, 49}, {0x12, 24}, {0x13, 25},
        {0x14, 16}, {0x15, 19}, {0x16, 31}, {0x17, 20}, {0x18, 22}, {0x19, 47}, {0x1A, 17}, {0x1B, 45},
        {0x1C, 21}, {0x1D, 44},                                           // A..Z
        {0x1E, 2},  {0x1F, 3},  {0x20, 4},  {0x21, 5},  {0x22, 6},  {0x23, 7},  {0x24, 8},  {0x25, 9},
        {0x26, 10}, {0x27, 11},                                           // 1..9, 0
        {0x28, 28}, {0x29, 1},  {0x2A, 14}, {0x2B, 15}, {0x2C, 57}, {0x2D, 12}, {0x2E, 13}, {0x2F, 26},
        {0x30, 27}, {0x31, 43}, {0x33, 39}, {0x34, 40}, {0x35, 41}, {0x36, 51}, {0x37, 52}, {0x38, 53},
        {0x39, 58},                                                       // CapsLock
        {0x3A, 59}, {0x3B, 60}, {0x3C, 61}, {0x3D, 62}, {0x3E, 63}, {0x3F, 64}, {0x40, 65}, {0x41, 66},
        {0x42, 67}, {0x43, 68}, {0x44, 87}, {0x45, 88},                   // F1..F12
        {0x46, 99}, {0x47, 70}, {0x48, 119}, {0x49, 110}, {0x4A, 102}, {0x4B, 104}, {0x4C, 111},
        {0x4D, 107}, {0x4E, 109}, {0x4F, 106}, {0x50, 105}, {0x51, 108}, {0x52, 103},
        {0x53, 69}, {0x54, 98}, {0x55, 55}, {0x56, 74}, {0x57, 78}, {0x58, 96},
        {0x59, 79}, {0x5A, 80}, {0x5B, 81}, {0x5C, 75}, {0x5D, 76}, {0x5E, 77}, {0x5F, 71}, {0x60, 72},
        {0x61, 73}, {0x62, 82}, {0x63, 83},                               // Numpad
        {0x65, 127},                                                      // Menu (KEY_COMPOSE)
        {0x68, 183}, {0x69, 184}, {0x6A, 185}, {0x6B, 186}, {0x6C, 187}, {0x6D, 188}, {0x6E, 189},
        {0x6F, 190}, {0x70, 191}, {0x71, 192}, {0x72, 193}, {0x73, 194},  // F13..F24
    };
    return kMap;
}

}  // namespace

std::optional<int> HoldMap::linuxKeyFromHid(uint8_t hid) {
    const auto& m = hidToLinux();
    if (const auto it = m.find(hid); it != m.end()) {
        return it->second;
    }
    return std::nullopt;
}

std::vector<int> HoldMap::linuxKeysFromModifiers(uint8_t mods) {
    std::vector<int> keys;
    if (mods & ModCtrl) keys.push_back(kKeyLeftCtrl);
    if (mods & ModShift) keys.push_back(kKeyLeftShift);
    if (mods & ModAlt) keys.push_back(kKeyLeftAlt);
    if (mods & ModWin) keys.push_back(kKeyLeftMeta);
    return keys;
}

int HoldMap::evdevButtonForUiButton(size_t uiIndex) {
    switch (uiIndex) {
        case 1: return kBtnRight;
        case 2: return kBtnMiddle;
        case 3: return kBtnExtra;  // İleri
        case 4: return kBtnSide;   // Geri
        default: return 0;         // Sol tık firmware'de kalır; DPI düğmesi evdev düğmesi üretmez
    }
}

std::optional<std::pair<uint8_t, uint8_t>> HoldMap::comboOfBinding(const ButtonBinding& binding) {
    // Klavye tipi kodlar (B0 == 0x00): (tuş << 16) | (modifier << 8). Hem serbest kombinasyonlar
    // hem de Kopyala/Yapıştır/Win gibi hazır kısayollar bu biçimdedir.
    const uint32_t code = Protocol::encodeButtonCode(binding, {});
    if ((code & 0xFFu) != 0 || code == 0) {
        return std::nullopt;
    }
    const uint8_t mods = static_cast<uint8_t>((code >> 8) & 0x0Fu);
    const uint8_t key = static_cast<uint8_t>((code >> 16) & 0xFFu);
    if (mods == 0 && key == 0) {
        return std::nullopt;
    }
    return std::make_pair(mods, key);
}

std::vector<HoldEntry> HoldMap::fromProfile(const MouseProfile& profile) {
    std::vector<HoldEntry> entries;
    for (size_t i = 0; i < profile.buttons.size(); ++i) {
        const int btn = evdevButtonForUiButton(i);
        if (btn == 0) continue;
        const auto combo = comboOfBinding(profile.buttons[i]);
        if (!combo) continue;
        HoldEntry e;
        e.evdevButton = btn;
        e.keys = linuxKeysFromModifiers(combo->first);
        if (combo->second != 0) {
            const auto key = linuxKeyFromHid(combo->second);
            if (!key) continue;  // eşlenemeyen tuş: firmware'e bırakılmaz, düğme normal çalışır
            e.keys.push_back(*key);
        }
        if (!e.keys.empty()) {
            entries.push_back(std::move(e));
        }
    }
    return entries;
}

MouseProfile HoldMap::firmwareProfile(const MouseProfile& profile) {
    MouseProfile out = profile;
    for (const HoldEntry& e : fromProfile(profile)) {
        for (size_t i = 0; i < out.buttons.size(); ++i) {
            if (evdevButtonForUiButton(i) != e.evdevButton) continue;
            ButtonBinding plain;
            switch (i) {
                case 1: plain.funcId = ButtonFuncId::RightClick; break;
                case 2: plain.funcId = ButtonFuncId::MiddleClick; break;
                case 3: plain.funcId = ButtonFuncId::Forward; break;
                default: plain.funcId = ButtonFuncId::Backward; break;
            }
            out.buttons[i] = plain;
        }
    }
    return out;
}

bool HoldMap::save(const QString& path, const std::vector<HoldEntry>& entries, QString* error) {
    QSaveFile f(path);
    if (!f.open(QIODevice::WriteOnly | QIODevice::Text)) {
        if (error) *error = f.errorString();
        return false;
    }
    QTextStream out(&f);
    out << "[Hold]\n";
    for (const HoldEntry& e : entries) {
        QStringList keys;
        for (int k : e.keys) keys << QString::number(k);
        out << e.evdevButton << '=' << keys.join(QLatin1Char(',')) << '\n';
    }
    out.flush();
    if (!f.commit()) {
        if (error) *error = f.errorString();
        return false;
    }
    return true;
}

}  // namespace ms963wb
