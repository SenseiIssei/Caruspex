# Data and generators

The knowledge of Caruspex lives in text files. Python scripts turn them into Rust tables, which are built into the program.
**Never edit a file in a `generated` folder**: change its source and run the generator. The CI compares both.

| Data | Source | Generator |
|---|---|---|
| Fault codes, causes, checks | `tools/dtc/` | `tools/gen_dtc.py` |
| Vehicles, spots of the socket | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Control unit addresses | `data/ecus/` | `tools/gen_ecus.py` |
| Packs of maker values | `data/pids/` | `tools/gen_pids.py` |
| Values from OBDb and opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Engine codes | `data/engines/` | `tools/gen_engines.py` |
| Maker codes of the VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Dimensions | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Chinese, Japanese and Korean names of the cars | `data/names/` | `tools/gen_names.py` |
| Body shapes for the 3D view | `data/shapes/` | `tools/gen_shapes.py` |
| Recalls | the authorities | `tools/gen_recalls.py` |
| Tested cars | `data/tested.json` | `tools/readme_languages.py` |

The columns of every file are explained at the top of its generator.

## Rules for data

- **Every row needs a source**, and the source has to be free: public domain, CC0, CC BY, CC BY-SA or a permissive licence.
- Nothing from maker software, paid databases, paid standards, forums, leaked documents or GPL projects.
- Take the fact, not the wording. The texts are Caruspex's own.
- Data under CC BY-SA stays in a folder of its own with its licence.
- A wrong formula is worse than none. If the source is not sure, leave the value out.

All sources that were looked at, also the unusable ones, are in [docs/code-sources.md](../code-sources.md).

## Network

The generators work offline. Only the ones with `--fetch` download from their source, into the folder `.cache`. Once a month
a workflow looks for news at the sources and opens an issue.
