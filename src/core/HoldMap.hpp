// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/Types.hpp"

#include <QString>
#include <cstdint>
#include <optional>
#include <vector>

namespace ms963wb {

// Fare firmware'i tuş/kombinasyon atamalarını tek vuruş (bas+bırak) olarak çalıştırır; düğme
// basılı tutulduğunda tuş basılı kalmaz. Bu yüzden klavye tuşu atanan düğmeler cihaza normal fare
// işleviyle yazılır, atanan tuşlar ise bu haritayla (evdev -> uinput yardımcısı `havit-hold`)
// düğmeyle birlikte basılıp bırakılır.
struct HoldEntry {
    int evdevButton = 0;       // Linux BTN_* kodu (ör. BTN_SIDE = 0x113)
    std::vector<int> keys;     // Linux KEY_* kodları: önce modifier'lar, sonra asıl tuş

    bool operator==(const HoldEntry&) const = default;
};

class HoldMap {
public:
    // USB HID klavye kullanım kimliği -> Linux KEY_* kodu (yoksa nullopt).
    static std::optional<int> linuxKeyFromHid(uint8_t hid);
    // ModifierMask bitlerini Linux KEY_* kodlarına çevirir (Ctrl, Shift, Alt, Win sırasıyla).
    static std::vector<int> linuxKeysFromModifiers(uint8_t mods);
    // UI düğme indeksi (0 Sol,1 Sağ,2 Orta,3 İleri,4 Geri,5 DPI) -> evdev BTN_* kodu; 0 = desteklenmez.
    static int evdevButtonForUiButton(size_t uiIndex);
    // Bağlama klavye kombinasyonu (modifier + tuş) ise döndürür; fare/makro/medya işlevleri nullopt.
    static std::optional<std::pair<uint8_t, uint8_t>> comboOfBinding(const ButtonBinding& binding);

    // Profildeki tutulabilir düğme atamalarından hold girdilerini üretir.
    static std::vector<HoldEntry> fromProfile(const MouseProfile& profile);
    // Cihaza yazılacak profil: hold girdisi olan düğmeler normal fare işleviyle değiştirilir.
    static MouseProfile firmwareProfile(const MouseProfile& profile);

    // `<evdevButton>=<key>,<key>` satırlı basit ayar dosyası (yardımcı Qt'siz okur).
    static bool save(const QString& path, const std::vector<HoldEntry>& entries, QString* error = nullptr);
};

}  // namespace ms963wb
