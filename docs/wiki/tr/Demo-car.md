<!-- en: 78ec6ef8 -->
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
