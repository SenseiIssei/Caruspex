<!-- en: 86041b7b -->
# Tłumaczenia

Caruspex mówi w 19 językach: arabskim, hebrajskim, chińskim, czeskim, niderlandzkim, angielskim, francuskim, niemieckim, hindi, indonezyjskim, włoskim, japońskim,
koreańskim, polskim, portugalskim, rosyjskim, hiszpańskim, tureckim i ukraińskim. Jeśli jakiś tekst w twoim brzmi źle, daj mi znać. Nie
musisz być programistą.

## Poprawianie tekstu

1. Znajdź go w `translations/<code>/`. Angielski oryginał z tym samym identyfikatorem jest w `translations/source/`.
2. Nowsze teksty interfejsu są w `app/src/i18n/new-texts/`, wszystkie języki jednego tekstu razem.
3. Zmień tylko tekst, nie identyfikator, i otwórz pull request. Albo [otwórz zgłoszenie](Reporting-a-problem.md) ze starym i
   lepszym tekstem.

## Zasady

- Zachowaj znaczniki takie jak `%1` i `%n`, podziały wierszy, kody usterek i nazwy takie jak OBD, ELM327 czy UDS.
- Używaj słów, jakich użyłby mechanik w twoim kraju, prosto i przyjaźnie.
- Bez długich myślników. Użyj przecinka, dwukropka albo zwykłego łącznika.

Cały przewodnik to [TRANSLATING.md](../../translations/TRANSLATING.md).

## Dla programistów

Niemiecki i angielski są pisane w kodzie, `l("German", "English")` w Rust. Angielski tekst jest kluczem, więc jego zmiana usuwa
jego tłumaczenia.

```bash
python tools/i18n_rust.py              # których tekstów brakuje
python tools/i18n_rust.py --strict     # kończy się błędem, gdy w którymś języku czegoś brakuje
```

## Strona internetowa i wiki

Strona jest w `docs/site/content/<code>/`, to wiki w `docs/wiki/<code>/`, zobacz
[Edytowanie wiki](Editing-this-wiki.md). Nowy język dotyka wielu miejsc, więc najpierw otwórz zgłoszenie.
