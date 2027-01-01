<!-- en: cfdd6d38 -->
# Kommandozeile

`caruspex_cli` erledigt ohne Fenster, was die App mit Fenster tut: für Skripte, Server und Leute, die gern im Terminal
arbeiten. Es kommt mit dem Windows-Installationsprogramm und als eigenes Archiv für Windows, Linux und macOS.

## Erste Beispiele

```bash
# Ohne Auto
caruspex_cli read --demo

# Anschluss suchen, dann Fehler und Bereitschaft lesen
caruspex_cli ports
caruspex_cli read --port COM5

# Ein WLAN-Adapter und ein BMW mit Netzwerkkabel
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Ein Bericht als PDF, auf Deutsch
caruspex_cli report --port COM5 --lang de report.pdf
```

Unter Linux heißt ein Anschluss `/dev/ttyUSB0`, unter macOS `/dev/cu.usbserial-...`.

## Weitere Beispiele

```bash
# Live-Werte als CSV: Drehzahl, Geschwindigkeit und Kühlmittel, zweimal pro Sekunde, eine Minute lang
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Für andere Programme
caruspex_cli read --port COM5 --json

# Ein KKL-Kabel ohne Auto testen, dann einen älteren Volkswagen durchsuchen
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Herstellerwerte für ein Modell
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Eine Sitzung aufzeichnen und später abspielen
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Aus einem Mitschnitt ein Auto für die Demo machen
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Ein Problembericht oder der Text eines Issues mit einem darin
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Ein Lastwagen
caruspex_cli j1939 --port COM5
```

## Alle Befehle und Optionen

Das ist die Ausgabe von `caruspex_cli help`:

```text
{{cli-usage}}
```

## Gut zu wissen

- `clear` und `j1939 --clear` löschen den Fehlerspeicher erst, wenn du mit `y` antwortest. `--yes` überspringt die Frage, für Skripte.
  Lies vorher, [was das Löschen bewirkt](Faults-and-what-to-do.md#clearing-faults). Alle anderen Befehle lesen nur; bei
  `mcp` muss das Löschen erst erlaubt werden.
- `caruspex_cli mcp` ist für [KI-Programme](AI-programs.md) gedacht. Im Terminal wartet es nur.
- `ecus --json` gibt bei `status` und `misfires` `null` mit einem Grund aus, wenn sie sich nicht lesen ließen.
- `-v` verbirgt Fahrgestellnummer, Seriennummern und Adressen, du kannst die Zeilen also weitergeben. Mit `--include-vin` zeigt
  es alles.
- `log` überschreibt nie eine vorhandene Datei.
- Mit `--json` oder CSV auf der Standardausgabe gehen die Zeilen von `-v` in die Fehlerausgabe.
- `--did` braucht `--ids`, und `--groups` braucht `--address`.

## Rückgabecodes

| Code | Bedeutung |
|---|---|
| 0 | alles hat geklappt |
| 1 | falscher Befehl oder falsche Option, oder die Datei für `log` gibt es schon |
| 2 | der Anschluss oder die Verbindung ließ sich nicht öffnen |
| 3 | der Adapter oder das Steuergerät antwortet nicht, oder ein Suchlauf konnte nicht jedes Steuergerät fragen |
| 4 | das Auto hat auf diese Frage nicht geantwortet |
| 5 | `log` endete, weil die Verbindung verloren ging, oder der Bericht ließ sich nicht schreiben |

## Optionen der App

Die App selbst hat auch Optionen. `caruspex --help` listet sie auf.

| Option | Was sie macht |
|---|---|
| `--demo` | mit dem Demo-Auto verbinden |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | beim Start verbinden |
| `--replay <file.jsonl>` | einen Mitschnitt abspielen |
| `--report <file>` | nach dem Verbinden einen Bericht schreiben, dann beenden |
| `--page <name>` | diese Seite öffnen, zum Beispiel `faults` oder `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | nur für diesen Lauf |
| `--shot <file.png>`, `--size <WxH>` | ein Bild des Fensters speichern, dann beenden |
