<!-- en: dc3e4280 -->
# Añadir datos y adaptadores

La versión corta de los cambios más habituales. La versión larga está en
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). ¿Todavía no programas? Un
[informe](Reporting-a-problem.md) con su fuente también ayuda.

## Un vehículo

1. Añade una fila al archivo correspondiente de `data/vehicles/`, una por generación de modelo, con su fuente en la última columna. Una
   marca nueva va primero en `brands.csv`.
2. Si sabes el sitio exacto de la toma, añádelo a `data/obd_sockets.csv`.
3. Ejecuta los generadores y las pruebas:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Un código de avería

1. Los códigos genéricos están en `tools/dtc/generic.py` y `extended.csv`, los de fabricante en `brand_codes.csv` y `brands.py`.
2. Indica la fuente. Un código cuenta como *confirmado* con dos fuentes independientes, si no como *única fuente*, y la app lo dice.
3. Ejecuta `python tools/gen_dtc.py`. Los textos nuevos necesitan todos los idiomas, consulta [Traducciones](Translations.md).

## Una unidad de control

Añade una fila al archivo de la marca en `data/ecus/` con la dirección, los nombres en alemán e inglés y la fuente. Ejecuta
`python tools/gen_ecus.py`. Si consultar la unidad puede disparar la alarma del coche, márcalo en la columna `alarm`.

## Valores del fabricante

Un CSV en `data/pids/` con el formato de la app Torque y algunas columnas más. Cada valor indica su fuente. Ejecuta
`python tools/gen_pids.py` y prueba el paquete con una grabación:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Los valores de `data/obdb/` y `data/opendbc/` vienen de otros proyectos. Corrígelos allí.

## Un adaptador

1. Una forma nueva de llegar a un ELM327 implementa `Transport` en `caruspex-link`. Un cable de línea K implementa `ByteStream`. Una
   interfaz de red o CAN va en `caruspex-net` y termina en algo que responde como un ELM327.
2. Pruébalo contra una imitación del aparato.
3. Añade un trabajo en el worker, un comando y la opción en la página Conectar.
4. Documéntalo en el sitio web y en esta wiki, y añádelo al formulario de informe de prueba.

## Un coche probado

Una entrada en `data/tested.json` con el número del informe público. Después ejecuta `python tools/readme_languages.py`.
