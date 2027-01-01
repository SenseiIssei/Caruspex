<!-- en: cfdd6d38 -->
# Příkazový řádek

`caruspex_cli` dělá bez okna to, co aplikace dělá s oknem: pro skripty, servery a lidi, kteří mají rádi terminál. Je
součástí instalátoru pro Windows a existuje i jako samostatný archiv pro Windows, Linux a macOS.

## První příklady

```bash
# Bez auta
caruspex_cli read --demo

# Najít port, pak přečíst závady a připravenost
caruspex_cli ports
caruspex_cli read --port COM5

# Adaptér Wi-Fi a BMW se síťovým kabelem
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Zpráva jako PDF, v němčině
caruspex_cli report --port COM5 --lang de report.pdf
```

Na Linuxu se port jmenuje `/dev/ttyUSB0`, na macOS `/dev/cu.usbserial-...`.

## Další příklady

```bash
# Živé hodnoty jako CSV: otáčky, rychlost a chladicí kapalina, dvakrát za sekundu po dobu minuty
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Pro jiné programy
caruspex_cli read --port COM5 --json

# Otestovat kabel KKL bez auta, pak skenovat starší Volkswagen
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Hodnoty výrobce pro model
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Nahrát relaci a později ji přehrát
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Udělat z nahrávky auto pro ukázku
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Hlášení problému nebo text issue, ve kterém je
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Nákladní vůz
caruspex_cli j1939 --port COM5
```

## Všechny příkazy a volby

Toto je výstup `caruspex_cli help`:

```text
{{cli-usage}}
```

## Dobré vědět

- `clear` a `j1939 --clear` smažou paměť závad až poté, co odpovíte `y`. `--yes` dotaz přeskočí, pro skripty. Nejdřív si
  přečtěte, [co mazání dělá](Faults-and-what-to-do.md#clearing-faults). Všechny ostatní příkazy jen čtou; u
  `mcp` se mazání musí nejdřív povolit.
- `caruspex_cli mcp` je určen pro [programy s AI](AI-programs.md). V terminálu jen čeká.
- `ecus --json` vrací u `status` a `misfires` `null` s uvedením důvodu, když se je nepodařilo přečíst.
- `-v` skryje VIN, sériová čísla a adresy, takže jeho řádky můžete zveřejnit. S `--include-vin` ukáže všechno.
- `log` nikdy nepřepíše existující soubor.
- S `--json` nebo CSV na standardním výstupu jdou řádky z `-v` na chybový výstup.
- `--did` potřebuje `--ids` a `--groups` potřebuje `--address`.

## Návratové kódy

| Kód | Význam |
|---|---|
| 0 | všechno fungovalo |
| 1 | špatný příkaz nebo volba, nebo soubor pro `log` už existuje |
| 2 | port nebo spojení se nepodařilo otevřít |
| 3 | adaptér nebo řídicí jednotka neodpovídá, nebo se sken nemohl zeptat každé jednotky |
| 4 | auto na tuto otázku neodpovědělo |
| 5 | `log` skončil, protože se ztratilo spojení, nebo se nepodařilo zapsat zprávu |

## Volby aplikace

Volby má i samotná aplikace. Vypíše je `caruspex --help`.

| Volba | Co dělá |
|---|---|
| `--demo` | připojí se k demo autu |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | připojí se při spuštění |
| `--replay <file.jsonl>` | přehraje záznam |
| `--report <file>` | po připojení zapíše zprávu a ukončí se |
| `--page <name>` | otevře tuto stránku, například `faults` nebo `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | jen pro toto spuštění |
| `--shot <file.png>`, `--size <WxH>` | uloží obrázek okna a ukončí se |
