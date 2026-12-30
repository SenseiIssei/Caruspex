<!-- en: 0da638ac -->
# Traducciones

Caruspex habla 20 idiomas: árabe, hebreo, chino (simplificado y tradicional), checo, neerlandés, inglés, francés, alemán, hindi, indonesio, italiano, japonés,
coreano, polaco, portugués, ruso, español, turco y ucraniano. Si un texto suena mal en el tuyo, dímelo, por favor. No
hace falta ser desarrollador.

## Corregir un texto

1. Búscalo en `translations/<code>/`. El original en inglés con el mismo identificador está en `translations/source/`.
2. Los textos más nuevos de la interfaz están en `app/src/i18n/new-texts/`, con todos los idiomas de un texto juntos.
3. Cambia solo el texto, no el identificador, y abre un pull request. O [abre una incidencia](Reporting-a-problem.md) con el texto antiguo y
   el mejorado.

El chino tradicional no tiene carpeta: se genera al compilar a partir de los textos simplificados con los pares de palabras de
`translations/zh-Hant.txt`. Si una palabra está mal, corrige allí el par.

## Reglas

- Conserva los marcadores como `%1` y `%n`, los saltos de línea, los códigos de avería y nombres como OBD, ELM327 o UDS.
- Usa las palabras que usaría un mecánico de tu país, sencillas y cercanas.
- Sin rayas largas. Usa una coma, dos puntos o un guion normal.

La guía completa es [TRANSLATING.md](../../translations/TRANSLATING.md).

## Para desarrolladores

El alemán y el inglés están escritos en el código, `l("German", "English")` en Rust. El texto en inglés es la clave, así que al cambiarlo se pierden
sus traducciones.

```bash
python tools/i18n_rust.py              # qué textos faltan
python tools/i18n_rust.py --strict     # falla mientras a algún idioma le falte uno
```

## Sitio web y wiki

El sitio web está en `docs/site/content/<code>/`, esta wiki en `docs/wiki/<code>/`, consulta
[Editar esta wiki](Editing-this-wiki.md). Un idioma nuevo afecta a muchos sitios, así que abre antes una incidencia, por favor.
