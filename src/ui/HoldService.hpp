// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/HoldMap.hpp"

#include <QString>
#include <vector>

namespace ms963wb {

// Klavye tuşu atanan düğmelerin gerçek "basılı tutma" davranışı için arka plan yardımcısını
// (`havit-hold`) yönetir: ayar dosyasını yazar, yardımcıyı kullanıcı dizinine kurar ve oturum
// boyunca/oturum açılışında çalışması için kullanıcı servisi olarak başlatır. Kullanıcıdan ek bir
// işlem gerektirmez; hiçbir sistem dizinine yazılmaz.
class HoldService {
public:
    // Dönüş: işlem başarılı mı; `message` kullanıcıya gösterilecek durum/uyarı (boş olabilir).
    static bool sync(const QString& configDir, const std::vector<HoldEntry>& entries, QString* message);
    // hold.ini dosyasını boşaltır ve varsa çalışan havit-hold.service servisini durdurup devre dışı bırakır.
    static bool disable(const QString& configDir, QString* message);
    // Orta tuş çift basma (bounce) filtresi: ayrı `havit-bounce` servisi. Varsayılan kapalı.
    // Açıksa birim dosyası vardır; durum bu dosyanın varlığından okunur.
    static bool bounceEnabled();
    static bool setBounce(bool enabled, QString* message);
};

}  // namespace ms963wb
