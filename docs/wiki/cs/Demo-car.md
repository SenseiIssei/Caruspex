<!-- en: cf380211 -->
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

## Hodiny demo auta

Spuštěná s `--demo-clock` provozuje aplikace demo auto nebo záznam na jedněch hodinách, které můžete ovládat. Bez této
volby aplikace funguje jako dosud. Takto spuštěná instance nenabízí skutečné adaptéry ani síťová připojení.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Vozidlo nebo záznam se vybírá pomocí `--demo-vehicle`, `--demo`, `--demo-pack` nebo `--replay`, nebo ve startovním
konfiguračním souboru zadaném pomocí `--demo-config`. Na stránce **Připojit** se nabízí jen toto jedno. Při odpojení
zůstává v paměti, takže opětovné připojení pokračuje ve stejném běhu v aktuálním čase.

Titulní lišta ukazuje čas běhu. Otevírá panel ovládání času, který hodiny pozastaví, dokud je otevřený. Panel ukazuje
předvolbu a nastavení času a nabízí:

- rychlost: číselné pole, tlačítka 0.25, 0.5, 1, 2 a 10 a **Co nejrychleji**;
- **Pozastavit** a **Pokračovat**;
- rychle vpřed o počet sekund nebo na čas běhu, přičemž se provede každá událost po cestě;
- skok o počet sekund, který postoupí bez provedení událostí mezi tím a zkresluje simulaci.

| Volba | Co dělá |
|---|---|
| `--demo-rate <r>` nebo `--demo-rate max` | počáteční rychlost, nebo co nejrychleji |
| `--demo-preset <name>` | jedna z `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | jak simulátor opatřuje své odpovědi časem |
| `--demo-app-processing real\|encoded\|zero` | měřený, pevný nebo žádný čas zpracování v aplikaci |
| `--demo-idle paced\|skip` | vyčkat dobu nečinnosti, nebo přejít rovnou k další události |
| `--demo-start-date <date>` | kalendářní datum času běhu 0 |
| `--demo-script <file>` | provést příkazy testovacího rámce v daných časech běhu |
| `--demo-record-costs <file>` | zapsat naměřené časy zpracování do souboru, při skutečném zpracování |
| `--demo-log-scheduling` | zapsat protokol plánování simulátoru |
| `--demo-debug-clock-events` | pouze pro ladění hodin aplikace: odesílat každou událost hodin. Velmi mnoho zpráv a vytváří mnoho dat; ve výchozím stavu vypnuto |
| `--replay-pacing realtime\|fast` | počáteční přehrávání záznamu |

Nástroj příkazové řádky spouští stejné skripty testovacího rámce pomocí `caruspex_cli log --demo-clock --demo-script <file>` a zaznamenává náklady pomocí `--demo-record-costs <file>`. Nemá okno a odmítá příkazy skriptu, které ovládají panel řízení času. Pokud příkaz skriptu selže, nástroj příkazové řádky skončí s chybou.

Normálně aplikace neodesílá žádné události `demo_clock`. Rozhraní čte aktuální stav hodin pětkrát za sekundu.
Použijte `--demo-debug-clock-events` nebo `"debug_clock_events": true` v souboru počáteční konfigurace pro
`--demo-config` pouze ke zjištění, proč se hodiny chovají nesprávně. Tento režim ladění vytváří velmi mnoho zpráv a
mnoho dat. Ve výchozím stavu je vypnutý. Nástroj příkazové řádky přijímá stejné konfigurační pole, ale nezapisuje
žádné události hodin.

Při přehrávání záznamu ukazuje stejný panel číslo průchodu. Přehrávání v reálném čase běží rychlostí 1, rychlé
přehrávání co nejrychleji a lze zvolit jakoukoli jinou rychlost. Záznam hodiny nenastavuje: jeho odpovědi jsou plánovány
na čase běhu, a když jeden průchod skončí, začne další.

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

### Spuštění balíčku bez té stránky

| Příkazový řádek | Aplikace | Co dělá |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | načte vestavěný balíček nebo soubor |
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
- **Omezení**: soubor má nejvýše 1 MB. Neznámá pole, hodnoty, které na sebe odkazují v kruhu, a řetězce delší než 16 hodnot se
  odmítnou. Každá chyba je uvedena i s místem, například `signals.fuel.then[1].clamp`.
