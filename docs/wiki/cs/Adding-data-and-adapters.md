<!-- en: dc3e4280 -->
# Přidání dat a adaptérů

Zkrácená podoba nejčastějších změn. Dlouhá je v
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Zatím neumíte programovat? Pomůže i
[zpráva](Reporting-a-problem.md) se zdrojem.

## Vozidlo

1. Přidejte řádek do příslušného souboru v `data/vehicles/`, jeden na modelovou generaci, se zdrojem v posledním
   sloupci. Nová značka patří nejdřív do `brands.csv`.
2. Pokud znáte přesné místo zásuvky, přidejte ho do `data/obd_sockets.csv`.
3. Spusťte generátory a testy:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Chybový kód

1. Obecné kódy jsou v `tools/dtc/generic.py` a `extended.csv`, kódy výrobců v `brand_codes.csv` a `brands.py`.
2. Uveďte zdroj. Kód se počítá jako *confirmed* se dvěma nezávislými zdroji, jinak jako *single*, a aplikace to říká.
3. Spusťte `python tools/gen_dtc.py`. Nové texty potřebují všechny jazyky, viz [Překlady](Translations.md).

## Řídicí jednotka

Přidejte řádek do souboru značky v `data/ecus/` s adresou, názvy v němčině a angličtině a zdrojem. Spusťte
`python tools/gen_ecus.py`. Pokud dotaz na jednotku může spustit alarm auta, označte ji ve sloupci `alarm`.

## Hodnoty výrobce

CSV v `data/pids/` ve formátu aplikace Torque s několika sloupci navíc. Každá hodnota uvádí svůj zdroj. Spusťte
`python tools/gen_pids.py` a potom sadu vyzkoušejte na záznamu:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Hodnoty v `data/obdb/` a `data/opendbc/` pocházejí z jiných projektů. Opravujte je tam.

## Adaptér

1. Nová cesta k ELM327 implementuje `Transport` v `caruspex-link`. Kabel na K-linku implementuje `ByteStream`. Síťové
   nebo CAN rozhraní patří do `caruspex-net` a končí v něčem, co odpovídá jako ELM327.
2. Otestujte ho proti napodobenině zařízení.
3. Přidejte úlohu do pracovního vlákna, příkaz a volbu na stránku Připojit.
4. Zdokumentujte ho na webu a v této wiki a přidejte ho do formuláře zprávy o testu.

## Otestované auto

Záznam v `data/tested.json` s číslem veřejné zprávy. Potom spusťte `python tools/readme_languages.py`.
