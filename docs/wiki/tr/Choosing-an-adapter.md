<!-- en: 080778ad -->
# Adaptör seçimi

Adaptör, aracın teşhis soketi ile bilgisayarınız veya telefonunuz arasındaki ara parçadır. Hangisinin uyacağı **araca** ve
kullanmak istediğiniz **cihaza** bağlıdır.

## Kısa cevap

| Aracınız | Uygun olan |
|---|---|
| Neredeyse her araç: Avrupa'da 2001'den itibaren benzinli, 2004'ten itibaren dizel, ABD'de 1996'dan itibaren, [Japonya, Çin ve Kore](Vehicles-and-coverage.md#japan-china-and-korea) birkaç yıl sonra | USB, Bluetooth veya Wi-Fi ile bir **ELM327** adaptörü ya da bir **OBDLink** |
| Yaklaşık 1990 ile 2004 arası VW, Audi, Seat ve Skoda | bir **KKL kablosu** (VAG 409.1), tercihen FTDI çipli: tüm kontrol ünitelerine ulaşır |
| F serisinden itibaren BMW ve Mini (yaklaşık 2008) | bir ELM327 adaptörü ya da tüm kontrol üniteleri için bir **ENET kablosu** |
| BMW E serisi, K-hattı üzerindeki kontrol üniteleri için | K-hattı konumunda bir **K+DCAN kablosu**, bkz. [Eski VW ve BMW araçlar](Older-VW-and-BMW-cars.md) |
| Kamyonlar ve otobüsler | SAE J1939 bilen bir adaptör ya da ham bir CAN arayüzü |

| Cihazınız | Ne çalışır |
|---|---|
| Windows | bu sayfadaki her şey |
| Linux, macOS | J2534 dışında her şey; macOS'ta USB, Wi-Fi veya Bluetooth LE tercih edin |
| Android | Wi-Fi, klasik Bluetooth, Bluetooth LE ve OTG kablosuyla USB adaptörleri; OTG adaptörüyle KKL kablosu yalnızca okuma için (0.36 ile yeni, henüz bir araçta denenmedi), CAN arayüzleri ve ENET yalnızca Wi-Fi üzerinden |
| iPhone, iPad | **yalnızca Bluetooth LE ve Wi-Fi** adaptörleri, Wi-Fi üzerinden CAN arayüzleri ve ENET de dahil, ayrıca OBDLink MX+ |

Tam tablo [Adaptörler ve sistemler](Adapters-and-systems.md) sayfasındadır.

## ELM327: USB, Bluetooth, yoksa Wi-Fi mi?

- **USB** en güvenilir olanıdır: eşleştirme ve kablosuz bağlantı yoktur. Dizüstü bilgisayar için ilk tercih.
- **Bluetooth LE** eşleştirme gerektirmez ve iPhone'un her uygulamaya açtığı tek Bluetooth türüdür.
- **Klasik Bluetooth**, ucuz fişlerin çoğunda bulunan türdür. Bir kez PIN ile eşleştirilir, PIN genellikle `1234` veya
  `0000` olur.
- **Wi-Fi** sürücü gerektirmeden her yerde çalışır, ama cihaz adaptörün ağındayken internete bağlanamaz.

## Klonlara dikkat

Birçok ucuz adaptör sürüm 1.5 veya 2.1 olduğunu söyler, ama yalnızca çok daha eski bir sürümün komutlarını bilir. Motor
için bu çoğu zaman yeterlidir. Tuhaf bir şey olduğunda Profesyonel moddaki **Adaptör** sayfası sizinkinin gerçekte neler
yapabildiğini test eder: adaptörün *bildirdiği* ile *davranışını* karşılaştırır. Caruspex adaptöre asla bir şey yazmaz.

<img src="../screenshot-adapter.png" alt="Bildirilen sürümü gerçek sürümle karşılaştıran adaptör testi" width="700">

## OBDLink ne zaman parasına değer

OBDLink adaptörlerinde, bir ELM327'nin bildiği her şeyi ve daha fazlasını bilen bir STN çipi vardır. Caruspex onunla tek
seferde 6 yerine 24'e kadar canlı değer sorar; bazı modeller Ford'un (MS-CAN) ve General Motors'un (SW-CAN) ek gövde
ağlarına da ulaşır.

> iPhone'da TestFlight sürümü **OBDLink MX+** kullanabilir, ama bu gerçeğiyle henüz denenmedi. **OBDLink LX, Caruspex'te iPhone ile çalışmaz**, çünkü klasik Bluetooth kullanır. OBDLink CX ise Bluetooth LE kullanır.

## Ne çalışmaz

- Kendi yazılımı olan "HEX-USB" arayüzleri: K-hattını olduğu gibi geçirmezler.
- K+DCAN kablolarının D-CAN modu. Caruspex bu kabloların yalnızca K-hattı modunu kullanır.

Sırada: [İlk bağlantı](First-connection.md).
