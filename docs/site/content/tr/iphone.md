# iPhone ve iPad'de Caruspex

Uygulama ücretsizdir ve Apple'ın TestFlight'ı üzerinden test ediliyor. Henüz App Store'da değil.

[TestFlight'ta katıl](https://testflight.apple.com/join/R3R5avF2)

## Nasıl edinilir

1. Apple'ın ücretsiz uygulaması [TestFlight](https://apps.apple.com/app/testflight/id899247664)'ı yükleyin. Caruspex için iOS 15 veya daha yenisi gerekir.
2. [Daveti](https://testflight.apple.com/join/R3R5avF2) aynı cihazda açın ve Caruspex'i oradan yükleyin.
3. Caruspex'i başlatın. Yerleşik demo araç adaptörsüz çalışır.

Yeni sürümler TestFlight üzerinden gelir. Her test sürümü 90 gün çalışır.

## Hangi adaptörler çalışır

| Çalışır | Çalışmaz |
|---|---|
| Bluetooth LE, örneğin Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Klasik Bluetooth: PIN'li ucuz adaptörler, OBDLink LX |
| Wi-Fi adaptörleri | USB, KKL ve ağ kabloları |
| OBDLink MX+, gerçeğiyle henüz denenmedi, aşağıya bakın | |

iOS bir kez Bluetooth, bir kez de yerel ağ için izin ister. Adaptöre göre Caruspex bunlardan birine ihtiyaç duyar.

Adaptörü iOS ayarlarında eşleştirmeyin, Caruspex onu kendisi bulur. Yalnızca OBDLink CX ve WiCAN eşleştirme ister.

İstisna **OBDLink MX+**: önce iPhone ayarlarında Bluetooth altında eşleştirin, sonra Caruspex'te arayın. TestFlight sürümü onu kullanabilir, ama gerçek bir MX+ ile henüz kimse denemedi. Fork'lar ve kendi derlediğiniz sürümler onu kullanamaz, bunun için OBDLink'e kendiniz sormanız gerekir.

Uygulama şimdiye kadar bir iPhone ile gerçek bir araca Bluetooth LE üzerinden bağlandı. Bir [test raporu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) herkese yardımcı olur, bir şey çalışmadığında da.
