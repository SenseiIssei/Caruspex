<!-- en: bbd42c89 -->
# Daten und Generatoren

Das Wissen von Caruspex liegt in Textdateien. Python-Skripte machen daraus Rust-Tabellen, die in das Programm eingebaut
werden. **Bearbeite nie eine Datei in einem `generated`-Ordner**: Ändere die Quelle und lass den Generator laufen. Die CI
vergleicht beides.

| Daten | Quelle | Generator |
|---|---|---|
| Fehlercodes, Ursachen, Prüfungen | `tools/dtc/` | `tools/gen_dtc.py` |
| Fahrzeuge, Lage der Buchse | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Steuergeräteadressen | `data/ecus/` | `tools/gen_ecus.py` |
| Pakete mit Herstellerwerten | `data/pids/` | `tools/gen_pids.py` |
| Werte aus OBDb und opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Motorkennbuchstaben | `data/engines/` | `tools/gen_engines.py` |
| Herstellercodes der Fahrgestellnummer | `data/wmi/` | `tools/gen_wmi.py` |
| Abmessungen | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Chinesische, japanische und koreanische Namen der Autos | `data/names/` | `tools/gen_names.py` |
| Karosserieformen für die 3D-Ansicht | `data/shapes/` | `tools/gen_shapes.py` |
| Rückrufe | die Behörden | `tools/gen_recalls.py` |
| Getestete Autos | `data/tested.json` | `tools/readme_languages.py` |

Die Spalten jeder Datei sind am Anfang ihres Generators erklärt.

## Regeln für Daten

- **Jede Zeile braucht eine Quelle**, und die Quelle muss frei sein: gemeinfrei, CC0, CC BY, CC BY-SA oder eine freizügige
  Lizenz.
- Nichts aus Herstellersoftware, kostenpflichtigen Datenbanken, kostenpflichtigen Normen, Foren, durchgesickerten Dokumenten
  oder GPL-Projekten.
- Übernimm die Tatsache, nicht den Wortlaut. Die Texte sind eigene Texte von Caruspex.
- Daten unter CC BY-SA bleiben in einem eigenen Ordner mit ihrer Lizenz.
- Eine falsche Formel ist schlimmer als keine. Ist die Quelle unsicher, lass den Wert weg.

Alle angeschauten Quellen, auch die unbrauchbaren, stehen in [docs/code-sources.md](../code-sources.md).

## Netzwerk

Die Generatoren arbeiten offline. Nur die mit `--fetch` laden von ihrer Quelle herunter, in den Ordner `.cache`. Einmal im
Monat schaut ein Workflow bei den Quellen nach Neuem und eröffnet ein Issue.
