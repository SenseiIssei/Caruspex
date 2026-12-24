<!-- en: 46830762 -->
# Adaptörler ve sistemler

## Ne nerede çalışır

| Adaptör | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| USB üzerinden ELM327 veya OBDLink | evet | evet | evet | evet, OTG kablosuyla | hayır |
| Bluetooth LE | evet | evet | evet | evet | evet |
| Klasik Bluetooth | evet | evet | yalnızca macOS bir seri port sunarsa | evet | hayır |
| Wi-Fi | evet | evet | evet | evet | evet |
| KKL ve K+DCAN kablosu (K-hattı) | evet | evet | evet | hayır | hayır |
| ENET kablosu (BMW, Mini), DoIP | evet | evet | evet | hayır | hayır |
| SLCAN çubukları | evet | evet | evet | hayır | hayır |
| SocketCAN | hayır | evet | hayır | hayır | hayır |
| J2534 PassThru | evet | hayır | hayır | hayır | hayır |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Bilinen sınırlar

- **iPhone'da OBDLink MX+ ve LX**: mümkün değil. Klasik Bluetooth kullanırlar ve Apple bunu yalnızca onaylı üreticilere açar.
- **K+DCAN**: yalnızca K-hattı modu, D-CAN değil.
- **CAN FD**: yalnızca SocketCAN ve J2534 üzerinden.
- **J2534**: simüle bir sürücüye karşı test edildi, henüz gerçek bir cihazla değil.
- **OBDLink**: bir tanesi adaptör testini geçti. Toplu istekler ve ek ağlar henüz bir araçta doğrulanmadı.
- **Aynı anda birkaç program**: bir adaptör yalnızca birine hizmet eder. Diğer teşhis programlarını ve telefon
  uygulamalarını kapatın.
