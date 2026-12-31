<!-- en: bbd42c89 -->
# Gegevens en generatoren

De kennis van Caruspex staat in tekstbestanden. Python-scripts maken er Rust-tabellen van, die in het programma worden
ingebouwd. **Bewerk nooit een bestand in een map `generated`**: wijzig de bron en draai de generator. De CI vergelijkt beide.

| Gegevens | Bron | Generator |
|---|---|---|
| Foutcodes, oorzaken, controles | `tools/dtc/` | `tools/gen_dtc.py` |
| Voertuigen, plek van de aansluiting | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Adressen van regeleenheden | `data/ecus/` | `tools/gen_ecus.py` |
| Pakketten met fabrikantwaarden | `data/pids/` | `tools/gen_pids.py` |
| Waarden uit OBDb en opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Motorcodes | `data/engines/` | `tools/gen_engines.py` |
| Fabrikantcodes in het VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Afmetingen | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Chinese, Japanse en Koreaanse namen van de auto's | `data/names/` | `tools/gen_names.py` |
| Carrosserievormen voor de 3D-weergave | `data/shapes/` | `tools/gen_shapes.py` |
| Terugroepacties | de overheidsinstanties | `tools/gen_recalls.py` |
| Geteste auto's | `data/tested.json` | `tools/readme_languages.py` |

De kolommen van elk bestand worden bovenaan zijn generator uitgelegd.

## Regels voor gegevens

- **Elke regel heeft een bron nodig**, en die bron moet vrij zijn: publiek domein, CC0, CC BY, CC BY-SA of een permissieve
  licentie.
- Niets uit software van fabrikanten, betaalde databanken, betaalde normen, forums, gelekte documenten of GPL-projecten.
- Neem het feit over, niet de bewoording. De teksten zijn van Caruspex zelf.
- Gegevens onder CC BY-SA blijven in een eigen map met hun licentie.
- Een verkeerde formule is erger dan geen formule. Is de bron niet zeker, laat de waarde dan weg.

Alle bronnen die bekeken zijn, ook de onbruikbare, staan in [docs/code-sources.md](../code-sources.md).

## Netwerk

De generatoren werken offline. Alleen die met `--fetch` downloaden van hun bron, in de map `.cache`. Eens per maand kijkt een
workflow of er bij de bronnen nieuws is en opent dan een issue.
