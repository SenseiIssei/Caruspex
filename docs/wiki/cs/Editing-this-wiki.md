<!-- en: c79a2a32 -->
# Úprava této wiki

Tato wiki vzniká ze složky [docs/wiki](../wiki) v repozitáři. **Neupravujte ji ve webovém rozhraní**: další
aktualizace by změny přepsala. Místo toho otevřete pull request, nebo [mi napište](Reporting-a-problem.md), co je špatně.

## Jak se píše stránka

- Název souboru je titulek: z `Health-check.md` je "Health check". První řádek ho opakuje jako nadpis.
- Odkazy jsou relativní: `Glossary.md#adapters` na stránku, `../ARCHITECTURE.md` na dokument, `../screenshot-live.png` na
  obrázek.
- Čísla, která existují jinde, se neopisují. Zástupný znak ve dvojitých složených závorkách je vezme ze zdroje, viz
  `FACTS` v [tools/wiki.py](../../tools/wiki.py).
- Každá stránka je uvedená v `_Sidebar.md`.
- Popisujte zveřejněnou verzi, jen to, co je pravda, a řekněte, co testováno nebylo.

## Další jazyky

Každý jazyk má složku se stejnými názvy souborů, například `docs/wiki/de/Health-check.md`. Jeho stránky mají stejné
nadpisy ve stejném pořadí a jejich odkazy zůstávají přesně jako na anglické stránce, včetně kotev. První řádek
obsahuje otisk anglické stránky, která byla přeložena:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Když se anglická stránka později změní, překlad dostane nahoře poznámku, dokud ho někdo neaktualizuje.

## Kontrola

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

První příkaz najde mrtvé odkazy, chybějící stránky a špatné názvy. Druhý zapíše hotové stránky k prohlédnutí. Po
sloučení je sem zkopíruje workflow [wiki.yml](../../.github/workflows/wiki.yml).
