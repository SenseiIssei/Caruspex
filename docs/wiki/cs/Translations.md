<!-- en: 0da638ac -->
# Překlady

Caruspex mluví 20 jazyky: arabsky, hebrejsky, čínsky (zjednodušené i tradiční znaky), česky, nizozemsky, anglicky, francouzsky, německy, hindsky, indonésky,
italsky, japonsky, korejsky, polsky, portugalsky, rusky, španělsky, turecky a ukrajinsky. Pokud nějaký text ve vašem
jazyce zní špatně, dejte mi prosím vědět. Nemusíte být vývojář.

## Oprava textu

1. Najděte ho v `translations/<code>/`. Anglický originál se stejným id je v `translations/source/`.
2. Novější texty rozhraní jsou v `app/src/i18n/new-texts/`, všechny jazyky jednoho textu pohromadě.
3. Změňte jen text, ne id, a otevřete pull request. Nebo [založte issue](Reporting-a-problem.md) se starým a lepším
   textem.

Tradiční čínština nemá složku: vzniká při sestavení ze zjednodušených textů podle dvojic slov v
`translations/zh-Hant.txt`. Pokud je v ní nějaké slovo špatně, opravte tam danou dvojici.

## Pravidla

- Zachovejte zástupné znaky jako `%1` a `%n`, zalomení řádků, chybové kódy a názvy jako OBD, ELM327 nebo UDS.
- Používejte slova, která by použil mechanik ve vaší zemi, prostě a přátelsky.
- Žádné dlouhé pomlčky. Použijte čárku, dvojtečku nebo obyčejný spojovník.

Celý návod je [TRANSLATING.md](../../translations/TRANSLATING.md).

## Pro vývojáře

Němčina a angličtina se píšou přímo do kódu, `l("German", "English")` v Rustu. Anglický text je klíč, takže jeho
změnou se ztratí jeho překlady.

```bash
python tools/i18n_rust.py              # které texty chybějí
python tools/i18n_rust.py --strict     # selže, dokud některému jazyku nějaký chybí
```

## Web a wiki

Web je v `docs/site/content/<code>/`, tato wiki v `docs/wiki/<code>/`, viz
[Úprava této wiki](Editing-this-wiki.md). Nový jazyk se dotkne mnoha míst, proto prosím nejdřív založte issue.
