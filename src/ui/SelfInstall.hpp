// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include <QString>

namespace ms963wb {

// AppImage'ın kendini kullanıcı dizinine (~/.local) kurması, kurulu sürümü güncellemesi ve kaldırması.
// Hiçbir şey sistem dizinine yazılmaz; ağ erişimi yoktur.
class SelfInstall {
public:
    enum class State {
        NotAppImage,      // AppImage olarak çalışmıyor (kaynaktan derleme / paket): bu özellik kapalı
        RunningInstalled, // zaten kurulu kopyadan çalışıyor
        NotInstalled,     // kurulu kopya yok
        InstalledOlder,   // kurulu sürüm bundan eski
        InstalledSame,    // kurulu sürüm aynı
        InstalledNewer    // kurulu sürüm bundan yeni
    };

    // `-1,0,1`: a < b, a == b, a > b (noktalı sayısal sürüm karşılaştırması, ör. "1.2.10" > "1.2.9").
    static int compareVersions(const QString& a, const QString& b);

    static QString appImagePath();       // çalışan AppImage (APPIMAGE ortam değişkeni), yoksa boş
    static QString installedPath();      // ~/.local/share/havit-ms963wb/Havit-MS963WB.AppImage
    static QString installedVersion();   // kayıtlı kurulu sürüm, yoksa boş
    static State state(const QString& runningVersion);

    // Kurar ya da günceller: yeni dosyayı önce geçici adla kopyalar, sonra adını değiştirir
    // (açık dosyanın üzerine yazılamaz; ad değiştirme çalışır). Hata olursa eski kurulum bozulmaz.
    static bool install(const QString& runningVersion, QString* error);
    // Kurulu kopyayı, menü kısayolunu, simgeyi ve basılı tutma servisini kaldırır.
    // `removeSettings` doğruysa ayar/profil klasörü de silinir.
    static bool uninstall(const QString& configDir, bool removeSettings, QString* error);
};

}  // namespace ms963wb
