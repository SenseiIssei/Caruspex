<!-- en: dc3e4280 -->
# Daten und Adapter hinzufügen

Die Kurzform der häufigsten Änderungen. Die Langform steht in
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Noch kein Code? Ein
[Bericht](Reporting-a-problem.md) mit Quelle hilft auch.

## Ein Fahrzeug

1. Füge der passenden Datei in `data/vehicles/` eine Zeile hinzu, eine je Modellgeneration, mit ihrer Quelle in der letzten
   Spalte. Eine neue Marke kommt zuerst in `brands.csv`.
2. Wenn du die genaue Lage der Buchse kennst, trag sie in `data/obd_sockets.csv` ein.
3. Lass die Generatoren und die Tests laufen:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Ein Fehlercode

1. Generische Codes stehen in `tools/dtc/generic.py` und `extended.csv`, Herstellercodes in `brand_codes.csv` und
   `brands.py`.
2. Nenne die Quelle. Ein Code gilt mit zwei unabhängigen Quellen als *bestätigt*, sonst als *einzeln*, und die App sagt das.
3. Führe `python tools/gen_dtc.py` aus. Neue Texte brauchen alle Sprachen, siehe [Übersetzungen](Translations.md).

## Ein Steuergerät

Füge der Datei der Marke in `data/ecus/` eine Zeile mit Adresse, Namen auf Deutsch und Englisch und Quelle hinzu. Führe
`python tools/gen_ecus.py` aus. Kann eine Abfrage des Geräts den Alarm des Autos auslösen, markiere das in der Spalte
`alarm`.

## Herstellerwerte

Eine CSV in `data/pids/` im Format der App Torque mit ein paar zusätzlichen Spalten. Jeder Wert nennt seine Quelle. Führe
`python tools/gen_pids.py` aus, dann probier das Paket an einem Mitschnitt aus:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Werte in `data/obdb/` und `data/opendbc/` kommen aus anderen Projekten. Korrigiere sie dort.

## Ein Adapter

1. Ein neuer Weg zu einem ELM327 implementiert `Transport` in `caruspex-link`. Ein K-Line-Kabel implementiert `ByteStream`.
   Ein Netzwerk- oder CAN-Interface kommt nach `caruspex-net` und endet in etwas, das wie ein ELM327 antwortet.
2. Teste es gegen eine Nachbildung des Geräts.
3. Ergänze einen Auftrag im Worker, einen Befehl und die Auswahl auf der Seite Verbinden.
4. Dokumentiere es auf der Website und in diesem Wiki und füge es dem Formular für Testberichte hinzu.

## Ein getestetes Auto

Ein Eintrag in `data/tested.json` mit der Nummer des öffentlichen Berichts. Dann `python tools/readme_languages.py`
ausführen.
