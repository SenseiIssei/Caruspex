<!-- en: c79a2a32 -->
# Editar esta wiki

Esta wiki se genera a partir de la carpeta [docs/wiki](../wiki) del repositorio. **No la edites en la interfaz web**: la siguiente
actualización la sobrescribiría. Abre en su lugar un pull request, o [dime](Reporting-a-problem.md) qué está mal.

## Cómo se escribe una página

- El nombre del archivo es el título: `Health-check.md` se convierte en "Health check". La primera línea lo repite como encabezado.
- Los enlaces son relativos: `Glossary.md#adapters` para una página, `../ARCHITECTURE.md` para un documento, `../screenshot-live.png` para una
  imagen.
- Las cifras que ya existen en otro sitio no se escriben a mano. Un marcador entre llaves dobles las toma de la fuente, consulta `FACTS`
  en [tools/wiki.py](../../tools/wiki.py).
- Todas las páginas figuran en `_Sidebar.md`.
- Describe la versión publicada, solo lo que es cierto, y di lo que no se ha probado.

## Otros idiomas

Cada idioma tiene una carpeta con los mismos nombres de archivo, por ejemplo `docs/wiki/de/Health-check.md`. Sus páginas tienen los mismos
encabezados en el mismo orden, y sus enlaces quedan exactamente como en la página en inglés, anclas incluidas. La primera línea guarda la
huella de la página en inglés que se tradujo:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Cuando más adelante cambia la página en inglés, la traducción muestra un aviso arriba hasta que alguien la actualiza.

## Comprobación

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

El primer comando encuentra enlaces rotos, páginas que faltan y nombres erróneos. El segundo escribe las páginas terminadas para revisarlas. Tras el
merge, el workflow [wiki.yml](../../.github/workflows/wiki.yml) las copia aquí.
