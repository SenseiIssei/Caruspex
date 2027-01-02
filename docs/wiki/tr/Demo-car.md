<!-- en: 26a48e48 -->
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
| `random-drive-car` | CAN, sürüş rotası ve fiziği rastgele olan ve formüllerle yazılmış bir otomobil |
| `tank-sim-random-van` | J1850 PWM, deposu ve yakıt alımları rastgele olan bir minibüs, gerçekçi gürültüyle; yakıt seviyesi yalnızca 2216C1 üzerinden |
| `tank-sim-random-van-low-noise` | J1850 PWM, aynı minibüs, düşük gürültüyle |

### Sayfayı kullanmadan paket başlatmak

| Komut satırı | Uygulama | Ne yapar |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | yerleşik bir paketi veya bir dosyayı yükler |
| `--demo-variant <name>` | | paketin adlandırılmış bir varyantını uygular (tekrarlanabilir) |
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
- **Notlar (`note`)**: bir paketteki her nesne, paketi okuyanlar için bir yorum olan `"note"` dizesini içerebilir. Kaydedilmez, paket çalışırken hiçbir şeyi değiştirmez, uygulamada gösterilmez ve çevrilmez. Diğer bilinmeyen alanlar yine bildirilir.
- Kural olarak, aracın bildirdiği değerlere ait olmayan ara sinyaller `tmp_<bölüm>_...` olarak adlandırılır; `<bölüm>` ait oldukları paket bölümünü belirtir, örneğin `tmp_trip_`, `tmp_tank_` veya `tmp_noise_`, ve her bölümün sinyalleri dosyada bir arada durur. Yalnızca bir formül tarafından okunan bir ara sinyal, paket yüklenirken o formülün içine yerleştirilir.
- `random-drive-car` içindeki `starts` (şu ana kadarki motor çalıştırma sayısı) ve `litres_used` (çalıştırmanın başından beri kullanılan yakıt, litre) test sırasında bakmak içindir; pakette hiçbir şey bunları okumaz.
- **Sınırlar**: bir dosya en fazla 1 MB olabilir. Bilinmeyen alanlar, birbirine döngü halinde başvuran değerler ve 16 değerden
  uzun zincirler reddedilir. Her hata yeriyle birlikte belirtilir, örneğin `signals.fuel.then[1].clamp`.
