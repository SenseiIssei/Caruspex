<!-- en: 03184d66 -->
# İlk bağlantı

Araca, bir [adaptöre](Choosing-an-adapter.md) ve yaklaşık beş dakikaya ihtiyacınız var. Yakında araç yok mu?
[Demo aracı](Demo-car.md) kullanın.

## Adım adım

1. **Soketi bulun.** Sürücünün uzanabileceği bir yerdedir, genellikle direksiyon kolonunun yakınında, gösterge panelinin
   altında. Kurulum yardımcısı bir çizim gösterir; {{sockets}} model nesli için tam yerini bilir.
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
| Bluetooth LE | Arayın ve seçin. Eşleştirme yoktur, OBDLink CX hariç: o, yeni bir cihazı yalnızca takıldıktan sonraki ilk beş dakikada kabul eder. |
| Klasik Bluetooth | Bilgisayarda önce sistem ayarlarından eşleştirin, PIN genellikle `1234` veya `0000` olur. |
| Wi-Fi | Önce adaptörün ağına bağlanın. Çoğu, önceden ayarlı olan `192.168.0.10` adresini ve `35000` portunu kullanır. |
| ENET veya DoIP | Kabloyu takın, otomatik bir adres için bir dakikaya kadar bekleyin, **Ağ kablosu** seçin ve alanı boş bırakın. |
| CAN arayüzü | **CAN arayüzü** seçin, cihazı ve 500 kbit/s hızını belirleyin. |
| KKL kablosu | Profesyonel modda kendi sayfaları vardır, bkz. [Eski VW ve BMW araçlar](Older-VW-and-BMW-cars.md). |

## Bağlandıktan sonra ne olur

Caruspex VIN'i okur ve bunun hangi araç olduğunu söyler. Birden fazla model uyuyorsa sorar. Araç
[garajda](Garage-and-backup.md) kendi kaydını alır; Caruspex adaptörü, portu ve protokolü hatırlar, böylece bir dahaki
sefer daha hızlı olur.

Sonra ana sayfada **Her şeyi oku** düğmesine basın. Aracı, arızalarını ve tüm kontrol ünitelerini sırayla okur. Yalnızca
okur, hiçbir şeyi değiştirmez. Sonunda bir test raporu oluşturabilirsiniz; raporda VIN ve plaka yer almaz.

## İyi sonraki adımlar

- [Arızalar ve yapılacaklar](Faults-and-what-to-do.md)
- [Sağlık kontrolü](Health-check.md)
- [Uygulamada yol bulma](Finding-your-way-around.md)

## Bağlanmıyorsa

Caruspex, o ana kadar neleri tespit ettiğini gösteren kısa bir kontrol listesi sunar. En sık nedenler kapalı kontak, eksik
bir USB sürücüsü ve adaptörü tutan başka bir programdır. Ayrıntılar [Sorun giderme](Troubleshooting.md) sayfasında.
