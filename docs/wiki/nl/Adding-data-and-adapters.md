<!-- en: dc3e4280 -->
# Gegevens en adapters toevoegen

De korte versie van de meest voorkomende wijzigingen. De lange versie staat in
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Nog geen code? Een
[melding](Reporting-a-problem.md) met een bron helpt ook.

## Een voertuig

1. Voeg een regel toe aan het bijpassende bestand in `data/vehicles/`, één per modelgeneratie, met de bron in de laatste
   kolom. Een nieuw merk komt eerst in `brands.csv`.
2. Weet je precies waar de aansluiting zit, voeg die dan toe aan `data/obd_sockets.csv`.
3. Draai de generatoren en de tests:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Een foutcode

1. Algemene codes staan in `tools/dtc/generic.py` en `extended.csv`, fabrikantcodes in `brand_codes.csv` en `brands.py`.
2. Noem de bron. Een code geldt als *bevestigd* met twee onafhankelijke bronnen, anders als *enkel*, en de app zegt dat ook.
3. Draai `python tools/gen_dtc.py`. Nieuwe teksten hebben alle talen nodig, zie [Vertalingen](Translations.md).

## Een regeleenheid

Voeg een regel toe aan het bestand van het merk in `data/ecus/` met het adres, de namen in het Duits en Engels en de bron.
Draai `python tools/gen_ecus.py`. Kan het bevragen van de eenheid het alarm van de auto laten afgaan, markeer dat dan in de
kolom `alarm`.

## Fabrikantwaarden

Een CSV in `data/pids/` in het formaat van de app Torque met een paar kolommen extra. Elke waarde noemt haar bron. Draai
`python tools/gen_pids.py` en probeer het pakket daarna op een opname:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Waarden in `data/obdb/` en `data/opendbc/` komen uit andere projecten. Verbeter ze daar.

## Een adapter

1. Een nieuwe weg naar een ELM327 implementeert `Transport` in `caruspex-link`. Een K-lijnkabel implementeert `ByteStream`.
   Een netwerk- of CAN-interface komt in `caruspex-net` en eindigt in iets dat antwoordt als een ELM327.
2. Test het tegen een nabootsing van het apparaat.
3. Voeg een taak toe in de worker, een commando en de keuze op de pagina Verbinden.
4. Beschrijf het op de website en in deze wiki, en voeg het toe aan het formulier voor het testverslag.

## Een geteste auto

Een vermelding in `data/tested.json` met het nummer van de openbare melding. Draai daarna `python tools/readme_languages.py`.
