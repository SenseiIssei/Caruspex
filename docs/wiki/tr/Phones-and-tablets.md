<!-- en: 0dab13ce -->
# Telefonlar ve tabletler

Telefon uygulaması, küçük ekranlara uygun bir düzenle bilgisayardakiyle aynı programdır. **Ne Android ne de iPhone
uygulaması henüz gerçek bir araçta gerçek bir adaptörle doğrulandı**, bu yüzden her rapor işe yarar.

## Android

64 bit ARM cihazda Android 7 veya üzerini gerektirir. [Kurulum](Installation.md#android) sayfasında anlatıldığı gibi kurun.

| Çalışan | Çalışmayan |
|---|---|
| Wi-Fi, klasik Bluetooth, Bluetooth LE | KKL kabloları ve CAN arayüzleri |
| OTG kablosuyla USB adaptörleri (FTDI, CH340, CP210x, PL2303) | ağ kabloları (ENET, DoIP) |
| demo araç ve kayıtlar | arka planda ölçüm |

- **İzin**: Android 12 ve üzeri *yakındaki cihazlar* için erişim izni ister. İzin olmadan hiçbir Bluetooth adaptörüne
  ulaşılamaz. Reddettiyseniz uygulamanın Android ayarlarından izin verin.
- **Konum**: Android 11'e kadar sistem, yeni Bluetooth cihazlarını yalnızca uygulama konumu kullanabiliyorsa ve konum
  açıksa gösterir. Caruspex nerede olduğunuzu okumaz. Önceden eşleştirilmiş adaptörler konum olmadan çalışır.
- **Wi-Fi adaptörlerinde** internet yoktur. Android bağlı kalınsın mı diye sorarsa evet deyin.
- **Dosyalar**: kayıtlar ve günlükler uygulamanın kendi belge klasöründedir. Raporlar HTML sayfalarıdır.
- **Güncellemeler**: uygulama yeni bir sürüm olduğunu gösterir ve sürümler sayfasını açar.

## iPhone ve iPad

Uygulama TestFlight üzerinden test ediliyor ve **henüz App Store'da değil**.

| Çalışan | Çalışmayan |
|---|---|
| Bluetooth LE adaptörleri, örneğin Vgate iCar Pro BLE, LE'li vLinker, OBDLink CX, Veepeak BLE | klasik Bluetooth: PIN'li ucuz fişler, **OBDLink MX+ ve LX** |
| Wi-Fi adaptörleri | USB, KKL ve ağ kabloları, CAN arayüzleri |
| demo araç ve kayıtlar | |

- iOS bir kez **Bluetooth** ve bir kez **yerel ağ** için izin ister. Adaptöre göre ikisi de gerekir.
- Adaptörü iOS ayarlarından eşleştirmeyin. Bluetooth LE adaptörleri uygulamanın içinden bulunur. Yalnızca OBDLink CX
  eşleştirme ister.
- Dosyalar, Dosyalar uygulamasında "iPhone'umda", "Caruspex" altındadır.

## Teste yardım etme

[Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) ve
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes) için beş dakikalık birer test formu vardır.
