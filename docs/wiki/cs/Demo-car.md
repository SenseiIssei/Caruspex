<!-- en: 26a48e48 -->
# Demo auto

Demo auto je součástí Caruspexu. Je to simulovaný adaptér se simulovaným autem za ním, takže si můžete vyzkoušet
každou stránku bez auta, adaptéru i internetu.

## Jak ho spustit

- V aplikaci: **Připojit**, potom **Demo auto**.
- Z terminálu: `caruspex --demo`, nebo nástrojem pro příkazový řádek `caruspex_cli read --demo`.

## Co simuluje

- Moderní benzínové auto s CAN, které nastartuje, zahřívá se na volnoběh a pak opakuje jízdu: zrychlí, jede
  ustáleně, brzdí, stojí.
- Řídicí jednotku motoru a převodovky s uloženými a předběžnými závadami, freeze frame, připraveností a testy součástí.
- ABS, airbag, přístrojový štít a klimatizaci, které odpovídají jen přes UDS, stejně jako ve skutečném autě.
- Mazání: závady zmizí a testy připravenosti začnou od nuly, přesně jako ve skutečnosti.
- Nákladní vůz s pěti řídicími jednotkami na SAE J1939.
- Pro stránky KKL a BMW jsou v seznamu portů simulovaná auta: Audi A2, BMW E46 a BMW E60.

Auto je vymyšlené. Jeho závady a hodnoty nevypovídají nic o žádném skutečném modelu.

## Pro vývojáře

| Přepínač | Co dělá |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` nebo `obdlink-ex` | demo adaptér odpovídá jako OBDLink se svými dalšími sítěmi |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | po této době vytáhne kabel, abyste viděli, jak vypadá ztracené spojení |

Stejným způsobem lze přehrát i skutečnou relaci, viz [záznamy](Reports-and-recordings.md#recordings).

## Balíčky vozidel

Místo vestavěného auta může ukázka načíst balíček vozidla. Je to soubor JSON, který popisuje auto: protokol, řídicí jednotky,
hodnoty, VIN a závady. Je určený pro lidi, kteří Caruspex testují nebo na něm staví.

Na stránce **Připojit** vyberte ukázkové auto a pak balíček v seznamu pod ním. Pole **Počáteční hodnota** přijímá číslo nebo `random`.
Stejná počáteční hodnota průběh zopakuje.

| Vestavěný balíček | Co to je |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, bez VIN, hladina paliva jen z vlastního dotazu výrobce |
| `j1850-vpw` | J1850 VPW s VIN a hladinou paliva |
| `iso9141-no-vin` | ISO 9141-2, bez VIN, jen pár hodnot |
| `can29-two-units` | CAN s 29 bity, na stejný dotaz odpovídají dvě jednotky |
| `kwp-fast` | KWP2000 s fast init |
| `multi-ecu-legacy` | J1850 VPW, odpovědi dvou jednotek kolidují |
| `refuel-and-disconnect` | v pevně daný čas se natankuje nádrž a přeruší spojení |
| `intermittent-faults` | závady a ticho, které přicházejí náhodně |
| `wrong-fuel-sender` | CAN, palivoměr, který při skutečné hladině 50 % hlásí 75 %, s přeléváním paliva, a spotřeba na 015E |
| `random-drive-car` | CAN, automobil, jehož trasa a fyzika jsou náhodné a zapsané vzorci |
| `tank-sim-random-van` | J1850 PWM, dodávka, jejíž nádrž a tankování jsou náhodné, s realistickým šumem; hladina paliva pouze z 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, stejná dodávka s nízkým šumem |

### Spuštění balíčku bez té stránky

| Příkazový řádek | Aplikace | Co dělá |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | načte vestavěný balíček nebo soubor |
| `--demo-variant <name>` | | použije pojmenovanou variantu balíčku (lze opakovat) |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | nastaví počáteční hodnotu |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | opraví drobné chyby v balíčku a vypíše je |

### Balíček z vlastní nahrávky

`caruspex_cli pack-from-recording <recording> -o <pack.json>` udělá z [nahrávky](Reports-and-recordings.md#recordings)
balíček, který odpovídá jako nahrané auto.

- VIN, sériová čísla, kódy dílen a adresy se nahradí vymyšlenými. S `--include-vin` zůstanou.
- Souhrn ukazuje každou nahrazenou hodnotu vedle originálu. Nechte si ho pro sebe.
- Existující soubor se nahradí jen s `--force`. Nahrávka se nikdy nemění.

### Psaní balíčku

- **Hodnoty** mohou být pevné, řídit se vestavěnou jízdou nebo tvořit rampu, křivku, schody, posloupnost či šum. `sequence` se
  posune dál při každém čtení; s `repeat` false zůstane na poslední hodnotě.
- **Události** přicházejí v pevně daný čas (`at_s`), po určitém počtu dotazů (`at_request`) nebo náhodně (`chance_per_request`,
  `rate_per_minute`, omezené pomocí `cooldown_s`, `max_times`, `after_s` a `before_s`). Přeruší spojení, umlčí jednotku nebo
  změní její závady.
- **Kolize**: `collision` způsobí, že odpověď dorazí jako `data_error`, `garbled` nebo `duplicate`.
- **Po přerušení** způsobeném událostí pokračuje opětovné připojení ve stejném průběhu. Když se odpojíte sami nebo vyberete jiný
  balíček či počáteční hodnotu, začne se znovu.
- **Opakování průběhu**: události řízené časem mohou na pomalejším počítači zasáhnout jiný dotaz.
- **Poznámky (`note`)**: každý objekt v balíčku může mít řetězec `"note"`, poznámku pro ty, kdo balíček čtou. Neukládá se, nic nemění, dokud balíček běží, nezobrazuje se v aplikaci a nepřekládá se. Jiná neznámá pole se nadále hlásí.
- Podle konvence se pomocné signály, které nepatří k tomu, co auto hlásí, jmenují `tmp_<část>_...`, kde `<část>` označuje část balíčku, ke které patří, například `tmp_trip_`, `tmp_tank_` nebo `tmp_noise_`, a signály každé části stojí v souboru pohromadě. Pomocný signál, který čte jen jeden vzorec, se při načtení balíčku vloží do tohoto vzorce.
- V `random-drive-car` jsou `starts` (dosavadní starty motoru) a `litres_used` (palivo spotřebované od začátku průběhu) určeny k pozorování při testování; nic v balíčku je nečte.
- **Omezení**: soubor má nejvýše 1 MB. Neznámá pole, hodnoty, které na sebe odkazují v kruhu, a řetězce delší než 16 hodnot se
  odmítnou. Každá chyba je uvedena i s místem, například `signals.fuel.then[1].clamp`.
