[🇬🇧 English](README.md)

# Havit MS963WB Kontrol Merkezi (Linux)

![Linux](https://img.shields.io/badge/Platform-Linux-informational?logo=linux&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024_edition-B7410E?logo=rust&logoColor=white)
![Qt Quick](https://img.shields.io/badge/UI-Qt_6_Quick-41CD52?logo=qt&logoColor=white)
[![Build](https://github.com/afsyx/ms963wb-linux/actions/workflows/build.yml/badge.svg)](https://github.com/afsyx/ms963wb-linux/actions/workflows/build.yml)
![AppImage](https://img.shields.io/badge/Paket-AppImage-blue)
![Lisans: AGPL-3.0-only](https://img.shields.io/badge/Lisans-AGPL--3.0--only-orange)

Windows sürücüsüne, sanal makineye (VM) veya Wine'a gerek kalmadan **Havit MS963WB** oyuncu faresini (`VID 0x248a`, `PID 0x5b49 / 0x5b4a`, Telink `TLSR8278` - 2.4 GHz kablosuz alıcı ve kablolu USB) Linux'ta yerel olarak yöneten, penceresi masaüstü temana uyan (Qt Quick), **Rust ile yazılmış** 🦀 hafif, açık kaynak uygulama.

Sistem tepsisinde gereksiz beklemez, tek bir **AppImage** dosyası ile gelir ve tek tıkla sistemden tamamen kaldırılabilir.

---

## Özellikler

Aşağıdaki özelliklerin dayandığı fare protokolü gerçek cihaz üzerinde doğrulanmıştır:

| Özellik | Ayrıntılar |
|---|---|
| **DPI Kademeleri** | 6 kademeli DPI (300-12000 DPI, 100 adım), tıklanabilir aktif kademe düğmeleriyle anında geçiş ve 3 saniyede bir canlı durum takibi. |
| **Raporlama Hızı (Polling Rate)** | 125 / 250 / 500 / 1000 Hz USB raporlama hızı seçimi. |
| **LED Efektleri** | 6 dahili aydınlatma modu: Neon, Breathing, Flicker, Flow Water, Ambilight ve Kapalı. |
| **Tuş Atama ve Basılı Tutma** | 6 fiziksel tuşun tamamına fare işlevi, medya tuşu, kısayol veya herhangi bir tuş kombinasyonu (`Meta` ve `Menü` dahil) atama. Klavye tuşlarında gerçek basılı tutma için varsayılan olarak açık, **Servisler** sekmesinden kapatılabilir `havit-hold` `systemd --user` servisi. |
| **Kablolu Makrolar** | Kablolu USB bağlantısında slot başına 71 kayda kadar donanım makrosu kaydetme, düzenleme ve döngü modları. |
| **Profiller** | 5 bağımsız profil, cihazdan mevcut ayarları okuma ve `.ini` profil içe/dışa aktarma. |
| **Dil Desteği** | Tam Türkçe ve İngilizce arayüz; sistem diline göre otomatik seçilir, **Ayarlar → Dil / Language** menüsünden değiştirilebilir. |

---

## Kurulum

### AppImage (Önerilen)

```bash
chmod +x Havit-MS963WB-x86_64.AppImage
./Havit-MS963WB-x86_64.AppImage
```

**Biz değil, GitHub derliyor:** yayınlanan her AppImage, [GitHub Actions](.github/workflows/build.yml) tarafından doğrudan bu depodaki koddan derlenir ve imzalı bir derleme kanıtı taşır. İndirdiğin dosyanın gerçekten bu koddan çıktığını doğrula:

```bash
gh attestation verify Havit-MS963WB-x86_64.AppImage --repo afsyx/ms963wb-linux
```

İlk açılışta uygulamayı menüye eklemeyi önerir; eklendikten sonra indirdiğiniz AppImage dosyasına artık ihtiyaç kalmaz. Daha yeni bir AppImage açıldığında kurulu sürümü güncellemeyi önerir. **Ayarlar → Sistemden kaldır...** uygulama kopyasını, menü kısayolunu ve isteğe bağlı `havit-hold` kullanıcı servisini temizce kaldırır.

### Kaynaktan Derleme

Gereksinimler: güncel kararlı [Rust](https://rustup.rs) araçları (1.99 ile geliştirildi), bir C++ derleyicisi ve Qt 6.8 veya üstü (`qtbase`, `qtdeclarative`, `qtsvg`). AppImage Qt'yi içinde getirir. Arch Linux için `packaging/PKGBUILD` dosyası da dahildir.

```bash
cargo build --release
cargo test --workspace
./target/release/havit-ms963wb
```

### Cihaz Erişim İzni (`udev`)

Fareye `root` yetkisi olmadan erişebilmek için `udev` kuralını bir kez kurun. Dosya adı systemd'nin `uaccess` kuralından önce çalışması için `70-` önekiyle kalmalıdır:

```bash
sudo cp udev/70-havit-ms963wb.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb --subsystem-match=input
```

### Komut Satırı Araçları

```bash
./target/release/ms963wb-cli --list   # Bağlı MS963WB HID arayüzlerini listele
./target/release/ms963wb-cli --info   # Fareden mevcut ayarları oku (salt okunur)
python3 tools/poll-rate.py   # Canlı raporlama hızını ölç
```

---

## Bilinen Donanım Sınırlılıkları

- **2.4 GHz kablosuz modda donanım makroları:** Uzun gecikmeli donanım makroları 2.4 GHz kablosuz alıcıda firmware kısıtı nedeniyle kararsız olabilir; kablolu USB bağlantısında tutarlı çalışır.
- **Sabit DPI LED renkleri:** 6 DPI kademesinin LED renkleri donanımda sabittir (Kırmızı, Yeşil, Mavi, Pembe, Sarı, Turkuaz).
- **LOD desteği yok:** Kaldırma mesafesi (LOD) ayarı bu donanımda desteklenmiyor.
- **Klavye tuşlarında basılı tutma:** Fare firmware'i klavye atamalarını tek vuruş olarak gönderir. Gerçek basılı tutma, isteğe bağlı `havit-hold` `systemd --user` servisi ile sağlanır (varsayılan olarak açıktır; **Servisler** sekmesinden kapatılarak atamalar doğrudan fareye yazılabilir).

---

## Proje Yapısı

Küçük parçalara ayrılmış Rust kodu ve pencere için QML:

- `crates/protocol/` - Farenin USB HID protokolü; bağımlılığı olmayan ayrı bir kütüphane. Clean room yöntemiyle, yalnız `docs/PROTOCOL.md` belgesinden yazıldı.
- `src/` - Profil modeli, INI depolama, USB erişimi ve masaüstü uygulamasının mantığı.
- `crates/window/` - Pencerenin kendisi: Qt Quick (QML), Rust koduna [CXX-Qt](https://github.com/KDAB/cxx-qt) ile bağlanır.
- `src/bin/havit-hold.rs` - Arayüz bağımlılığı olmayan hafif `havit-hold` (`evdev` → `uinput`) yardımcısı.
- `src/bin/ms963wb-cli.rs` - Komut satırı aracı.
- `docs/PROTOCOL.md` - USB HID protokol belgesi.

---

## Yasal Uyarı ve Lisans

1. **Resmi olmayan topluluk yazılımıdır:** Havit veya Telink ile bağlantısı, onayı ya da sponsorluğu yoktur. Marka ve ürün adları yalnızca uyumlu donanımı belirtmek için kullanılır.
2. **Garanti yoktur (AGPL-3.0-only):** Yazılım [GNU AGPL-3.0-only](LICENSE) lisansı altında **"olduğu gibi" (AS-IS)**, hiçbir açık veya zımni garanti verilmeksizin sunulur; kullanımdan doğabilecek sorumluluk kullanıcıya aittir.
3. **Firmware yazmaz:** Firmware yazmaz veya güncellemez; yalnızca standart USB HID yapılandırma komutlarını kullanır.
