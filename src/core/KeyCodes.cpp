// SPDX-License-Identifier: AGPL-3.0-only
#include "core/KeyCodes.hpp"

#include <QtCore/Qt>
#include <algorithm>

namespace ms963wb {

namespace {

std::vector<KeyCodeEntry> buildTable() {
    std::vector<KeyCodeEntry> t;
    t.reserve(128);
    auto add = [&t](uint8_t hid, uint16_t vk, int qt, const char* name) {
        t.push_back(KeyCodeEntry{hid, vk, qt, name});
    };

    // 0x04..0x1D: A..Z (VK = ASCII uppercase, Qt::Key_A.. = ASCII)
    static const char* const letters[26] = {"A", "B", "C", "D", "E", "F", "G", "H", "I",
                                            "J", "K", "L", "M", "N", "O", "P", "Q", "R",
                                            "S", "T", "U", "V", "W", "X", "Y", "Z"};
    for (int i = 0; i < 26; ++i) {
        add(static_cast<uint8_t>(0x04 + i), static_cast<uint16_t>('A' + i),
            static_cast<int>(Qt::Key_A) + i, letters[i]);
    }

    // 0x1E..0x26: 1..9, 0x27: 0
    static const char* const digits[10] = {"1", "2", "3", "4", "5", "6", "7", "8", "9", "0"};
    for (int i = 0; i < 10; ++i) {
        const int n = (i + 1) % 10;  // rakam değeri
        add(static_cast<uint8_t>(0x1E + i), static_cast<uint16_t>('0' + n),
            static_cast<int>(Qt::Key_0) + n, digits[i]);
    }

    add(0x28, 0x0D, Qt::Key_Return, "Enter");
    add(0x29, 0x1B, Qt::Key_Escape, "Esc");
    add(0x2A, 0x08, Qt::Key_Backspace, "Backspace");
    add(0x2B, 0x09, Qt::Key_Tab, "Tab");
    add(0x2C, 0x20, Qt::Key_Space, "Space");
    add(0x2D, 0xBD, Qt::Key_Minus, "-");
    add(0x2E, 0xBB, Qt::Key_Equal, "=");
    add(0x2F, 0xDB, Qt::Key_BracketLeft, "[");
    add(0x30, 0xDD, Qt::Key_BracketRight, "]");
    add(0x31, 0xDC, Qt::Key_Backslash, "\\");
    add(0x33, 0xBA, Qt::Key_Semicolon, ";");
    add(0x34, 0xDE, Qt::Key_Apostrophe, "'");
    add(0x35, 0xC0, Qt::Key_QuoteLeft, "`");
    add(0x36, 0xBC, Qt::Key_Comma, ",");
    add(0x37, 0xBE, Qt::Key_Period, ".");
    add(0x38, 0xBF, Qt::Key_Slash, "/");
    add(0x39, 0x14, Qt::Key_CapsLock, "CapsLock");

    static const char* const fkeys[12] = {"F1", "F2", "F3", "F4",  "F5",  "F6",
                                          "F7", "F8", "F9", "F10", "F11", "F12"};
    for (int i = 0; i < 12; ++i) {
        add(static_cast<uint8_t>(0x3A + i), static_cast<uint16_t>(0x70 + i),
            static_cast<int>(Qt::Key_F1) + i, fkeys[i]);
    }

    add(0x46, 0x2C, Qt::Key_Print, "PrintScreen");
    add(0x47, 0x91, Qt::Key_ScrollLock, "ScrollLock");
    add(0x48, 0x13, Qt::Key_Pause, "Pause");
    add(0x49, 0x2D, Qt::Key_Insert, "Insert");
    add(0x4A, 0x24, Qt::Key_Home, "Home");
    add(0x4B, 0x21, Qt::Key_PageUp, "PageUp");
    add(0x4C, 0x2E, Qt::Key_Delete, "Delete");
    add(0x4D, 0x23, Qt::Key_End, "End");
    add(0x4E, 0x22, Qt::Key_PageDown, "PageDown");
    add(0x4F, 0x27, Qt::Key_Right, "Right");
    add(0x50, 0x25, Qt::Key_Left, "Left");
    add(0x51, 0x28, Qt::Key_Down, "Down");
    add(0x52, 0x26, Qt::Key_Up, "Up");
    add(0x53, 0x90, Qt::Key_NumLock, "NumLock");
    add(0x54, 0x6F, Qt::Key_Slash, "Num/");
    add(0x55, 0x6A, Qt::Key_Asterisk, "Num*");
    add(0x56, 0x6D, Qt::Key_Minus, "Num-");
    add(0x57, 0x6B, Qt::Key_Plus, "Num+");
    add(0x58, 0x0D, Qt::Key_Enter, "NumEnter");

    static const char* const numpad[9] = {"Num1", "Num2", "Num3", "Num4", "Num5",
                                          "Num6", "Num7", "Num8", "Num9"};
    for (int i = 0; i < 9; ++i) {
        add(static_cast<uint8_t>(0x59 + i), static_cast<uint16_t>(0x61 + i),
            static_cast<int>(Qt::Key_1) + i, numpad[i]);
    }
    add(0x62, 0x60, Qt::Key_0, "Num0");
    add(0x63, 0x6E, Qt::Key_Period, "Num.");
    add(0x65, 0x5D, Qt::Key_Menu, "Menu");

    static const char* const fhigh[12] = {"F13", "F14", "F15", "F16", "F17", "F18",
                                          "F19", "F20", "F21", "F22", "F23", "F24"};
    for (int i = 0; i < 12; ++i) {
        add(static_cast<uint8_t>(0x68 + i), static_cast<uint16_t>(0x7C + i),
            static_cast<int>(Qt::Key_F13) + i, fhigh[i]);
    }

    add(0xE0, 0xA2, Qt::Key_Control, "LeftCtrl");
    add(0xE1, 0xA0, Qt::Key_Shift, "LeftShift");
    add(0xE2, 0xA4, Qt::Key_Alt, "LeftAlt");
    add(0xE3, 0x5B, Qt::Key_Meta, "LeftWin");
    add(0xE4, 0xA3, Qt::Key_Control, "RightCtrl");
    add(0xE5, 0xA1, Qt::Key_Shift, "RightShift");
    add(0xE6, 0xA5, Qt::Key_AltGr, "RightAlt");
    add(0xE7, 0x5C, Qt::Key_Super_R, "RightWin");

    add(0xF0, 0x01, 0, "MouseLeft");
    add(0xF1, 0x02, 0, "MouseRight");
    add(0xF2, 0x04, 0, "MouseMiddle");
    return t;
}

}  // namespace

const std::vector<KeyCodeEntry>& KeyCodes::table() {
    static const std::vector<KeyCodeEntry> kTable = buildTable();
    return kTable;
}

std::optional<uint8_t> KeyCodes::hidFromWinVk(uint16_t vk) {
    for (const auto& e : table()) {
        if (e.winVk == vk) return e.hidCode;
    }
    return std::nullopt;
}

std::optional<uint16_t> KeyCodes::winVkFromHid(uint8_t hid) {
    for (const auto& e : table()) {
        if (e.hidCode == hid) return e.winVk;
    }
    return std::nullopt;
}

std::optional<uint8_t> KeyCodes::hidFromQtKey(int qtKey) {
    if (qtKey == 0) return std::nullopt;
    for (const auto& e : table()) {
        if (e.qtKey == qtKey) return e.hidCode;
    }
    return std::nullopt;
}

std::optional<int> KeyCodes::qtKeyFromHid(uint8_t hid) {
    for (const auto& e : table()) {
        if (e.hidCode == hid) {
            if (e.qtKey == 0) return std::nullopt;
            return e.qtKey;
        }
    }
    return std::nullopt;
}

QString KeyCodes::nameFromHid(uint8_t hid) {
    for (const auto& e : table()) {
        if (e.hidCode == hid) return QString::fromLatin1(e.name);
    }
    return QStringLiteral("HID_0X") + QStringLiteral("%1").arg(hid, 2, 16, QLatin1Char('0')).toUpper();
}

bool KeyCodes::isValidMacroHidCode(uint8_t hid) {
    const auto& t = table();
    return std::any_of(t.begin(), t.end(), [hid](const KeyCodeEntry& e) { return e.hidCode == hid; });
}

}  // namespace ms963wb
