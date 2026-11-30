# Havit MS963WB — USB HID Protokol Spesifikasyonu

Bu belge, Havit MS963WB (Telink `TLSR8278`, VID `0x248a`, PID `0x5b49` / `0x5b4a`) farenin USB HID yapılandırma protokolünü, bağlı fiziksel cihaz üzerinde doğrulanmış gözlemlere dayanarak tanımlar. Yalnızca birlikte çalışabilirlik için gereken protokol bilgisini içerir. Resmi olmayan topluluk belgesidir.


---

## 1. Cihaz Kimliği ve HID Arayüz Açma Kriteri

### 1.1 Desteklenen USB VID/PID Çiftleri

| VID | PID | Açıklama |
|---|---|---|
| `0x248a` | `0x5b49` | Havit MS963WB (varyant 0 — kablolu/alıcı) |
| `0x248a` | `0x5b4a` | Havit MS963WB (varyant 1 — `Telink MS963WB`, `TLSR8278`, fiziksel doğrulandı) |

### 1.2 HID Arayüz Seçimi
Cihaz 3 HID arayüzü sunar (`input0`..`input2`). Yapılandırma kanalı **`input1`** (`hidraw1`) arayüzüdür:
- `HidP_GetSpecificValueCaps(HidP_Feature = 2, ...)`
- `UsagePage == 0xFF01` ()
- `Usage == 0x04` ()
- Doğrulanan HID Report Descriptor (`0003:248A:5B4A.0002`, 42 bayt):
  - **Report ID**: `0x07`
  - **Feature Report**: 7 bayt payload, Report ID dahil **8 bayt** (`0x07, cmd, p0..p5`)
  - **Output Report**: 32 bayt payload, Report ID dahil **33 bayt** (`0x21`, `0x07, data[0..31]`)
  - **Input Report**: 32 bayt payload (Report ID `0x07`)
- **Checksum**: Protokolde ekstra paket checksum baytı **yoktur**.

---

## 2. HID Feature ve Output Komut Tablosu

Tüm Feature paketleri **8 bayt** uzunluğundadır: `[0x07, CMD, B2, B3, B4, B5, B6, B7]`. Kullanılmayan baytlar `0x00` ile doldurulur.

| Yön | CMD | Açıklama | Paket Biçimi (Report ID `0x07` dahil 8 bayt) |
|---|---|---|---|
| Yaz | `0xF5` | Yazma oturumu başlat / hazırla | `[07, F5, 00, 00, 00, 00, 00, 00]` + 50 ms bekle |
| Yaz | `0x01` | USB Polling Rate ayarla | `[07, 01, rate, 00, 00, 00, 00, 00]` (`rate ∈ {1,2,4,8}`) |
| Yaz | `0x02` | Aktif DPI kademesi seç (cihazda doğrulandı) | `[07, 02, stage, stage, 00, 00, 00, 00]` (`stage ∈ 0..5`) |
| Yaz | `0x03` | LED efekti ayarla | `[07, 03, mode, 00, 00, 00, 00, 00]` (`mode ∈ 0..5`) |
| Yaz | `0x04` | 6 DPI kademesi ayarla | `[07, 04, d0, d1, d2, d3, d4, d5]` |
| Yaz | `0x05` | Tuş haritası transfer başlığı (2 parça × 32B) | `[07, 05, 02, idx, len, 00, 00, 00]` → 10ms → Output 33B → 50ms |
| Yaz | `0x06` | Fire Speed ayarla | `[07, 06, lo, hi, 00, 00, 00, 00]` (`val = min(ms/10, 300)`) |
| Yaz | `0x07` | Makro transfer başlığı (9 parça × 32B) | `[07, 07, 09, idx, len, slot, 00, 00]` → 10ms → Output 33B → 50ms |
| Yaz | `0xFA` | Değişiklikleri Flash belleğe kaydet (Commit) | `[07, FA, 00, 00, 00, 00, 00, 00]` + 250 ms bekle |
| Oku | `0x80` | Firmware sürümü oku | Set `[07, 80, ...]` → 10ms → Get → `ver = B2*10 + B3` |
| Oku | `0x81` | Polling Rate oku | Set `[07, 81, ...]` → 10ms → Get → `rate = B2` |
| Oku | `0x82` | Aktif DPI kademesini oku (cihazda doğrulandı) | Set `[07, 82, ...]` → 10ms → Get → `stage = B2` (`0..5`) |
| Oku | `0x83` | LED efekti oku | Set `[07, 83, ...]` → 10ms → Get → `mode = B2` |
| Oku | `0x84` | 6 DPI kademesi oku | Set `[07, 84, ...]` → 10ms → Get → `B2..B7` = 6 DPI kodu |
| Oku | `0x86` | Fire Speed oku | Set `[07, 86, ...]` → 10ms → Get → `raw = (B3<<8)\|B2`, `ms = min(raw,30)*10` |

### 2.1 Tam Apply Sekansı
1. `SetFeature(0xF5)` + 50 ms bekle
2. Atanmış her makro için `WriteMacro(slot, 288B)` (her 32B parça: `SetFeature(0x07)` + 10ms + `SetOutputReport(33B)` + 50ms) + 50 ms bekle
3. `WriteKeyMap(64B)` (2 × 32B parça: `SetFeature(0x05)` + 10ms + `SetOutputReport(33B)` + 50ms) + 50 ms bekle
4. `SetFeature(0x03, ledMode)` + 20 ms bekle
5. `SetFeature(0x04, dpi[0..5])` + 50 ms bekle
6. `SetFeature(0x01, pollingRate)` + 20 ms bekle
7. `SetFeature(0x06, fireSpeed/10)` + 20 ms bekle
8. `SetFeature(0x02, stage, stage)` (Aktif DPI kademesi) + 20 ms bekle
9. `SetFeature(0xFA)` (Commit) + 250 ms bekle

**Önemli (cihaz üzerinde doğrulandı):** `0x02` komutu `stage ∈ 0..5` değerini (`0` = Kırmızı, `1` = Yeşil, `2` = Mavi, `3` = Pembe, `4` = Sarı, `5` = Turkuaz) farenin aktif DPI kademesi olarak seçer. `0x04` (DPI tablosu) sonrasında `0x02` gönderilmezse cihaz varsayılan olarak Kademe 2 / Yeşil'e döner; gönderildiğinde seçili kademeye geçer ve sonraki uygulamalarda da o kademede kalır. Anahtar ve makro adımları (2, 3) yalnızca tuş haritası yazımı istendiğinde uygulanır.

---

## 3. Fiziksel Tuşlar ve Tuş Atama Tablosu (64 Bayt)


### 3.1 Fiziksel Tuşlar ve Donanım Slot Eşlemesi
Toplam **6 yapılandırılabilir tuş** (slot `0..5`) vardır. 64 baytlık (`0x40`) tuş haritası 16 adet 32-bit little-endian kayıt içerir; ilk 6 slot kullanılır (UI tuş 3 ve 4 donanım slotunda yer değiştirir):

| UI İndeksi | Ad | Donanım Slot İndeksi | Bayt Ofseti | Fabrika Varsayılanı (`funcId` / 32-bit kod) |
|---|---|---|---|---|
| 0 | Sol Tık (Left) | 0 | `0x00` | `0x01` / `0x00F00001` |
| 1 | Sağ Tık (Right) | 1 | `0x04` | `0x02` / `0x00F10001` |
| 2 | Orta Tık (Middle) | 2 | `0x08` | `0x04` / `0x00F20001` |
| 3 | İleri (Forward) | **4** | `0x10` | `0x08` / `0x00F40001` |
| 4 | Geri (Backward) | **3** | `0x0C` | `0x10` / `0x00F30001` |
| 5 | DPI Tuşu | 5 | `0x14` | `0x8B` / `0x00030007` (DPI Cycle) |

*(Kural: En az bir tuş Sol Tık (`0x01` / `0x00F00001`) olarak atanmış olmalıdır.)*

### 3.2 32-bit Tuş Fonksiyon Kodları (Little-Endian `[B0, B1, B2, B3]`)

#### Temel Fare ve DPI (`funcId` → 32-bit kod)
| Kategori | `funcId` | Ad | 32-bit Kod (LE) |
|---|---|---|---|
| Basic | `0x01` | Left Click | `0x00F00001` |
| Basic | `0x02` | Right Click | `0x00F10001` |
| Basic | `0x04` | Middle Click | `0x00F20001` |
| Basic | `0x10` | Backward | `0x00F30001` |
| Basic | `0x08` | Forward | `0x00F40001` |
| Basic | `0x0B` | Scroll Up | `0x00010004` |
| Basic | `0x16` | Scroll Down | `0x00020004` |
| Basic | `0x8D` | DPI+ | `0x00010007` |
| Basic | `0x8A` | DPI- | `0x00020007` |
| Basic | `0x8B` | DPI Cycle | `0x00030007` |
| Basic | `0x8F` | Fire (Rapid/Double) | `0x0218F00A` |
| Basic | `0x13` | Disable / Custom | `0x00000000` |

#### Tuş Kombinasyonu (`Singlecomb`, `funcId = 0x05`)
- `B0 = 0x00` (Klavye tipi)
- `B1 = modifierMask`: `0x01` = Ctrl, `0x02` = Shift, `0x04` = Alt, `0x08` = Win (bit-OR)
- `B2 = hidUsageId`: USB HID Keyboard Usage ID (`0x04`–`0x65`)
- `B3 = 0x00`
- **Not:** Cihaz bu atamayı tek vuruş (bas+bırak) olarak çalıştırır; düğme basılı tutulsa da tuş basılı kalmaz (makro, gecikme ve döngü modu denemeleriyle de aşılamadı). Gerçek basılı tutma için uygulama bu düğmelere normal fare işlevini yazar ve tuşu `havit-hold` yardımcısıyla üretir.
- Örnekler (Gelişmiş Kısayollar):
  - `0x40` Cut (Ctrl+X): `0x001B0100`, `0x41` Copy (Ctrl+C): `0x00060100`, `0x42` Paste (Ctrl+V): `0x00190100`
  - `0x43` Undo (Ctrl+Z): `0x001D0100`, `0x44` Select All (Ctrl+A): `0x00040100`, `0x45` Find (Ctrl+F): `0x00090100`
  - `0x46` New (Ctrl+N): `0x00110100`, `0x47` Print (Ctrl+P): `0x00130100`, `0x48` Save (Ctrl+S): `0x00160100`
  - `0x51` Close Window (Alt+F4): `0x003D0400`, `0x52` Lock PC (Win+L): `0x000F0800`, `0x54` Run (Win+R): `0x00150800`, `0x55` Show Desktop (Win+D): `0x00070800`
  - `0x7A` Win: `0x00000800`, `0x7B` Win+M: `0x00100800`, `0x7C` Alt+Tab: `0x002B0400`, `0x7D` Win+Q: `0x00140800`, `0x7E` Win+Numpad+: `0x00570800`, `0x7F` Win+Numpad-: `0x00560800`

#### Multimedya (`B0 = 0x03`, üst 16-bit = USB HID Consumer Usage ID)
- `0x20` Play/Pause: `0x00CD0003`, `0x21` Stop: `0x00B70003`, `0x22` Previous: `0x00B60003`, `0x23` Next: `0x00B50003`
- `0x25` Vol+: `0x00E90003`, `0x26` Vol-: `0x00EA0003`, `0x27` Mute: `0x00E20003`, `0x28` Media Player: `0x01830003`

#### Makro Ataması (`funcId = 0x06`)
- `B0 = 0x09` (Makro tip kodu)
- `B1 = 0x00`
- `B2 = macroSlotIdx` (`0, 1, 2, ...`, Apply sırasında atanan ardışık donanım slotu)
- `B3 = 0x00`
- 32-bit LE değer: `0x00000009 | (macroSlotIdx << 16)`

---

## 4. Donanım Makro Bellek Formatı (288 Bayt = `0x120`)


### 4.1 Transfer Yapısı
- Toplam tampon: **288 bayt (`0x120`)**, 9 adet 32 baytlık parça halinde gönderilir (`i = 0..8`).
- Her parça: `SetFeature([0x07, 0x07, 0x09, i, 0x20, macroSlotIdx, 0x00, 0x00])` → 10 ms → `SetOutputReport([0x07, chunk[0..31]])` → 50 ms.

### 4.2 4 Baytlık Başlık (`buf[0..3]`)
- `buf[0]`: `macroSlotIdx` (0, 1, 2, ...)
- `buf[1]`: `loopMode` ():
  - `0` = tuş bırakılana kadar döngü (düğme basılı kaldıkça makro tekrarlanır)
  - `1` = düğmeye tekrar basılana kadar döngü
  - `2` = belirtilen sayı kadar tekrarla (varsayılan)
- `buf[2]`: `loopCount & 0xFF` (`1..65533` / `0xFFFD`)
- `buf[3]`: `(loopCount >> 8) & 0xFF`

### 4.3 Olay Kayıtları (`buf[4..287]`, En Fazla 71 Kayıt = `0x47`)
Her kayıt 4 bayttır: `[flags, hidCode, delay0, delay1]`. Maksimum kayıt sayısı `71` (`4 + 71 * 4 = 288` bayt,).

- **Tuş/Fare Olayı**:
  - Basma (`0xC0` kaynak olayı): `flags = 0x00`, `hidCode` = tablosundan 8-bit kod
  - Bırakma (`0xE0` kaynak olayı): `flags = 0x80`, `hidCode` = tablosundan 8-bit kod
  - Desteklenen kodlar (113 giriş): Klavye `0x04..0x65`, Modifier `0xE0..0xE7`, Fare `0xF0` (Sol), `0xF1` (Sağ), `0xF2` (Orta).
- **Gecikme (`0xA0` kaynak olayı, `delay_ms` 24-bit)**:
  - Eğer ilk olay gecikmeyse: `flags = 0x04`, `hidCode = 0x00`, `val = delay_ms / 100`, `delay0 = val & 0xFF`, `delay1 = val >> 8`, sonra kayıt indeksi ilerler.
  - Aksi halde gecikme **bir önceki tuş/fare olayının** kaydına gömülür ve kayıt indeksi ilerler:
    - `0..1270 ms` (`0x4f6`): `flags |= 0x01`, `val = delay_ms / 5` (5 ms/tick), `delay0 = val & 0xFF`, `delay1 = val >> 8`
    - `1271..1310700 ms` (`0x13ffec`): `flags |= 0x02`, `val = delay_ms / 20` (20 ms/tick), `delay0 = val & 0xFF`, `delay1 = val >> 8`
    - `1310701..3276750 ms` (`0x31ffce`): `flags |= 0x05`, `val = delay_ms / 50` (50 ms/tick), `delay0 = val >> 8`, `delay1 = val & 0xFF` *(bu aralıkta yüksek bayt önce yazılır)*
    - `3276751..6553500 ms` (`0x63ff9c`): `flags |= 0x0A`, `val = delay_ms / 100` (100 ms/tick), `delay0 = val & 0xFF`, `delay1 = val >> 8`
  - **Önemli**: Her bas/bırak olayının ardından (gecikme yoksayılsa bile `delay_ms = 0` olarak) bir gecikme kaydı kodlanarak kayıt indeksi ilerletilir; aksi halde sonraki tuş olayı aynı slotun üzerine yazar.

---

## 5. DPI, Polling Rate, LOD, Fire Speed ve LED

### 5.1 DPI Kademeleri (Cmd `0x04` / Get `0x84`)
- 6 kademe (`d0..d5`).
- `raw == 0x00` → cihaz bunu "kapalı" saymaz; çok düşük bir DPI üretir (cihazda gözlendi). Uygulama kapalı kademeyi yazmaz; yerine en yakın açık kademenin değerini gönderir.
- `raw >= 1` → `DPI = (raw + 2) * 100` (`raw = (DPI / 100) - 2`, 300..12000+ DPI, 100 DPI adım).
- **Fabrika varsayılanları**: `0x06` (800), `0x0E` (1600), `0x16` (2400), `0x1E` (3200), `0x2E` (4800), `0x4E` (8000).

### 5.2 USB Polling Rate (Cmd `0x01` / Get `0x81`)
| Kod | Frekans | Aralık |
|---|---|---|
| `0x08` | 125 Hz | 8 ms |
| `0x04` | 250 Hz | 4 ms |
| `0x02` | **500 Hz (varsayılan)** | 2 ms |
| `0x01` | 1000 Hz | 1 ms |

### 5.3 Aktif DPI Kademesi (Cmd `0x02` / Get `0x82`)
- **Yazma (`0x02`)**: `B2 = stage`, `B3 = stage` (`stage ∈ 0..5`: `0` Kırmızı, `1` Yeşil, `2` Mavi, `3` Pembe, `4` Sarı, `5` Turkuaz). Apply sekansında `0x04` sonrasında gönderilir (bkz. 2.1).
- **Okuma (`0x82`)**: Farenin o anki fiziksel aktif DPI kademesini (`B2 ∈ 0..5`) döndürür.

### 5.4 Fire Speed (Cmd `0x06` / Get `0x86`)
- Varsayılan: `40 ms` (`0x28`).
- Yazma: `raw = min(ms / 10, 300)` (16-bit LE: `B2 = raw & 0xFF`, `B3 = raw >> 8`).
- Okuma: `ms = min(raw, 30) * 10` (10..300 ms).

### 5.5 LED Efektleri (Cmd `0x03` / Get `0x83`)
| Kod | Efekt Adı (`en.xml`) | Not |
|---|---|---|
| `0x00` | `Neon` | Fabrika varsayılanı |
| `0x01` | `Breathing` | |
| `0x02` | `Flicker` | |
| `0x03` | `Flow Water` | |
| `0x04` | `Ambilight` | |
| `0x05` | `Off` | |
