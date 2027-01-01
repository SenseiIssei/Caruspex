<!-- en: cf380211 -->
# Demo araç

Demo araç Caruspex'in içinde hazır gelir. Arkasında simüle edilmiş bir araç olan simüle edilmiş bir adaptördür; böylece
her sayfa araç, adaptör veya internet olmadan denenebilir.

## Başlatma

- Uygulamada: **Bağlan**, ardından **Demo araç**.
- Terminalden: `caruspex --demo` ya da komut satırı aracıyla `caruspex_cli read --demo`.

## Neleri simüle eder

- CAN kullanan modern bir benzinli araç: çalışır, rölantide ısınır ve sonra bir sürüşü tekrarlar: hızlanma, sabit hız,
  frenleme, duruş.
- Kayıtlı ve bekleyen arızaları, freeze frame'i, hazır olma durumu ve parça testleri olan bir motor ve bir şanzıman
  kontrol ünitesi.
- Gerçek bir araçtaki gibi yalnızca UDS üzerinden yanıt veren ABS, hava yastığı, gösterge paneli ve klima.
- Silme: arızalar gider ve hazır olma monitörleri, gerçekte olduğu gibi sıfırdan başlar.
- SAE J1939 üzerinde beş kontrol ünitesi olan bir kamyon.
- KKL ve BMW sayfaları için port listesinde simüle araçlar vardır: bir Audi A2, bir BMW E46 ve bir BMW E60.

Araç uydurmadır. Arızaları ve değerleri gerçek hiçbir model hakkında bir şey söylemez.

## Geliştiriciler için

| Anahtar | Ne yapar |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` veya `obdlink-ex` | demo adaptör, ek ağları olan bir OBDLink gibi yanıt verir |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | kopan bir bağlantının nasıl göründüğünü görmek için bu süreden sonra kabloyu çeker |

Gerçek bir oturum da aynı şekilde oynatılabilir, bkz. [kayıtlar](Reports-and-recordings.md#recordings).

## Demo aracın saati

`--demo-clock` ile başlatıldığında uygulama, demo aracı veya bir kaydı denetleyebileceğiniz tek bir saat üzerinde
çalıştırır. Bu seçenek olmadan uygulama eskisi gibi çalışır. Böyle başlatılan bir örnek gerçek adaptörler ve ağ
bağlantıları sunmaz.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Araç veya kayıt `--demo-vehicle`, `--demo`, `--demo-pack` ya da `--replay` ile veya `--demo-config` ile verilen bir
başlangıç yapılandırma dosyasında seçilir. **Bağlan** sayfasında yalnızca bu bir tanesi sunulur. Bağlantı kesildiğinde
bellekte kalır, böylece yeniden bağlanmak aynı çalışmayı geçerli zamanda sürdürür.

Başlık çubuğu çalışma süresini gösterir. Açık olduğu sürece saati duraklatan zaman denetim panelini açar. Panel ön ayarı
ve zaman ayarlarını gösterir ve şunları sunar:

- hız: bir sayı alanı, 0.25, 0.5, 1, 2 ve 10 düğmeleri ve **Mümkün olduğunca hızlı**;
- **Duraklat** ve **Sürdür**;
- bir saniye sayısı kadar veya bir çalışma süresine ileri sarma, yoldaki her olayı çalıştırır;
- bir saniye sayısı kadar atlama, aradaki olayları çalıştırmadan ilerler ve simülasyonu bozar.

| Seçenek | Ne yapar |
|---|---|
| `--demo-rate <r>` veya `--demo-rate max` | başlangıç hızı veya mümkün olduğunca hızlı |
| `--demo-preset <name>` | `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` seçeneklerinden biri |
| `--demo-sim-latency none\|grouped\|per-item` | simülatörün yanıtlarını nasıl zamanladığı |
| `--demo-app-processing real\|encoded\|zero` | uygulamadaki işleme için ölçülen, sabit veya hiç zaman |
| `--demo-idle paced\|skip` | boşta geçen süreyi beklemek veya doğrudan sonraki olaya geçmek |
| `--demo-start-date <date>` | çalışma süresi 0'ın takvim tarihi |
| `--demo-script <file>` | test ortamı komutlarını verilen çalışma sürelerinde çalıştırmak |
| `--demo-record-costs <file>` | gerçek işlemeyle ölçülen işleme sürelerini bir dosyaya yazma |
| `--demo-log-scheduling` | simülatörün zamanlama günlüğünü yazmak |
| `--demo-debug-clock-events` | yalnızca uygulama saatinde hata ayıklamak için: her saat olayını gönder. Çok fazla ileti ve çok fazla veri üretir; varsayılan olarak kapalı |
| `--replay-pacing realtime\|fast` | bir kaydın başlangıç oynatması |

Komut satırı aracı aynı test ortamı betiklerini `caruspex_cli log --demo-clock --demo-script <file>` ile çalıştırır ve `--demo-record-costs <file>` ile maliyetleri kaydeder. Penceresi yoktur ve zaman kontrol panelini yöneten betik komutlarını reddeder. Bir betik komutu başarısız olursa komut satırı aracı hatayla durur.

Uygulama normalde `demo_clock` olayı göndermez. Arayüz, saatin geçerli durumunu saniyede beş kez okur.
`--demo-debug-clock-events` seçeneğini veya `--demo-config` başlangıç yapılandırma dosyasındaki
`"debug_clock_events": true` ayarını yalnızca saatin neden yanlış davrandığını bulmak için kullanın. Bu hata
ayıklama modu çok fazla ileti ve çok fazla veri üretir. Varsayılan olarak kapalıdır. Komut satırı aracı aynı
yapılandırma alanını kabul eder, ancak saat olayı yazmaz.

Bir kayıt oynatılırken aynı panel geçiş numarasını gösterir. Gerçek zamanlı oynatma hız 1 ile, hızlı oynatma mümkün
olduğunca hızlı çalışır ve başka herhangi bir hız seçilebilir. Kayıt saati ayarlamaz: yanıtları çalışma süresi üzerinde
zamanlanır ve bir geçiş bittiğinde sonraki başlar.

## Araç paketleri

Demo, yerleşik araç yerine bir araç paketi yükleyebilir. Bu, bir aracı tarif eden bir JSON dosyasıdır: protokol, kontrol
üniteleri, değerler, VIN ve arızalar. Caruspex'i test eden veya onun üzerine bir şeyler geliştiren kişiler içindir.

**Bağlan** sayfasında demo aracı, ardından altındaki listeden paketi seçin. **Tohum** alanı bir sayı veya `random` alır.
Aynı tohum bir çalıştırmayı tekrarlar.

| Yerleşik paket | Ne olduğu |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, VIN yok, yakıt seviyesi yalnızca üreticinin kendi isteğinden |
| `j1850-vpw` | VIN ve yakıt seviyesi olan J1850 VPW |
| `iso9141-no-vin` | ISO 9141-2, VIN yok, yalnızca birkaç değer |
| `can29-two-units` | 29 bit CAN, aynı isteğe iki ünite yanıt verir |
| `kwp-fast` | fast init ile KWP2000 |
| `multi-ecu-legacy` | J1850 VPW, iki ünitenin yanıtları çakışır |
| `refuel-and-disconnect` | belirli bir anda depo doldurulur ve bağlantı kopar |
| `intermittent-faults` | rastgele gelen arızalar ve sessizlikler |
| `wrong-fuel-sender` | CAN, gerçek seviye %50 iken %75 gösteren bir yakıt sensörü, çalkalanma ile, ve 015E altında yakıt tüketimi |

### Sayfayı kullanmadan paket başlatmak

| Komut satırı | Uygulama | Ne yapar |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | yerleşik bir paketi veya bir dosyayı yükler |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | tohumu ayarlar |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | paketteki küçük hataları onarır ve listeler |

### Kendi kaydınızdan bir paket

`caruspex_cli pack-from-recording <recording> -o <pack.json>` bir [kaydı](Reports-and-recordings.md#recordings), kaydedilen
araç gibi yanıt veren bir pakete dönüştürür.

- VIN, seri numaraları, servis kodları ve adresler uydurma olanlarla değiştirilir. `--include-vin` ile olduğu gibi kalırlar.
- Özet, değiştirilen her değeri aslının yanında gösterir. Onu kendinize saklayın.
- Var olan bir dosya yalnızca `--force` ile değiştirilir. Kayıt hiçbir zaman değiştirilmez.

### Paket yazmak

- **Değerler** sabit olabilir, yerleşik sürüşü izleyebilir ya da bir rampa, eğri, basamak, dizi veya gürültü olabilir. Bir
  `sequence` her okunduğunda bir adım ilerler; `repeat` false ise son değerinde kalır.
- **Olaylar** belirli bir anda (`at_s`), belirli sayıda istekten sonra (`at_request`) veya rastgele (`chance_per_request`,
  `rate_per_minute`; `cooldown_s`, `max_times`, `after_s` ve `before_s` ile sınırlanır) gelir. Bağlantıyı koparır, bir üniteyi
  susturur veya arızalarını değiştirir.
- **Çakışmalar**: `collision` bir yanıtın `data_error`, `garbled` veya `duplicate` olarak gelmesini sağlar.
- **Bir olayın yol açtığı kesintiden sonra** yeniden bağlanmak aynı çalıştırmayla devam eder. Bağlantıyı kendiniz keserseniz veya
  başka bir paket ya da tohum seçerseniz baştan başlar.
- **Bir çalıştırmayı tekrarlamak**: zamana bağlı olaylar, daha yavaş bir bilgisayarda başka bir isteğe denk gelebilir.
- **Sınırlar**: bir dosya en fazla 1 MB olabilir. Bilinmeyen alanlar, birbirine döngü halinde başvuran değerler ve 16 değerden
  uzun zincirler reddedilir. Her hata yeriyle birlikte belirtilir, örneğin `signals.fuel.then[1].clamp`.
