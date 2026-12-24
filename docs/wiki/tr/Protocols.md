<!-- en: 54cb7eb3 -->
# Protokoller

Caruspex'i kullanmak için bu sayfaya ihtiyacınız yok: protokolü kendisi bulur. Meraklılar ve zor durumlar içindir.

| Protokol | Kim kullanır | Caruspex nasıl konuşur |
|---|---|---|
| CAN üzerinden OBD-II (ISO 15765-4) | 2008'den itibaren neredeyse tüm araçlar | herhangi bir adaptör |
| ISO 9141-2, ISO 14230-4 (K-hattı) | 2008 öncesi birçok Avrupa ve Asya aracı | ELM327, OBDLink |
| SAE J1850 PWM ve VPW | eski Ford ve GM araçları | ELM327, OBDLink |
| UDS (ISO 14229) | modern araçların kontrol üniteleri | herhangi bir CAN yolu, ENET, DoIP |
| KWP1281 | VW grubu, yaklaşık 1990 ile 2004 arası | KKL kablosu |
| KWP2000 (ISO 14230) | VW grubu ve diğerleri, yaklaşık 2000 ile 2008 arası | KKL kablosu |
| VW TP 2.0 | CAN üzerinden VW grubu, yaklaşık 2004 ile 2012 arası | ELM327, OBDLink, CAN arayüzü |
| DS2, BMW-FAST | BMW E serisi | K-hattı konumunda K+DCAN kablosu |
| HSFZ | F serisinden itibaren BMW ve Mini | ENET kablosu |
| DoIP (ISO 13400) | yaklaşık 2016'dan itibaren birçok araç | ağ kablosu |
| SAE J1939 | kamyonlar ve otobüsler | bu protokolü bilen ELM327, CAN arayüzü |

## Bazıları neden yavaş

K-hattı saniyede yaklaşık 10.000 bit gönderir, CAN ise 500.000. KWP1281 üstelik her bir bayt için yanıt bekler. Bu aracın
özelliğidir, adaptörün değil.

## CAN üzerinden sorgulanmaması gereken bir araç

2003 veya 2004 model bir Toyota 4Runner'da CAN üzerinden bir deneme bile denge kontrolünü bozabilir. Uygulamada önce
**Bağlan** sayfasında aracı seçin, o zaman Caruspex CAN'i dışarıda bırakır. Komut satırında bu araç için her zaman
`--no-can` kullanın.

Protokollerin kodda nasıl kurulduğu [Mimari](Architecture.md) sayfasında anlatılır.
