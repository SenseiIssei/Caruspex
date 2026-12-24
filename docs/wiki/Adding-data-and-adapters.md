# Adding data and adapters

The short form of the most common changes. The long form is in
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). No code yet? A
[report](Reporting-a-problem.md) with a source helps as well.

## A vehicle

1. Add a row to the matching file in `data/vehicles/`, one per model generation, with its source in the last column. A new
   brand goes into `brands.csv` first.
2. If you know the exact spot of the socket, add it to `data/obd_sockets.csv`.
3. Run the generators and the tests:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## A fault code

1. Generic codes are in `tools/dtc/generic.py` and `extended.csv`, maker codes in `brand_codes.csv` and `brands.py`.
2. Name the source. A code counts as *confirmed* with two independent sources, otherwise as *single*, and the app says so.
3. Run `python tools/gen_dtc.py`. New texts need all languages, see [Translations](Translations.md).

## A control unit

Add a row to the file of the brand in `data/ecus/` with the address, the names in German and English and the source. Run
`python tools/gen_ecus.py`. If asking the unit can set off the alarm of the car, mark it in the column `alarm`.

## Maker values

A CSV in `data/pids/` in the format of the app Torque with a few more columns. Every value names its source. Run
`python tools/gen_pids.py`, then try the pack on a recording:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Values in `data/obdb/` and `data/opendbc/` come from other projects. Correct them there.

## An adapter

1. A new way to an ELM327 implements `Transport` in `caruspex-link`. A K-line cable implements `ByteStream`. A network or CAN
   interface goes into `caruspex-net` and ends in something that answers like an ELM327.
2. Test it against an imitation of the device.
3. Add a job in the worker, a command and the choice on the Connect page.
4. Document it on the website and in this wiki, and add it to the test report form.

## A tested car

An entry in `data/tested.json` with the number of the public report. Then run `python tools/readme_languages.py`.
