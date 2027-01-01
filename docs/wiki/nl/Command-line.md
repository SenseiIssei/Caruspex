<!-- en: cfdd6d38 -->
# Opdrachtregel

`caruspex_cli` doet zonder venster wat de app met venster doet: voor scripts, servers en mensen die graag in een terminal
werken. Het zit bij het Windows-installatieprogramma en is er als los archief voor Windows, Linux en macOS.

## Eerste voorbeelden

```bash
# Zonder auto
caruspex_cli read --demo

# Zoek de poort en lees daarna fouten en gereedheid uit
caruspex_cli ports
caruspex_cli read --port COM5

# Een wifi-adapter, en een BMW met een netwerkkabel
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Een rapport als PDF, in het Duits
caruspex_cli report --port COM5 --lang de report.pdf
```

Op Linux heet een poort `/dev/ttyUSB0`, op macOS `/dev/cu.usbserial-...`.

## Meer voorbeelden

```bash
# Live-waarden als CSV: toerental, rijsnelheid en koelvloeistof, twee keer per seconde, een minuut lang
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Voor andere programma's
caruspex_cli read --port COM5 --json

# Test een KKL-kabel zonder auto en scan daarna een oudere Volkswagen
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Fabrikantwaarden voor een model
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Neem een sessie op en speel die later af
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Maak van een opname een auto voor de demo
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Een probleemrapport, of de tekst van een issue waar er een in staat
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Een vrachtwagen
caruspex_cli j1939 --port COM5
```

## Elk commando en elke optie

Dit is de uitvoer van `caruspex_cli help`:

```text
{{cli-usage}}
```

## Goed om te weten

- `clear`, en `j1939 --clear`, wissen het foutgeheugen pas nadat je `y` hebt geantwoord. `--yes` slaat de vraag over, voor scripts. Lees
  eerst [wat wissen doet](Faults-and-what-to-do.md#clearing-faults). Alle andere commando's lezen alleen; bij
  `mcp` moet wissen eerst worden toegestaan.
- `caruspex_cli mcp` is bedoeld voor [AI-programma's](AI-programs.md). In een terminal wacht het alleen.
- `ecus --json` geeft bij `status` en `misfires` `null` met een reden als ze niet gelezen konden worden.
- `-v` verbergt het VIN, serienummers en adressen, zodat je de regels kunt plaatsen. Met `--include-vin` toont het alles.
- `log` overschrijft nooit een bestaand bestand.
- Bij `--json` of CSV op de standaarduitvoer gaan de regels van `-v` naar de foutuitvoer.
- `--did` heeft `--ids` nodig, en `--groups` heeft `--address` nodig.

## Exitcodes

| Code | Betekenis |
|---|---|
| 0 | alles is gelukt |
| 1 | verkeerd commando of verkeerde optie, of het bestand voor `log` bestaat al |
| 2 | de poort of de verbinding kon niet geopend worden |
| 3 | de adapter of de regeleenheid antwoordt niet, of een scan kon niet elke eenheid bevragen |
| 4 | de auto gaf geen antwoord op deze vraag |
| 5 | `log` stopte omdat de verbinding wegviel, of het rapport kon niet geschreven worden |

## Opties van de app

De app zelf heeft ook opties. `caruspex --help` zet ze op een rij.

| Optie | Wat die doet |
|---|---|
| `--demo` | verbinden met de demo-auto |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | bij het starten verbinden |
| `--replay <file.jsonl>` | een opname afspelen |
| `--report <file>` | na het verbinden een rapport schrijven en dan afsluiten |
| `--page <name>` | deze pagina openen, bijvoorbeeld `faults` of `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | alleen voor deze keer |
| `--shot <file.png>`, `--size <WxH>` | een afbeelding van het venster opslaan en dan afsluiten |
