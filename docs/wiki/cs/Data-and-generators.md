<!-- en: bbd42c89 -->
# Data a generátory

Znalosti Caruspexu žijí v textových souborech. Skripty v Pythonu z nich dělají tabulky v Rustu, které se zabudují do
programu. **Nikdy neupravujte soubor ve složce `generated`**: změňte jeho zdroj a spusťte generátor. CI obojí porovnává.

| Data | Zdroj | Generátor |
|---|---|---|
| Chybové kódy, příčiny, kontroly | `tools/dtc/` | `tools/gen_dtc.py` |
| Vozidla, místa zásuvek | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Adresy řídicích jednotek | `data/ecus/` | `tools/gen_ecus.py` |
| Sady hodnot výrobce | `data/pids/` | `tools/gen_pids.py` |
| Hodnoty z OBDb a opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Kódy motorů | `data/engines/` | `tools/gen_engines.py` |
| Kódy výrobce z VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Rozměry | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Čínské, japonské a korejské názvy aut | `data/names/` | `tools/gen_names.py` |
| Tvary karoserie pro 3D pohled | `data/shapes/` | `tools/gen_shapes.py` |
| Svolávací akce | úřady | `tools/gen_recalls.py` |
| Otestovaná auta | `data/tested.json` | `tools/readme_languages.py` |

Sloupce každého souboru jsou vysvětlené na začátku jeho generátoru.

## Pravidla pro data

- **Každý řádek potřebuje zdroj** a zdroj musí být volný: volné dílo, CC0, CC BY, CC BY-SA nebo permisivní licence.
- Nic ze softwaru výrobců, placených databází, placených norem, fór, uniklých dokumentů ani projektů pod GPL.
- Přebírejte fakt, ne formulaci. Texty jsou vlastní texty Caruspexu.
- Data pod CC BY-SA zůstávají ve vlastní složce se svou licencí.
- Špatný vzorec je horší než žádný. Když si zdroj není jistý, hodnotu vynechejte.

Všechny prověřené zdroje, i ty nepoužitelné, jsou v [docs/code-sources.md](../code-sources.md).

## Síť

Generátory fungují offline. Jen ty s `--fetch` stahují ze svého zdroje do složky `.cache`. Jednou za měsíc workflow
hledá novinky u zdrojů a založí issue.
