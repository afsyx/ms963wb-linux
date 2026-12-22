<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Notlar: belirsizlikler ve seçilen yorumlar

1. **Tuş haritası başlığındaki `len` baytı.** Tabloda `[07, 05, 02, idx, len, ...]` yazıyor ama değeri verilmemiş.
   Makro başlığıyla (`0x20`) aynı biçimde parça uzunluğu sayıldı: `len = 0x20`.

2. **Paket işlevlerinde sınırlama.** `polling_packet`, `led_packet`, `active_stage_packet`, `fire_packet` ve
   `dpi_packet` 7.3'teki sınırlamaları kendileri uygular (polling geçersizse 2, LED 5'i aşarsa 0, kademe en çok 5,
   fire `min(ms/10, 300)`, DPI `1..255` sıkıştırması). `build_sequence` LED'i önce denetlediği için orada geçersiz LED
   hata verir; sınırlama yalnız işlev doğrudan çağrıldığında etkilidir. Aktif kademe ve polling için 7.5'te denetim
   olmadığından bu değerler hata vermeden sınırlanır.

3. **Durum okumada doğrulama zamanı.** Polling, kademe ve LED değeri ilgili sorgu biter bitmez denetlenir; geçersizse
   sonraki sorgular yapılmadan hata döner. Belge yalnızca "kısmi sonuç verilmez" dediği için bu, gereksiz USB trafiğini
   önleyen yorum olarak seçildi.

4. **8 bayttan uzun yanıt.** Belge yalnız 7 baytlık ve kısa yanıtları tanımlıyor. Uzun yanıtın ilk 8 baytı kullanılır.
   Yanıtın `B0` baytının `0x07` olup olmadığı denetlenmez.

5. **Yeniden okuma beklemesi.** 20 ms yalnızca iki okuma arasında beklenir; 4. eşleşmeyen okumadan sonra beklenmez.

6. **Fire okuma.** `ms = min(raw, 30) * 10` formülü olduğu gibi uygulandı; `raw = 0` için sonuç 0 ms olur (belgede
   "10..300 ms" aralığı geçse de formül 0 verir). Yazımda üst sınır 300 (3000 ms) iken okumada 30'dur; belgeye uyuldu.

7. **Döngü sayısı.** Belgede `1..65533` aralığı geçiyor ancak 7.6 yalnızca "16 bit, küçük bayt önce" diyor. Değer
   olduğu gibi yazılır, sınırlanmaz.

8. **Makro sığma denetimi (7.5 madde 5).** Yalnız düğmelere atanmış (gönderilecek) makrolar denetlenir; listede olup
   hiçbir düğmeye atanmamış makrolar yok sayılır. Aynı kimliğe sahip birden çok makro varsa ilki kullanılır.

9. **Bağımsız gecikme ve kayıt sınırı.** Baştaki bağımsız `0x04` kaydı da 71 kayıttan birini kullanır. Baştaki bağımsız
   gecikmeyi izleyen gecikmeler, araya bas/bırak girmedikçe yok sayılır.

10. **Makro çözmede `buf[0]`.** Slot baytı çözmede kullanılmaz (`Macro` yapısında slot alanı yok). Çözülen her bas/bırak
    kaydı ardından bir `Delay` olayı üretir (0 ms dahil); bu yüzden kodla-çöz turu, gecikmesiz olaylara `Delay(0)` ekler.

11. **`hardware_slot` aralık dışı.** `0..5` dışındaki indeksler olduğu gibi döndürülür.

12. **`key_from_name`.** Yalnız tablodaki adlar, büyük/küçük harf duyarlı tam eşleşmeyle tanınır. `HID_0X..` biçimindeki
    adlar koda çevrilmez.

13. **Sıfırlanmış DPI tablosu (7.10).** 30 saniyelik yeniden yazma politikası uygulamaya aittir. Kitaplık yalnızca
    `RESET_DPI_TABLE`, `is_reset_dpi_table` ve `DPI_REWRITE_MIN_INTERVAL_MS` sağlar.

14. **USB taşıması (7.9).** Denetim aktarımı ve sürücü ayırma işleri `Transport` uygulamasına aittir. Yardımcı olarak
    `usb` modülünde istek sabitleri ve `w_value` işlevi bulunur. Ek olarak komut baytları `cmd` modülündedir.

15. **Bölüm 3.2'deki "Disable / Custom".** `funcId 0x13` için `custom_code` olduğu gibi yazılır; `ButtonBinding::new`
    ile 0'dır (7.8).

## Ek istek (ISTEK-2)

16. **Klavye tipi kodun tanımı.** 3.2'ye göre klavye tipi kod `B0 = 0x00` ve `B3 = 0x00` biçimindedir; `keyboard_combo`
    ikisini de arar. `B3 != 0` olan bir özel kod (`Disable` + `custom_code`) klavye tipi sayılmaz. Özel kod bu biçime
    uyuyorsa (ör. `0x00060100`) sonuç verir, çünkü fareye yazılacak kod klavye tipidir.

17. **Yalnız değiştirici veya yalnız tuş.** İstekte yalnız "ikisi de 0" durumu `None` olarak tanımlandığı için `Win`
    (`0x00000800`, tuş 0) `Some((0x08, 0))`, değiştiricisiz tuş `Some((0, tuş))` döner.

18. **Makro atamasında `keyboard_combo`.** Makro kodu ya `0x09` tipindedir ya da slotu bilinmediği için `0` olur; iki
    durumda da sonuç `None`. Bu yüzden işlev slot haritası almaz.

19. **Makro dosyası değer aralığı.** Tuş olaylarında değerin üst bitleri sessizce atılır (bölüm 8). Gecikme değeri
    dosyadan olduğu gibi alınır; 6553500 ms sınırı yalnız cihaz kodlamasında uygulanır (7.6). Dosyanın metin biçimi
    (`macros.ini` yapısı) belgede tanımlı olmadığı için yalnız olay düzeyindeki dönüşümler yazıldı; tür numaraları
    `FILE_KIND_*` sabitleri olarak da dışa açıldı.

20. **Fabrika aktif kademesi ve LOD.** `Settings::factory` istekteki değerleri kullanır (kademe 0, LOD 2). Belgedeki
    "`0x02` gönderilmezse cihaz Kademe 2 / Yeşil'e döner" notu cihazın yedek davranışıdır, fabrika ayarı olarak
    alınmadı.
