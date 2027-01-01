<!-- en: 3b5147e8 -->
# İlk bağlantı

Araca, bir [adaptöre](Choosing-an-adapter.md) ve yaklaşık beş dakikaya ihtiyacınız var. Yakında araç yok mu?
[Demo aracı](Demo-car.md) kullanın.

## Adım adım

1. **Soketi bulun.** Sürücünün uzanabileceği bir yerdedir, genellikle direksiyon kolonunun yakınında, gösterge panelinin
   altında. Kurulum yardımcısı bir çizim gösterir; {{sockets}} model nesli için tam yerini bilir. Çizim her zaman direksiyonu solda olan bir
   araç gösterir. Sizinki sağdaysa o tarafa bakın.
2. **Adaptörü takın.**
3. **Kontağı açın.** Motor çalışabilir ama çalışması gerekmez.
4. Caruspex'te **Bağlan** sayfasını açın ve **Adaptörleri ara** düğmesine basın. Caruspex USB ve Bluetooth'ta bulduklarını
   listeler.
5. **Adaptörünüze tıklayın.** Caruspex aracın protokollerini sırayla dener.

<img src="../screenshot-connect.png" alt="Bağlan sayfası" width="700">

İlk açılışta bir yardımcı sizi aynı adımlardan geçirir. Her adım atlanabilir; yardımcı ayarlardan ve Bağlan sayfasından
yeniden açılabilir.

## Adaptör türüne göre

| Adaptör | Ne yapmalı |
|---|---|
| USB | Bilgisayara takın; portu otomatikte bırakın. |
| Bluetooth LE | Arayın ve seçin. Eşleştirme yoktur, iki istisna dışında: OBDLink CX yeni bir cihazı yalnızca takıldıktan sonraki ilk beş dakikada kabul eder, [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) ise altı hane sorar. |
| Klasik Bluetooth | Bilgisayarda önce sistem ayarlarından eşleştirin, PIN genellikle `1234` veya `0000` olur. iPhone'da bu yalnızca OBDLink MX+ ile çalışır, bkz. [Telefonlar ve tabletler](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Önce adaptörün ağına bağlanın. Çoğu, önceden ayarlı olan `192.168.0.10` adresini ve `35000` portunu kullanır. Olduğu gibi bırakırsanız Caruspex bu ağdaki bilinen diğer adresleri de dener. |
| ENET veya DoIP | Kabloyu takın, otomatik bir adres için bir dakikaya kadar bekleyin, **Ağ kablosu** seçin ve alanı boş bırakın. |
| Kendi Wi-Fi'si olan ENET | Ağına bağlanın. Telefonda **Wi-Fi üzerinden ENET**, bilgisayarda **Ağ kablosu** seçin. iPhone'da aracın adresini yazın. |
| CAN arayüzü | **CAN arayüzü** seçin, cihazı ve 500 kbit/s hızını belirleyin. [Bazı çubuklar](Adapters-and-systems.md#can-sticks-listen-first) önce dinler ve aracın bit hızını alır. |
| Wi-Fi'li CAN arayüzü | Ağına bağlanın, **Wi-Fi üzerinden CAN arayüzü** seçin ve adresi kontrol edin. Çoğu `192.168.4.1:23` kullanır. |
| KKL kablosu | Profesyonel modda kendi sayfaları vardır, bkz. [Eski VW ve BMW araçlar](Older-VW-and-BMW-cars.md). |

Caruspex bir Bluetooth cihazının adını tanımıyorsa, bunun sizin OBD adaptörünüz olup olmadığını sorar. Yalnızca sokete takılı
olan oysa evet deyin. Listede yakındaki lambalar ve yazıcılar da bulunabilir.

## Bağlandıktan sonra ne olur

Caruspex VIN'i okur ve bunun hangi araç olduğunu söyler. Birden fazla model uyuyorsa sorar. Araç
[garajda](Garage-and-backup.md) kendi kaydını alır, [VIN olmadan](Garage-and-backup.md#cars-without-a-vin) da; Caruspex
adaptörü, portu ve protokolü hatırlar, böylece bir dahaki sefer daha hızlı olur.

Sonra ana sayfada **Her şeyi oku** düğmesine basın. Aracı, arızalarını ve tüm kontrol ünitelerini sırayla okur. Yalnızca
okur, hiçbir şeyi değiştirmez. Bir adım yanıt alamazsa bir süre sonra sıradakine geçer. Sonunda bir test raporu oluşturabilirsiniz; raporda VIN ve plaka yer almaz.

## İyi sonraki adımlar

- [Arızalar ve yapılacaklar](Faults-and-what-to-do.md)
- [Sağlık kontrolü](Health-check.md)
- [Uygulamada yol bulma](Finding-your-way-around.md)

## Bağlanmıyorsa

Caruspex, o ana kadar neleri tespit ettiğini gösteren kısa bir kontrol listesi sunar. En sık nedenler kapalı kontak, eksik
bir USB sürücüsü ve adaptörü tutan başka bir programdır. Ayrıntılar [Sorun giderme](Troubleshooting.md) sayfasında.
