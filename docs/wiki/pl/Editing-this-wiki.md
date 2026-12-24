<!-- en: c79a2a32 -->
# Edytowanie wiki

To wiki powstaje z folderu [docs/wiki](../wiki) w repozytorium. **Nie edytuj go w interfejsie webowym**: następna
aktualizacja by to nadpisała. Otwórz zamiast tego pull request albo [napisz mi](Reporting-a-problem.md), co jest źle.

## Jak napisana jest strona

- Nazwa pliku to tytuł: `Health-check.md` staje się "Health check". Pierwsza linia powtarza go jako nagłówek.
- Linki są względne: `Glossary.md#adapters` dla strony, `../ARCHITECTURE.md` dla dokumentu, `../screenshot-live.png` dla
  obrazka.
- Liczb, które istnieją gdzie indziej, się nie wpisuje. Znacznik w podwójnych nawiasach klamrowych pobiera je ze źródła, zobacz `FACTS`
  w [tools/wiki.py](../../tools/wiki.py).
- Każda strona jest w `_Sidebar.md`.
- Opisuj opublikowaną wersję, tylko to, co prawdziwe, i mów, czego nie przetestowano.

## Inne języki

Każdy język ma folder z tymi samymi nazwami plików, na przykład `docs/wiki/de/Health-check.md`. Jego strony mają te same
nagłówki w tej samej kolejności, a linki zostają dokładnie takie jak na stronie angielskiej, razem z kotwicami. Pierwsza linia zawiera
odcisk angielskiej strony, którą przetłumaczono:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Gdy angielska strona później się zmieni, tłumaczenie dostaje na górze uwagę, dopóki ktoś go nie zaktualizuje.

## Sprawdzanie

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

Pierwsze polecenie znajduje martwe linki, brakujące strony i błędne nazwy. Drugie zapisuje gotowe strony do obejrzenia. Po
scaleniu workflow [wiki.yml](../../.github/workflows/wiki.yml) kopiuje je tutaj.
