<!-- en: bbd42c89 -->
# Datos y generadores

El conocimiento de Caruspex vive en archivos de texto. Unos scripts de Python los convierten en tablas de Rust, que van incorporadas en el programa.
**No edites nunca un archivo de una carpeta `generated`**: cambia su fuente y ejecuta el generador. La CI compara ambos.

| Datos | Fuente | Generador |
|---|---|---|
| Códigos de avería, causas, comprobaciones | `tools/dtc/` | `tools/gen_dtc.py` |
| Vehículos, sitios de la toma | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Direcciones de unidades de control | `data/ecus/` | `tools/gen_ecus.py` |
| Paquetes de valores de fabricante | `data/pids/` | `tools/gen_pids.py` |
| Valores de OBDb y opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Códigos de motor | `data/engines/` | `tools/gen_engines.py` |
| Códigos de fabricante del VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Dimensiones | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Nombres chinos, japoneses y coreanos de los coches | `data/names/` | `tools/gen_names.py` |
| Formas de carrocería para la vista 3D | `data/shapes/` | `tools/gen_shapes.py` |
| Llamadas a revisión | las autoridades | `tools/gen_recalls.py` |
| Coches probados | `data/tested.json` | `tools/readme_languages.py` |

Las columnas de cada archivo están explicadas al principio de su generador.

## Reglas para los datos

- **Cada fila necesita una fuente**, y la fuente tiene que ser libre: dominio público, CC0, CC BY, CC BY-SA o una licencia permisiva.
- Nada de software de fabricantes, bases de datos de pago, normas de pago, foros, documentos filtrados ni proyectos GPL.
- Toma el dato, no la redacción. Los textos son propios de Caruspex.
- Los datos bajo CC BY-SA se quedan en una carpeta propia con su licencia.
- Una fórmula errónea es peor que ninguna. Si la fuente no es segura, deja el valor fuera.

Todas las fuentes que se han examinado, también las inservibles, están en [docs/code-sources.md](../code-sources.md).

## Red

Los generadores funcionan sin conexión. Solo los que se ejecutan con `--fetch` descargan de su fuente, en la carpeta `.cache`. Una vez al mes,
un workflow busca novedades en las fuentes y abre una incidencia.
