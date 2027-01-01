<!-- en: bf9a6848 -->
# Telefonlar ve tabletler

Telefon uygulaması, küçük ekranlara uygun bir düzenle bilgisayardakiyle aynı programdır. Android uygulaması Bluetooth üzerinden birkaç gerçek aracı
okudu, bkz. [Test edilen araçlar](Tested-cars.md). iPhone uygulaması şimdiye kadar Bluetooth LE üzerinden **tek bir gerçek araca** bağlandı. Bu yüzden
her rapor işe yarar.

## Android

64 bit ARM cihazda Android 8 veya üzerini gerektirir. [Kurulum](Installation.md#android) sayfasında anlatıldığı gibi kurun.

| Çalışan | Çalışmayan |
|---|---|
| Wi-Fi, klasik Bluetooth, Bluetooth LE | USB girişindeki CAN arayüzleri |
| OTG kablosuyla USB adaptörleri (FTDI, CH340, CP210x, PL2303) | ağ kabloları (ENET, DoIP) |
| OTG adaptörüyle KKL kabloları, yalnızca okuma (0.36 ile yeni, henüz bir araçta denenmedi) | BMW için K+DCAN kabloları |
| Kendi Wi-Fi'si olan CAN arayüzleri (SLCAN, GVRET) ve ENET adaptörleri | arka planda ölçüm, iki istisnayla, aşağıya bakın |
| demo araç ve kayıtlar | |

- **İzin**: Android 12 ve üzeri *yakındaki cihazlar* için erişim izni ister. İzin olmadan hiçbir Bluetooth adaptörüne
  ulaşılamaz. Reddettiyseniz uygulamanın Android ayarlarından izin verin.
- **Konum**: Android 11'e kadar sistem, yeni Bluetooth cihazlarını yalnızca uygulama konumu kullanabiliyorsa ve konum
  açıksa gösterir. Caruspex nerede olduğunuzu okumaz. Önceden eşleştirilmiş adaptörler konum olmadan çalışır.
- **Wi-Fi adaptörlerinde** internet yoktur. Android bağlı kalınsın mı diye sorarsa evet deyin.
- **Arka planda**: başlatılmış bir [yolculuk bilgisayarı](Live-values.md#more-measuring-pages) ve
  [kalibrasyon](Garage-and-backup.md#calibration), başka bir uygulamaya geçtiğinizde veya ekranı kapattığınızda devam eder. Sessiz bir
  bildirim bunu gösterir. Diğer tüm sayfalar durur. Ayarlardaki **Arka planda çalışmaya devam et** bunu kapatır.
- **Dosyalar**: kayıtlar ve günlükler uygulamanın kendi belge klasöründedir. Raporlar HTML sayfalarıdır.
- **Güncellemeler**: uygulama yeni bir sürüm olduğunu gösterir ve tarayıcı APK'yı indirir; yüklemek için dosyayı açın.

Wi-Fi üzerinden CAN arayüzleri ve ENET şimdiye kadar yalnızca simüle edilmiş cihazlarla denendi, hem Android'de hem iPhone'da.

## iPhone ve iPad

Uygulama [TestFlight](https://testflight.apple.com/join/R3R5avF2) üzerinden test ediliyor ve **henüz App Store'da değil**.

| Çalışan | Çalışmayan |
|---|---|
| Bluetooth LE adaptörleri, örneğin Vgate iCar Pro BLE, LE'li vLinker, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (bu, bir araçta doğrulandı) | klasik Bluetooth: PIN'li ucuz fişler, **OBDLink LX** |
| Wi-Fi adaptörleri | USB, KKL ve ağ kabloları, kablolu CAN arayüzleri |
| Kendi Wi-Fi'si olan CAN arayüzleri (SLCAN, GVRET) ve ENET adaptörleri | |
| demo araç ve kayıtlar | |
| OBDLink MX+, gerçeğiyle henüz denenmedi, aşağıya bakın | |

- iOS bir kez **Bluetooth** ve bir kez **yerel ağ** için izin ister. Adaptöre göre ikisi de gerekir.
- **Wi-Fi üzerinden ENET**: aracın adresini yazın. iPhone'da bir uygulama onu bulmak için ağı tarayamaz.
- Adaptörü iOS ayarlarından eşleştirmeyin. Bluetooth LE adaptörleri uygulamanın içinden bulunur. OBDLink CX ve
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) bağlanırken eşleştirme ister.
- İstisna **OBDLink MX+**: önce iPhone ayarlarında Bluetooth altında eşleştirin, sonra Caruspex'te arayın. TestFlight sürümü onu kullanabilir, ama gerçek bir MX+ ile henüz kimse denemedi. Fork'lar ve kendi derlediğiniz sürümler onu kullanamaz, bunun için OBDLink'e kendiniz sormanız gerekir.
- Dosyalar, Dosyalar uygulamasında "iPhone'umda", "Caruspex" altındadır.

## Teste yardım etme

[Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) ve
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes) için beş dakikalık birer test formu vardır.
