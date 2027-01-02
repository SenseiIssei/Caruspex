<!-- en: 8d2e8137 -->
# Kontrol üniteleri

Bir araçta birçok küçük bilgisayar vardır. Basit bir okuyucu yalnızca motora sorar. **Tüm kontrol üniteleri** sayfası
(Profesyonel mod) ulaşabildiği her birine sorar: ABS, hava yastığı, gösterge paneli, klima ve daha fazlası.

<img src="../screenshot-ecus.png" alt="Arızalarıyla kontrol ünitelerinin listesi" width="800">

## Tarama

1. Kontak açıkken bağlanın ve **Tüm kontrol üniteleri** sayfasını açın.
2. Taramayı başlatın. Yalnızca okur.
3. Her ünite adını, parça numarasını, yazılım sürümünü ve kısa devre gibi arıza türleriyle arızalarını gösterir.

Caruspex, tespit edilen markanın adres listesini kullanır. Tüm alışılmış adresleri de arayabilirsiniz; bu daha uzun sürer.
Her tam tarama [garajda](Garage-and-backup.md) saklanır ve bir öncekiyle karşılaştırılır.

## Bilmekte fayda var

- **Yanıt vermeyen bir ünite** araçta hiç olmayabilir ya da uyuyordur. Bazı üniteler, tüm ünitelere sorulan bir sorudan sonra yaklaşık beş saniye
  sessiz kalır. Orada olması gereken bir ünite eksikse Caruspex bekler ve ona bir kez daha sorar.
- **Yanıt süresi ve sessizlik**: bir ünite ancak yeniden sorulduğunda yanıt verdiyse, ayrıntılarında ne kadar süre sessiz kaldığı
  ve ne kadar hızlı yanıt verdiği görünebilir; adaptörün harcadığı süre buna dahildir. Bu sessizlik bir arıza değildir.
- **Reddeden bir ünite** "okunamıyor" olarak gösterilir, asla "arıza yok" olarak değil. Sonuç, okunamayan ünitelerin adlarını verir.
- **Tarama sırasında bağlantı koparsa**, sonraki üniteler "takılı değil" olarak değil, "sorulmadı" olarak gösterilir.
- **CAN olmayan araçlar** bir ELM327'nin çoğu zaman yalnızca motora ulaşmasına izin verir. Motor arızaları, canlı değerler ve hazırlık durumu orada yine çalışır.
- **Alarm**: birkaç araçta belirli bir üniteye sorulunca alarm çalabilir. Caruspex o üniteyi atlar ve bunu söyler.
  Yalnızca **Yine de sorgula** düğmesine bastığınızda sorulur.
- **Ek ağlar**: uygun bir OBDLink adaptörüyle Ford'un (MS-CAN) ve General Motors'un (SW-CAN) gövde üniteleri de
  sorgulanabilir.
- **Silme** ünite bazında ve yalnızca son taramada bulunan üniteler için çalışır. Caruspex önce sorar.

## Hangi yol neye ulaşır

| Araç | Yol |
|---|---|
| yaklaşık 2008'den itibaren çoğu araç | CAN üzerinden ELM327 veya OBDLink (UDS) |
| VW, Audi, Seat, Skoda, yaklaşık 2004 ile 2012 arası | bir adaptör veya CAN arayüzü üzerinden VW TP 2.0 |
| VW, Audi, Seat, Skoda, yaklaşık 1990 ile 2004 arası | OBDLink, KKL kablosu, bkz. [Eski VW ve BMW araçlar](Older-VW-and-BMW-cars.md) |
| F serisinden itibaren BMW ve Mini | ENET kablosu veya ELM327 |
| yaklaşık 2016'dan itibaren DoIP'li araçlar | ağ kablosu; adres listeleri henüz kısa |
| kamyonlar ve otobüsler | SAE J1939 |

{{unit-families}} marka ailesinde {{units}} kontrol ünitesi adı ve adresiyle biliniyor. Bazı yeni araçlar, ağ geçidinden
üreticinin kendi cihazları dışında kimseyi geçirmez. Caruspex bunu aşmaya çalışmaz.
