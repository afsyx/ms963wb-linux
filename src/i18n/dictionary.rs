// SPDX-License-Identifier: AGPL-3.0-only
//! Türkçe -> İngilizce sözlük. Anahtar, kaynak koddaki Türkçe metinle birebir aynı olmalıdır.

pub(super) const ENTRIES: &[(&str, &str)] = &[
    (
        "INI dosyası kaydedilemedi: %1",
        "Could not save INI file: %1",
    ),
    (
        "INI dosyası bulunamadı: %1",
        "INI file not found: %1",
    ),
    (
        "Geçersiz metin profil INI dosyası: %1",
        "Invalid text profile INI file: %1",
    ),
    (
        "Makro INI dosyası kaydedilemedi: %1",
        "Could not save macro INI file: %1",
    ),
    (
        "Makro INI dosyası okunamadı: %1",
        "Could not read macro INI file: %1",
    ),
    (
        "Yapılandırma klasörü oluşturulamadı: %1",
        "Could not create configuration folder: %1",
    ),
    (
        "Durum dosyası kaydedilemedi.",
        "Could not save state file.",
    ),
    (
        "En az bir tuş 'Sol Tık' olarak yapılandırılmalıdır.",
        "At least one button must be set to 'Left Click'.",
    ),
    (
        "Geçersiz LED modu.",
        "Invalid LED mode.",
    ),
    (
        "LOD değeri 0..3 aralığında olmalıdır.",
        "LOD value must be between 0 and 3.",
    ),
    (
        "Tuş %1 için atanan makro bulunamadı (id=%2)",
        "Macro assigned to button %1 not found (id=%2)",
    ),
    (
        "Makro \"%1\" donanım sınırını (%2 kayıt) aşıyor.",
        "Macro \"%1\" exceeds the hardware limit (%2 records).",
    ),
    (
        "Paket dizisi oluşturulamadı.",
        "Could not build the packet sequence.",
    ),
    (
        "Adım %1/%2 gönderilemedi (%3): %4",
        "Step %1/%2 could not be sent (%3): %4",
    ),
    (
        "Komut 0x%1 okunamadı: %2",
        "Could not read command 0x%1: %2",
    ),
    (
        "yanıt çok kısa",
        "response too short",
    ),
    (
        "beklenmeyen komut yanıtı",
        "unexpected command response",
    ),
    (
        "Cihazdan geçersiz polling rate değeri okundu.",
        "Invalid polling rate value read from the device.",
    ),
    (
        "Cihazdan geçersiz LOD değeri okundu.",
        "Invalid LOD value read from the device.",
    ),
    (
        "Cihazdan geçersiz DPI kademesi okundu.",
        "Invalid DPI stage read from the device.",
    ),
    (
        "Cihazdan geçersiz LED modu okundu.",
        "Invalid LED mode read from the device.",
    ),
    (
        "Bu makro bir profilde kullanıldığı için silinemez.",
        "This macro cannot be deleted because a profile uses it.",
    ),
    (
        "Makro bulunamadı (id=%1).",
        "Macro not found (id=%1).",
    ),
    (
        "Makro adı boş olamaz.",
        "Macro name cannot be empty.",
    ),
    (
        "Döngü sayısı 1..65533 aralığında olmalıdır.",
        "Loop count must be between 1 and 65533.",
    ),
    (
        "Makro en az bir olay içermelidir.",
        "A macro must contain at least one event.",
    ),
    (
        "Bilinmeyen HID hatası",
        "Unknown HID error",
    ),
    (
        "Boş cihaz yolu",
        "Empty device path",
    ),
    (
        "Cihaz açılamadı (%1): %2",
        "Could not open device (%1): %2",
    ),
    (
        "Cihaz tespit edildi (%1, %2:%3) ancak %1 için okuma/yazma izni yok. udev kuralını kurun: sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw",
        "Device detected (%1, %2:%3) but there is no read/write permission for %1. Install the udev rule: sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=hidraw",
    ),
    (
        "Desteklenen Havit MS963WB cihazı bulunamadı (248a:5b49 / 248a:5b4a)",
        "No supported Havit MS963WB device found (248a:5b49 / 248a:5b4a)",
    ),
    (
        "Cihaz açık değil",
        "Device is not open",
    ),
    (
        "hid_send_feature_report hatası: %1",
        "hid_send_feature_report error: %1",
    ),
    (
        "hid_get_feature_report hatası: %1",
        "hid_get_feature_report error: %1",
    ),
    (
        "%1 açılamadı: %2",
        "Could not open %1: %2",
    ),
    (
        "Arayüz %1 alınamadı: %2",
        "Could not claim interface %1: %2",
    ),
    (
        "USB cihaz düğümüne yazma izni yok veya cihaz bulunamadı",
        "No write permission for the USB device node, or the device was not found",
    ),
    (
        "USB kontrol aktarımı hatası: %1",
        "USB control transfer error: %1",
    ),
    (
        "Boş rapor",
        "Empty report",
    ),
    (
        "Geçersiz uzunluk",
        "Invalid length",
    ),
    (
        "Tuş Kombinasyonu",
        "Key Combination",
    ),
    (
        "Klavyenizde atamak istediğiniz tuşa (veya Ctrl/Shift/Alt ile kombinasyona) basın. Doğru görününce Tamam'a tıklayın. Esc: iptal. Listeden de seçebilirsiniz:",
        "Press the key you want to assign on your keyboard (or a combination with Ctrl/Shift/Alt). Click OK when it looks right. Esc: cancel. You can also pick from the list:",
    ),
    (
        "(Tuş Yok)",
        "(No Key)",
    ),
    (
        "Tuş:",
        "Key:",
    ),
    (
        "İptal",
        "Cancel",
    ),
    (
        "Tamam",
        "OK",
    ),
    (
        "(Atanmamış)",
        "(Unassigned)",
    ),
    (
        "Havit MS963WB Kontrol Merkezi",
        "Havit MS963WB Control Center",
    ),
    (
        "Aktif Profil:",
        "Active Profile:",
    ),
    (
        "Profil %1",
        "Profile %1",
    ),
    (
        "Cihazdan Oku",
        "Read from Device",
    ),
    (
        "Uygula",
        "Apply",
    ),
    (
        "Varsayılana Sıfırla",
        "Reset to Default",
    ),
    (
        "Tuşlar",
        "Buttons",
    ),
    (
        "Makro",
        "Macro",
    ),
    (
        "Performans",
        "Performance",
    ),
    (
        "udev Komutunu Kopyala",
        "Copy udev Command",
    ),
    (
        "Yenile",
        "Refresh",
    ),
    (
        "Uyarı: %1",
        "Warning: %1",
    ),
    (
        "&Dosya",
        "&File",
    ),
    (
        "Profil İçe Aktar (.ini)...",
        "Import Profile (.ini)...",
    ),
    (
        "Profil Dışa Aktar (.ini)...",
        "Export Profile (.ini)...",
    ),
    (
        "&Ayarlar",
        "&Settings",
    ),
    (
        "Sisteme ekle / güncelle",
        "Add to system / update",
    ),
    (
        "Sistemden kaldır...",
        "Remove from system...",
    ),
    (
        "Sistemden kaldır",
        "Remove from system",
    ),
    (
        "Sisteme ekle",
        "Add to system",
    ),
    (
        "Güncelle",
        "Update",
    ),
    (
        "Ekle",
        "Add",
    ),
    (
        "Şimdi değil",
        "Not now",
    ),
    (
        "Bir daha sorma",
        "Don't ask again",
    ),
    (
        "Bu sürümü atla",
        "Skip this version",
    ),
    (
        "Hata",
        "Error",
    ),
    (
        "Ayarlar",
        "Settings",
    ),
    (
        "Kaldırıldı.",
        "Removed.",
    ),
    (
        "Kopyalanamadı: %1",
        "Could not copy: %1",
    ),
    (
        "Güncellenemedi: %1",
        "Could not update: %1",
    ),
    (
        "Uygulama AppImage olarak çalışmıyor.",
        "The app is not running as an AppImage.",
    ),
    (
        "Menü kısayolu yazılamadı.",
        "Could not write the menu shortcut.",
    ),
    (
        "Bazı dosyalar silinemedi.",
        "Some files could not be deleted.",
    ),
    (
        "Kurulu sürüm %1, bu sürüm %2. Kurulu sürüm güncellensin mi?",
        "Installed version is %1, this one is %2. Update the installed version?",
    ),
    (
        "Uygulama uygulama menüsüne eklensin mi? Eklenince bu AppImage dosyasına artık ihtiyaç kalmaz.",
        "Add the app to your application menu? Once added, you no longer need this AppImage file.",
    ),
    (
        "Güncellendi. Yeni sürüm bir sonraki açılışta kullanılır.",
        "Updated. The new version will be used the next time you open the app.",
    ),
    (
        "Eklendi. Artık uygulama menüsünden açabilirsin; indirdiğin AppImage dosyasını silebilirsin.",
        "Added. You can now open it from the application menu; you can delete the AppImage you downloaded.",
    ),
    (
        "Uygulama kopyası, menü kısayolu ve basılı tutma servisi silinsin mi?",
        "Delete the app copy, the menu shortcut and the hold service?",
    ),
    (
        "Profillerin ve ayarların da silinsin mi? (Hayır: ayarların korunur)",
        "Also delete your profiles and settings? (No keeps your settings)",
    ),
    (
        "Çıkış",
        "Quit",
    ),
    (
        "Hakkında...",
        "About...",
    ),
    (
        "Hakkında",
        "About",
    ),
    (
        "Resmi olmayan topluluk yazılımıdır; Havit veya Telink ile bağlantısı, onayı ya da sponsorluğu yoktur. Marka adları yalnızca uyumlu donanımı belirtmek için kullanılır.",
        "Unofficial community software; not affiliated with, endorsed by, or sponsored by Havit or Telink. Brand names are used solely to identify compatible hardware.",
    ),
    (
        "Yazılım AGPL-3.0-only lisansı altında \"olduğu gibi\" (AS-IS), hiçbir açık veya zımni garanti verilmeksizin sunulur; kullanımdan doğabilecek sorumluluk kullanıcıya aittir.",
        "Provided \"AS-IS\" under the AGPL-3.0-only license without any express or implied warranty; the user assumes all responsibility for its use.",
    ),
    (
        "Firmware yazmaz veya güncellemez; yalnızca standart USB HID yapılandırma komutlarını kullanır.",
        "Does not flash or update firmware; uses only standard USB HID configuration commands.",
    ),
    (
        "Devam eden donanım işlemi bekleniyor...",
        "Waiting for the ongoing hardware operation...",
    ),
    (
        "Bağlı: %1 (Erişilebilir)",
        "Connected: %1 (Accessible)",
    ),
    (
        "Cihaz bulundu: %1 - /dev/hidraw izni yok (udev kuralı gerekli)",
        "Device found: %1 - no /dev/hidraw permission (udev rule required)",
    ),
    (
        "Cihaz bağlı değil (248a:5b49 / 248a:5b4a) - değişiklikler yerel olarak kaydedilir",
        "Device not connected (248a:5b49 / 248a:5b4a) - changes are saved locally",
    ),
    (
        "Yerel kayıt hatası: %1",
        "Local save error: %1",
    ),
    (
        "Ayarlar yerel olarak kaydedildi (udev izni olmadığı için cihaza yazılmadı).",
        "Settings saved locally (not written to the device because udev permission is missing).",
    ),
    (
        "Ayarlar yerel olarak kaydedildi (cihaz bağlı değil).",
        "Settings saved locally (device not connected).",
    ),
    (
        "Ayarlar fareye yazılıyor...",
        "Writing settings to the mouse...",
    ),
    (
        "Ayarlar yerel olarak kaydedildi ve fareye uygulandı.",
        "Settings saved locally and applied to the mouse.",
    ),
    (
        "Yerel kaydedildi, donanıma yazılamadı: %1",
        "Saved locally, but could not be written to the hardware: %1",
    ),
    (
        "Cihazdan okunamadı: /dev/hidraw erişim izni yok.",
        "Could not read from the device: no /dev/hidraw access permission.",
    ),
    (
        "Cihazdan okunamadı: bağlı MS963WB yok.",
        "Could not read from the device: no MS963WB connected.",
    ),
    (
        "Cihazdan mevcut ayarlar okunuyor...",
        "Reading current settings from the device...",
    ),
    (
        "Cihazdan okundu (FW v%1).",
        "Read from the device (FW v%1).",
    ),
    (
        "Cihazdan okuma hatası: %1",
        "Device read error: %1",
    ),
    (
        "Faredeki DPI tablosu sıfırlanmış görünüyor; kayıtlı DPI değerleri yeniden yazılıyor.",
        "The mouse's DPI table looks reset; rewriting the saved DPI values.",
    ),
    (
        "Profil dosyası okunamadı (%1)",
        "Could not read profile file (%1)",
    ),
    (
        "Aktif profil fabrika varsayılanlarına sıfırlandı.",
        "Active profile reset to factory defaults.",
    ),
    (
        "Profil İçe Aktar",
        "Import Profile",
    ),
    ("Profil Dosyaları (*.ini)", "Profile Files (*.ini)"),
    ("Tüm Dosyalar (*)", "All Files (*)"),
    (
        "Profil içe aktarıldı: %1",
        "Profile imported: %1",
    ),
    (
        "İçe Aktarma Hatası",
        "Import Error",
    ),
    (
        "Profil Dışa Aktar",
        "Export Profile",
    ),
    (
        "Profil Dosyası (*.ini)",
        "Profile File (*.ini)",
    ),
    (
        "Profil dışa aktarıldı: %1",
        "Profile exported: %1",
    ),
    (
        "Dışa Aktarma Hatası",
        "Export Error",
    ),
    (
        "udev kurulum komutu panoya kopyalandı.",
        "udev setup command copied to the clipboard.",
    ),
    (
        "Tuş tutma ayarı yazılamadı: %1",
        "Could not write the key-hold configuration: %1",
    ),
    (
        "havit-hold yardımcısı bulunamadı; basılı tutma çalışmaz.",
        "havit-hold helper not found; press-and-hold will not work.",
    ),
    (
        "havit-hold kurulamadı: %1",
        "Could not install havit-hold: %1",
    ),
    (
        "havit-hold servisi yazılamadı.",
        "Could not write the havit-hold service.",
    ),
    (
        "Sol Tık",
        "Left Click",
    ),
    (
        "Sağ Tık",
        "Right Click",
    ),
    (
        "Orta Tık",
        "Middle Click",
    ),
    (
        "İleri",
        "Forward",
    ),
    (
        "Geri",
        "Back",
    ),
    (
        "Yukarı Kaydır",
        "Scroll Up",
    ),
    (
        "Aşağı Kaydır",
        "Scroll Down",
    ),
    (
        "DPI Döngüsü",
        "DPI Cycle",
    ),
    (
        "Ateş (Seri Tık)",
        "Fire (Rapid Click)",
    ),
    (
        "Tuşu Devre Dışı Bırak",
        "Disable Button",
    ),
    (
        "Oynat / Duraklat",
        "Play / Pause",
    ),
    (
        "Durdur",
        "Stop",
    ),
    (
        "Önceki Parça",
        "Previous Track",
    ),
    (
        "Sonraki Parça",
        "Next Track",
    ),
    (
        "Ses +",
        "Volume +",
    ),
    (
        "Ses -",
        "Volume -",
    ),
    (
        "Sessiz",
        "Mute",
    ),
    (
        "Medya Oynatıcı",
        "Media Player",
    ),
    (
        "Kes (Ctrl+X)",
        "Cut (Ctrl+X)",
    ),
    (
        "Kopyala (Ctrl+C)",
        "Copy (Ctrl+C)",
    ),
    (
        "Yapıştır (Ctrl+V)",
        "Paste (Ctrl+V)",
    ),
    (
        "Geri Al (Ctrl+Z)",
        "Undo (Ctrl+Z)",
    ),
    (
        "Tümünü Seç (Ctrl+A)",
        "Select All (Ctrl+A)",
    ),
    (
        "Bul (Ctrl+F)",
        "Find (Ctrl+F)",
    ),
    (
        "Yeni (Ctrl+N)",
        "New (Ctrl+N)",
    ),
    (
        "Yazdır (Ctrl+P)",
        "Print (Ctrl+P)",
    ),
    (
        "Kaydet (Ctrl+S)",
        "Save (Ctrl+S)",
    ),
    (
        "Pencereyi Kapat (Alt+F4)",
        "Close Window (Alt+F4)",
    ),
    (
        "Bilgisayarı Kilitle (Win+L)",
        "Lock Computer (Win+L)",
    ),
    (
        "Çalıştır (Win+R)",
        "Run (Win+R)",
    ),
    (
        "Masaüstünü Göster (Win+D)",
        "Show Desktop (Win+D)",
    ),
    (
        "Win Tuşu",
        "Win Key",
    ),
    (
        "Tümünü Küçült (Win+M)",
        "Minimize All (Win+M)",
    ),
    (
        "Uygulama Değiştir (Alt+Tab)",
        "Switch Application (Alt+Tab)",
    ),
    (
        "Arama (Win+Q)",
        "Search (Win+Q)",
    ),
    (
        "Yakınlaştır (Win++)",
        "Zoom In (Win++)",
    ),
    (
        "Uzaklaştır (Win+-)",
        "Zoom Out (Win+-)",
    ),
    (
        "F24 (Önerilen - KDE/KWin)",
        "F24 (Recommended - KDE/KWin)",
    ),
    (
        "F23 (Önerilen - KDE/KWin)",
        "F23 (Recommended - KDE/KWin)",
    ),
    (
        "Yedek: Ctrl + Alt + Shift + F12",
        "Fallback: Ctrl + Alt + Shift + F12",
    ),
    (
        "Yedek: Ctrl + Alt + Shift + F11",
        "Fallback: Ctrl + Alt + Shift + F11",
    ),
    (
        "Yedek: Ctrl + Alt + Shift + F10",
        "Fallback: Ctrl + Alt + Shift + F10",
    ),
    (
        "Yedek: Ctrl + Alt + Shift + F9",
        "Fallback: Ctrl + Alt + Shift + F9",
    ),
    (
        "Fiziksel Fare Tuşları (6 Tuş)",
        "Physical Mouse Buttons (6 Buttons)",
    ),
    (
        "Tuş Atama Paneli",
        "Button Assignment Panel",
    ),
    (
        "Temel İşlevler",
        "Basic Functions",
    ),
    (
        "Multimedya",
        "Multimedia",
    ),
    (
        "Gelişmiş Kısayollar",
        "Advanced Shortcuts",
    ),
    (
        "KDE / Özel Tuşlar (F24-F13)",
        "KDE / Special Keys (F24-F13)",
    ),
    (
        "Kategori:",
        "Category:",
    ),
    (
        "İşlev:",
        "Function:",
    ),
    (
        "Tuş Kombinasyonu Yakala...",
        "Capture Key Combination...",
    ),
    (
        "Medya İşlevi:",
        "Media Function:",
    ),
    (
        "Kısayol:",
        "Shortcut:",
    ),
    (
        "Makro Seç:",
        "Select Macro:",
    ),
    (
        "Hazır Tuş:",
        "Preset Key:",
    ),
    (
        "Yan tuşları KDE Plasma / KWin Global Kısayollar ekranında görünür kılmak için F24/F23 (sondan başlayarak) veya yedek Ctrl+Alt+Shift kombinasyonlarını atayabilirsiniz.",
        "To make the side buttons visible in the KDE Plasma / KWin Global Shortcuts screen, you can assign F24/F23 (counting down from the end) or the fallback Ctrl+Alt+Shift combinations.",
    ),
    (
        "Klavye tuşlarında gerçek basılı tutma (havit-hold systemd servisi)",
        "Real key-hold for keyboard bindings (havit-hold systemd service)",
    ),
    (
        "İşaretliyken klavye atanan tuşlar basılı tutulduğunda tuş basılı kalır. Kapatılırsa atama doğrudan fareye yazılır (tek vuruş).",
        "When checked, holding a keyboard-bound button keeps the key held down. When unchecked, bindings are written directly to the mouse (single tap).",
    ),
    (
        "Orta tuşun kendiliğinden çift basmasını engelle (havit-bounce systemd servisi)",
        "Prevent the middle button from double-firing (havit-bounce systemd service)",
    ),
    (
        "Yalnızca orta tuşu etkiler. Eskimiş ya da hatalı üretilmiş bir orta tuş, bırakıldıktan birkaç milisaniye sonra kendiliğinden ikinci bir basış sinyali gönderebilir; tek tıklama çift algılanır. Bu filtre bırakmayı izleyen 40 ms içindeki basışları yok sayar. Bu süre bilinçli bir tıklama için fazla kısa olduğundan yalnızca bu fiziksel tekrarı engeller, normal kullanımı etkilemez.",
        "Affects only the middle button. A worn or defective middle switch can send a second press signal a few milliseconds after release, so a single click registers twice. This filter ignores presses within 40 ms of a release. That is too short for a deliberate click, so it blocks only this physical repeat and does not affect normal use.",
    ),
    (
        "Orta tuş filtresi",
        "Middle button filter",
    ),
    (
        "havit-hold yardımcısı bulunamadı; orta tuş filtresi kurulamadı.",
        "havit-hold helper not found; the middle button filter could not be installed.",
    ),
    (
        "Orta tuş filtresi servisi yazılamadı.",
        "Could not write the middle button filter service.",
    ),
    (
        "Orta tuş filtresi servisi başlatılamadı (systemd kullanıcı oturumu gerekli).",
        "Could not start the middle button filter service (systemd user session required).",
    ),
    (
        "Servisler",
        "Services",
    ),
    (
        "Arka plan servisleri (systemd)",
        "Background services (systemd)",
    ),
    (
        "Açıklama",
        "Help",
    ),
    (
        "İşaretçi hızı ve ivmelenme ayarları nerede?",
        "Where are the pointer speed and acceleration settings?",
    ),
    (
        "1. Sol Tık",
        "1. Left Click",
    ),
    (
        "2. Sağ Tık",
        "2. Right Click",
    ),
    (
        "3. Orta Tık",
        "3. Middle Click",
    ),
    (
        "4. İleri (Yan Ön)",
        "4. Forward (Side Front)",
    ),
    (
        "5. Geri (Yan Arka)",
        "5. Back (Side Rear)",
    ),
    (
        "6. DPI Tuşu",
        "6. DPI Button",
    ),
    (
        "Tuş %1",
        "Button %1",
    ),
    (
        "KDE Tuşu: %1",
        "KDE Key: %1",
    ),
    (
        "Kombinasyon: %1",
        "Combination: %1",
    ),
    (
        "Makro: %1",
        "Macro: %1",
    ),
    (
        "Makro: (Seçilmedi)",
        "Macro: (None selected)",
    ),
    (
        "Özel (0x%1)",
        "Custom (0x%1)",
    ),
    (
        "(Kayıtlı makro yok - Makro sekmesinden oluşturun)",
        "(No saved macros - create one in the Macro tab)",
    ),
    (
        "Seçili Tuş: %1",
        "Selected Button: %1",
    ),
    (
        "(Atanmamış - Yakala düğmesine basın)",
        "(Unassigned - press the Capture button)",
    ),
    (
        "Neon (Varsayılan)",
        "Neon (Default)",
    ),
    (
        "Renkler art arda hızlıca akar.",
        "Colors flow quickly one after another.",
    ),
    (
        "Breathing (Nefes)",
        "Breathing",
    ),
    (
        "Işık nefes alır gibi yavaşça artıp azalır.",
        "The light slowly rises and falls like breathing.",
    ),
    (
        "Flicker (Titreşim)",
        "Flicker",
    ),
    (
        "Renkler yavaşça tek tek akar.",
        "Colors slowly flow one by one.",
    ),
    (
        "Flow Water (Akış)",
        "Flow Water",
    ),
    (
        "Tek renk dolar, sonra azalıp bir sonraki renge geçer.",
        "One color fills up, then fades and moves on to the next color.",
    ),
    (
        "Renkler arasında yavaş geçiş yapar.",
        "Transitions slowly between colors.",
    ),
    (
        "Kapalı",
        "Off",
    ),
    (
        "Tüm LED aydınlatmasını kapatır (pil tasarrufu sağlar).",
        "Turns off all LED lighting (saves battery).",
    ),
    (
        "LED Aydınlatma Efekti",
        "LED Lighting Effect",
    ),
    (
        "DPI Kademeleri (300 - 12000 DPI, 100 adım)",
        "DPI Stages (300 - 12000 DPI, 100 steps)",
    ),
    (
        "Kırmızı",
        "Red",
    ),
    (
        "Yeşil",
        "Green",
    ),
    (
        "Mavi",
        "Blue",
    ),
    (
        "Pembe",
        "Pink",
    ),
    (
        "Sarı",
        "Yellow",
    ),
    (
        "Turkuaz",
        "Turquoise",
    ),
    (
        "Kademe %1 (%2)",
        "Stage %1 (%2)",
    ),
    (
        "Tıklayınca fare anında bu DPI kademesine geçer.",
        "Clicking immediately switches the mouse to this DPI stage.",
    ),
    (
        "Bir kademe düğmesine tıklayınca fare anında o DPI kademesine geçer. Farede her kademenin ışık rengi sabittir; kullanmak istemediğin bir kademenin DPI değerini komşusuyla aynı yapabilirsin.",
        "Clicking a stage button immediately switches the mouse to that DPI stage. Each stage has a fixed light color on the mouse; if you do not want to use a stage, set its DPI value equal to its neighbor's.",
    ),
    (
        "Donanım Performans Ayarları",
        "Hardware Performance Settings",
    ),
    (
        "Farenin bilgisayara saniyede kaç kez konum bildirdiği. Yüksek: daha akıcı imleç, biraz daha fazla işlemci/pil kullanımı. Oyun için 1000 Hz, günlük kullanım için 500 Hz yeterli.",
        "How many times per second the mouse reports its position to the computer. Higher: smoother cursor, slightly more CPU/battery use. 1000 Hz for gaming, 500 Hz is enough for daily use.",
    ),
    (
        "Raporlama Hızı (saniyede kaç kez konum gönderir):",
        "Polling Rate (position reports per second):",
    ),
    (
        "Seviye 0 (En Düşük)",
        "Level 0 (Lowest)",
    ),
    (
        "Seviye 1 (Düşük)",
        "Level 1 (Low)",
    ),
    (
        "Seviye 2 (Orta - Varsayılan)",
        "Level 2 (Medium - Default)",
    ),
    (
        "Seviye 3 (Yüksek)",
        "Level 3 (High)",
    ),
    (
        "Farenin yüzeyden ne kadar kaldırılınca imleci durdurduğu. Bu sürümde desteklenmiyor; ileride eklenecek.",
        "How far the mouse must be lifted off the surface before the cursor stops. Not supported in this version; will be added later.",
    ),
    (
        "Kaldırma Mesafesi (LOD) - yakında:",
        "Lift-off Distance (LOD) - coming soon:",
    ),
    (
        "Yalnızca \"Ateş\" (hızlı tekrar tıklama) işlevi atanmış bir tuşta geçerli: tuş basılı tutulunca tıklamalar arasındaki süre. Küçük değer = daha hızlı tıklama.",
        "Only applies to a button assigned the \"Fire\" (rapid click) function: the time between clicks while the button is held. Smaller value = faster clicking.",
    ),
    (
        "Ateş tuşu tıklama aralığı (yalnızca Ateş atanmış tuşta):",
        "Fire button click interval (only for a button assigned Fire):",
    ),
    (
        "İşaretçi hızı, ivmelenme ve tekerlek satır sayısı Linux'ta masaüstü ortamı (KDE Sistem Ayarları → Fare) tarafından yönetilir.",
        "Pointer speed, acceleration and wheel scroll lines are managed by the desktop environment on Linux (KDE System Settings → Mouse).",
    ),
    (
        "Bas",
        "Press",
    ),
    (
        "Bırak",
        "Release",
    ),
    (
        "Gecikme",
        "Delay",
    ),
    (
        "Tuş / Fare Olayı",
        "Key / Mouse Event",
    ),
    (
        "Bas (Down)",
        "Press (Down)",
    ),
    (
        "Bırak (Up)",
        "Release (Up)",
    ),
    (
        "Olay Türü:",
        "Event Type:",
    ),
    (
        "Tuş / Fare:",
        "Key / Mouse:",
    ),
    (
        "Makro Listesi",
        "Macro List",
    ),
    (
        "Yeni",
        "New",
    ),
    (
        "Sil",
        "Delete",
    ),
    (
        "Adlandır",
        "Rename",
    ),
    (
        "Makro Editörü",
        "Macro Editor",
    ),
    (
        "Kaydı Başlat",
        "Start Recording",
    ),
    (
        "Kaydı Durdur",
        "Stop Recording",
    ),
    (
        "Tuş Ekle",
        "Add Key",
    ),
    (
        "Gecikme Ekle",
        "Add Delay",
    ),
    (
        "Düzenle",
        "Edit",
    ),
    (
        "Altına ekle",
        "Add below",
    ),
    (
        "Yukarı taşı",
        "Move up",
    ),
    (
        "Aşağı taşı",
        "Move down",
    ),
    (
        "Tuş",
        "Key",
    ),
    (
        "Tür",
        "Type",
    ),
    (
        "Tuş / Değer",
        "Key / Value",
    ),
    (
        "Olaylar arası gecikmeyi yoksay",
        "Ignore delay between events",
    ),
    (
        "Döngü Modu",
        "Loop Mode",
    ),
    (
        "Tuş bırakılana kadar",
        "Until button is released",
    ),
    (
        "Tekrar basılana kadar",
        "Until pressed again",
    ),
    (
        "Tekrar sayısı:",
        "Repeat count:",
    ),
    (
        "Donanım belleği: 0 / 71 kayıt",
        "Hardware memory: 0 / 71 records",
    ),
    (
        "Donanım belleği: %1 / 71 kayıt",
        "Hardware memory: %1 / 71 records",
    ),
    (
        "Donanım belleği: %1 / 71 kayıt (Uyarı: %2 tuş olayı, fazlası kırpılır!)",
        "Hardware memory: %1 / 71 records (Warning: %2 key events, the excess will be truncated!)",
    ),
    (
        "Uzun gecikmeli donanım makroları 2.4 GHz kablosuz modda donanım kısıtı nedeniyle kararsız olabilir; kablolu USB bağlantısında tutarlı çalışır.",
        "Hardware macros with long delays may be inconsistent over 2.4 GHz wireless due to a firmware limitation; they work reliably over wired USB.",
    ),
    (
        "Yeni Makro",
        "New Macro",
    ),
    (
        "Makro %1",
        "Macro %1",
    ),
    (
        "Makro Silinemedi",
        "Macro Could Not Be Deleted",
    ),
    (
        "Kayıt aktif: Klavye ve fare tuşları kaydediliyor. Bitirmek için 'Kaydı Durdur' düğmesine tıklayın.",
        "Recording is active: keyboard and mouse buttons are being recorded. Click the 'Stop Recording' button to finish.",
    ),
    (
        "Makro adı:",
        "Macro name:",
    ),
    (
        "Makroyu Yeniden Adlandır",
        "Rename Macro",
    ),
    (
        "Yeni ad:",
        "New name:",
    ),
    (
        "Gecikme süresi (ms):",
        "Delay duration (ms):",
    ),
    (
        "Gecikmeyi Düzenle",
        "Edit Delay",
    ),
    (
        "Havit MS963WB Kontrol Uygulaması",
        "Havit MS963WB Control Application",
    ),
    (
        "Pencereyi aç, başlangıç süresi ve bellek kullanımını yazıp çık",
        "Open the window, print startup time and memory usage, then exit",
    ),
    (
        "hid_write hatası: %1",
        "hid_write error: %1",
    ),
    ("Evet", "Yes"),
    ("Hayır", "No"),
];
