// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QString>
#include <cstdint>
#include <optional>
#include <vector>

namespace ms963wb {

struct KeyCodeEntry {
    uint8_t hidCode;
    uint16_t winVk;
    int qtKey;
    const char* name;
};

class KeyCodes {
public:
    static const std::vector<KeyCodeEntry>& table();
    static std::optional<uint8_t> hidFromWinVk(uint16_t vk);
    static std::optional<uint16_t> winVkFromHid(uint8_t hid);
    static std::optional<uint8_t> hidFromQtKey(int qtKey);
    static std::optional<int> qtKeyFromHid(uint8_t hid);
    static QString nameFromHid(uint8_t hid);
    static bool isValidMacroHidCode(uint8_t hid);
};

}  // namespace ms963wb
