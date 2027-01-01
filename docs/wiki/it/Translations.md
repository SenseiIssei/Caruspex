<!-- en: 0da638ac -->
# Traduzioni

Caruspex parla 20 lingue: arabo, ebraico, ceco, cinese (semplificato e tradizionale), coreano, francese, giapponese, hindi, indonesiano, inglese, italiano, olandese,
polacco, portoghese, russo, spagnolo, tedesco, turco e ucraino. Se un testo nella tua lingua suona sbagliato, dimmelo. Non
serve essere sviluppatori.

## Correggere un testo

1. Trovalo in `translations/<code>/`. L'originale inglese con lo stesso id è in `translations/source/`.
2. I testi più nuovi dell'interfaccia sono in `app/src/i18n/new-texts/`, con tutte le lingue di un testo insieme.
3. Cambia solo il testo, non l'id, e apri una pull request. Oppure [apri una segnalazione](Reporting-a-problem.md) con il
   testo vecchio e quello migliore.

Il cinese tradizionale non ha una cartella: nasce durante la compilazione dai testi semplificati, con le coppie di parole di
`translations/zh-Hant.txt`. Se una parola è sbagliata, correggi lì la coppia.

## Regole

- Mantieni i segnaposto come `%1` e `%n`, gli a capo, i codici errore e nomi come OBD, ELM327 o UDS.
- Usa le parole che userebbe un meccanico del tuo paese, semplici e cordiali.
- Niente trattini lunghi. Usa una virgola, due punti o un trattino semplice.

La guida completa è [TRANSLATING.md](../../translations/TRANSLATING.md).

## Per sviluppatori

Il tedesco e l'inglese sono scritti nel codice, `l("German", "English")` in Rust. Il testo inglese è la chiave, quindi
modificandolo le sue traduzioni si perdono.

```bash
python tools/i18n_rust.py              # quali testi mancano
python tools/i18n_rust.py --strict     # fallisce finché a una lingua ne manca uno
```

## Sito web e wiki

Il sito web è in `docs/site/content/<code>/`, questo wiki in `docs/wiki/<code>/`, vedi
[Modificare questo wiki](Editing-this-wiki.md). Una nuova lingua tocca molti punti, quindi apri prima una segnalazione.
