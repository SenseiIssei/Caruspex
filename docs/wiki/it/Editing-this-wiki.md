<!-- en: c79a2a32 -->
# Modificare questo wiki

Questo wiki è generato dalla cartella [docs/wiki](../wiki) del repository. **Non modificarlo nell'interfaccia web**: il
prossimo aggiornamento lo sovrascriverebbe. Apri invece una pull request, oppure [dimmi](Reporting-a-problem.md) cosa non va.

## Come è scritta una pagina

- Il nome del file è il titolo: `Health-check.md` diventa "Health check". La prima riga lo ripete come intestazione.
- I link sono relativi: `Glossary.md#adapters` per una pagina, `../ARCHITECTURE.md` per un documento, `../screenshot-live.png`
  per un'immagine.
- I numeri che esistono già altrove non si scrivono a mano. Un segnaposto tra doppie parentesi graffe li prende dalla
  sorgente, vedi `FACTS` in [tools/wiki.py](../../tools/wiki.py).
- Ogni pagina è presente in `_Sidebar.md`.
- Descrivi la versione pubblicata, solo ciò che è vero, e di' cosa non è stato testato.

## Altre lingue

Ogni lingua ha una cartella con gli stessi nomi di file, per esempio `docs/wiki/de/Health-check.md`. Le sue pagine hanno le
stesse intestazioni nello stesso ordine, e i link restano esattamente come nella pagina inglese, ancore comprese. La prima
riga contiene l'impronta della pagina inglese che è stata tradotta:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Quando in seguito la pagina inglese cambia, la traduzione riceve un avviso in cima finché qualcuno non la aggiorna.

## Controllo

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

Il primo comando trova link rotti, pagine mancanti e nomi sbagliati. Il secondo scrive le pagine finite per darci
un'occhiata. Dopo il merge, il workflow [wiki.yml](../../.github/workflows/wiki.yml) le copia qui.
