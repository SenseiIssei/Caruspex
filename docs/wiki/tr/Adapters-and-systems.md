<!-- en: 9e3b9051 -->
# Adaptörler ve sistemler

## Ne nerede çalışır

| Adaptör | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB üzerinden ELM327 veya OBDLink | evet | evet | evet | evet, OTG kablosuyla | hayır |
| Bluetooth LE | evet | evet | evet | evet | evet |
| Klasik Bluetooth | evet | evet | yalnızca macOS bir seri port sunarsa | evet | hayır |
| Wi-Fi | evet | evet | evet | evet | evet |
| KKL kablosu (K-hattı) | evet | evet | evet | yalnızca okuma, OTG kablosuyla | hayır |
| K+DCAN kablosu (K-hattı) | evet | evet | evet | hayır | hayır |
| ENET kablosu (BMW, Mini), DoIP | evet | evet | evet | hayır | hayır |
| Kendi Wi-Fi'si olan ENET adaptörü | evet | evet | evet | evet | evet |
| USB üzerinden SLCAN ve GVRET | evet | evet | evet | hayır | hayır |
| Wi-Fi üzerinden SLCAN ve GVRET | evet | evet | evet | evet | evet |
| candleLight çubukları (CANable, CANtact) | evet, sürücü gerekmeden | SocketCAN olarak | evet, sürücü gerekmeden | hayır | hayır |
| SocketCAN | hayır | evet | hayır | hayır | hayır |
| J2534 PassThru | evet | hayır | hayır | hayır | hayır |
| OpenDIAG adaptörü (USB veya Bluetooth LE) | evet | evet | evet | evet, OTG kablosuyla | yalnızca Bluetooth LE |
| Üreticinin sürücüsüyle PEAK PCAN, Kvaser | evet | SocketCAN olarak | hayır | hayır | hayır |

"Evet", Caruspex'in desteklediği anlamına gelir. Bir araçla gerçekte neyin denendiği
[Test edilen araçlar](Tested-cars.md) sayfasındadır.

## Her biri neler yapabilir

| Adaptör | Motor (OBD-II) | Tüm kontrol üniteleri | Eski VW grubu araçlar | Hız |
|---|---|---|---|---|
| ELM327 | evet | yaklaşık 2008'den itibaren çoğu araç | hayır | orta |
| OBDLink (STN çipi) | evet | evet, bazıları Ford ve GM'nin gövde ağlarına da ulaşır | hayır | iyi |
| KKL kablosu | hayır | yaklaşık 1990 ile 2004 arası VW grubu | evet | yavaş, araç gibi |
| ENET, DoIP | evet | evet | hayır | çok iyi |
| CAN arayüzü | evet | evet, VW TP 2.0 dahil | yalnızca J2534 üzerinden | çok iyi |

## Her türü kurma

Web sitesinde her tür için sürücüler, ipuçları ve tipik sorunlarla bir sayfa vardır:

- [USB üzerinden ELM327](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [Bluetooth üzerinden](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [Wi-Fi üzerinden](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink ve STN çipleri](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL kablosu](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN kablosu](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET ve candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN çubukları önce dinler

SLCAN, GVRET ve candleLight çubukları başlangıçta yalnızca dinler. Caruspex veri yolunda duyduğu bit hızını alır ve onu
öğrenmeden hiçbir şey göndermez. Bu, kamyonlar için de geçerlidir.

- Veri yolu sessizse otomatik arama hiçbir şey göndermez ve bunu söyler. **500 kbit/s ile bağlan** düğmesi ise araca,
  neredeyse bütün araçların kullandığı hızda sorar.
- J2534, PCAN, Kvaser ve SocketCAN bunu burada yapamaz. Seçtiğiniz bit hızıyla açılırlar.

## WiCAN ve WiCAN PRO

Wi-Fi üzerinden WiCAN PRO kutudan çıktığı haliyle çalışır: ağına bağlanın ve Caruspex'teki adresi olduğu gibi bırakın. WiCAN'de
ise kendi ayarlarındaki protokol `elm327` olmalıdır.

Bluetooth LE ikisinde de yeniyken kapalıdır ve birkaç adım daha gerektirir:

1. Adaptörün ayarlarından Bluetooth'u açın. WiCAN PRO, sizin belirlediğiniz altı haneli bir parola ister.
2. WiCAN PRO'da ayrıca aynı yerde OBD çipi ile Bluetooth arasında bir bağlantı ekleyin.
3. Bağlanırken cihazınız bu altı haneyi sorar. Onlar olmadan adaptör cevap vermez. WiCAN PRO yeni bir cihazı yalnızca
   Bluetooth açıldıktan veya düğmesine basıldıktan sonraki beş dakika içinde kabul eder.

iPhone'da ve bilgisayarda Caruspex bu haneleri 30 saniyeye kadar bekler. Adımlar
[üreticinin kılavuzundan](https://docs.meatpi.com/) alınmıştır. Bunu gerçek bir WiCAN ile denemedim.

## Bilinen sınırlar

- **iPhone'da OBDLink MX+**: yalnızca TestFlight sürümüyle ve gerçeğiyle henüz denenmedi, bkz. [Telefonlar ve tabletler](Phones-and-tablets.md#iphone-and-ipad).
- **iPhone'da OBDLink LX**: mümkün değil. Klasik Bluetooth kullanır ve Apple bunu yalnızca onaylı adaptörlere açar.
- **K+DCAN**: yalnızca K-hattı modu, D-CAN değil.
- **CAN FD**: yalnızca SocketCAN, J2534 ve candleLight üzerinden.
- **Wi-Fi üzerinden candleLight, GVRET ve ENET**: yalnızca simüle edilmiş cihazlarla denendi, gerçek cihazlarla denenmedi.
- **Android telefonda KKL kablosu**: henüz bir telefonda veya araçta denenmedi, bu yüzden yalnızca okur.
- **J2534**: simüle bir sürücüye karşı test edildi, henüz gerçek bir cihazla değil.
- **OBDLink**: bir tanesi adaptör testini geçti. Toplu istekler ve ek ağlar henüz bir araçta doğrulanmadı.
- **Aynı anda birkaç program**: bir adaptör yalnızca birine hizmet eder. Diğer teşhis programlarını ve telefon
  uygulamalarını kapatın.
