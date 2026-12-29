<!-- en: 92619711 -->
# Yapay zekâ programları

Bilgisayarınızdaki bir yapay zekâ programı aracı Caruspex üzerinden okuyabilir. Kendi sözlerinizle sorarsınız, örneğin
"Arabamın nesi var?", yapay zekâ soruyu seçer, okumayı da Caruspex yapar. Bu, *Model Context Protocol* (MCP) konuşan her
programla çalışır.

**Bu şimdiye kadar yalnızca demo araçla, kayıtlarla ve simüle edilmiş adaptörlerle denendi, gerçek bir araçta denenmedi.**

## Başlamadan önce

- **Cevaplar seçtiğiniz yapay zekâya gider**, çoğu programda üreticisinin sunucularına. Bu yüzden VIN kısaltılır ve seri
  numaraları çıkarılır. Garaj hiçbir zaman okunmaz.
- **Yalnızca araç park halindeyken**, asla sürüş sırasında değil.
- **Bir yapay zekâ yanılabilir.** Caruspex neyin ölçüldüğünü söyler. Yapay zekânın bundan ne çıkardığı ona aittir. Bir arıza
  kodu satın alınacak parçayı değil, bir devreyi adlandırır.

## Kurulum

1. [Komut satırı aracına](Command-line.md) `caruspex_cli` ihtiyacınız var. Windows kurulum programı onu da getirir.
2. Onu yapay zekâ programınıza yerel sunucu olarak girin: komut olarak `caruspex_cli` dosyasının tam yolu, argüman olarak `mcp`.
   Her program için tam giriş [docs/mcp.md](../mcp.md#setting-it-up) dosyasında.
3. Araç olmadan deneyin: yapay zekâdan demo araca bağlanmasını isteyin.

Yapay zekâ programı Caruspex'i kendisi başlatır ve yine kapatır. Hiçbir ağ portu açılmaz.

## Yapay zekânın yapabildikleri

| Yapabildiği | Araç gerekli mi |
|---|---|
| bir arıza kodunu açıklamak, bir modeli ve diyagnoz soketini bulmak, adaptörleri listelemek | hayır |
| arızaları, canlı değerleri, hazırlık monitörlerini, kontrol ünitelerini ve durum kontrolünü okumak | evet |
| motor ve şanzıman arızalarını silmek, yalnızca başlangıçta izin verdiyseniz | evet |

Kodlama, aktüatör testi ve elle yazılan komut yoktur. Bu araçlar orada bulunmaz.

## Uygulamayla birlikte okumasına izin vermek

Caruspex açık ve bağlıyken yapay zekâ bu bağlantıyı kullanabilir, kendisinin açamadığı Bluetooth LE adaptörleriyle de. Bunu
[ayarlarda](Settings.md) **Yapay zekâ okuyor** altından açın. Caruspex'i kapattığınızda sona erer.

- Yapay zekâ orada yalnızca okuyabilir. Bu yolla silme mümkün değildir.
- Sizin tıkladığınız önce gelir. Caruspex'i simge durumuna küçültebilir veya başka bir pencerede çalışabilirsiniz, yapay zeka okumaya devam eder.
- VIN'i olmayan bir araçta, Caruspex'te seçtiğiniz model yapay zeka için de geçerlidir.
- Başlık çubuğu bunun açık olduğunu ve neyin okunduğunu gösterir. **Yapay zekânın okudukları** son istekleri listeler.

## Arızaları silmesine izin vermek

`--allow-clear` argümanı ve bir klasör olmadan yapay zekâ hiçbir şeyi silemez. Bunlarla Caruspex önce kodları bu klasöre
kaydeder. Ardından yapay zekâ programınız Caruspex'ten gelen, içinde kodların yazdığı bir soru gösterir. Yalnızca oradaki
evetiniz geçerlidir, o da yalnızca bir kez. Önce [silmenin ne yaptığını](Faults-and-what-to-do.md#clearing-faults) okuyun.

## Bilmekte fayda var

- Bir adaptör aynı anda tek bir programa hizmet eder. Önce uygulamanın bağlantısını kesin veya yapay zekânın birlikte okumasına
  izin verin.
- `192.168.0.10:35000` dışındaki bir adresteki Wi-Fi adaptörüne `--wifi` ile izin verilmesi gerekir.
- **2003 ve 2004 model Toyota 4Runner:** `--no-can` ekleyin, bkz.
  [Protokoller](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Tüm argümanlar ve sorunlarda yardım [docs/mcp.md](../mcp.md) dosyasında.
