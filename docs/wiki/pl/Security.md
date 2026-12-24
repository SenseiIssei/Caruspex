<!-- en: 1dedbbbb -->
# Bezpieczeństwo IT

## Zgłaszanie luki w zabezpieczeniach

Proszę **nie** w publicznym zgłoszeniu. Użyj [prywatnego formularza](https://github.com/SenseiIssei/Caruspex/security/advisories/new) na
GitHubie. Widzę go tylko ja. Możesz pisać po niemiecku lub po angielsku. Co napisać i co dzieje się dalej, opisuje
[polityka bezpieczeństwa](../../SECURITY.md).

Słabości aut i adapterów to sprawa ich producentów.

## Co cię chroni

- Aktualizacje są instalowane tylko z ważnym podpisem jednego z dwóch kluczy.
- Program nie otwiera żadnego portu do sieci i nie uruchamia kodu z plików ani z internetu.
- Twoje własne zapytania i wpisywane polecenia przechodzą przez listę, która przepuszcza tylko odczyt.
- Każde wydanie można [sprawdzić](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Zależności są sprawdzane w publicznych listach znanych luk po każdej zmianie i co tydzień.

## Co możesz zrobić

- Pobieraj tylko ze [strony wydań](https://github.com/SenseiIssei/Caruspex/releases).
- Otwieraj nagrania, listy wartości i modele 3D tylko od osób, którym ufasz.
- Wyciągnij adapter po skończonej pracy. Wiele z nich jest dostępnych dla każdego w pobliżu.
- Aktualizuj Caruspex. Poprawki dostaje tylko najnowsza wersja.

## Akt o cyberodporności (Cyber Resilience Act)

Caruspex to wolne oprogramowanie, niezarabiające, tworzone przez osobę prywatną. Według mojego rozumienia tego prawa UE nie jest więc
produktem wprowadzanym do obrotu i obowiązki z niego nie mają zastosowania. Mimo to wiele z nich spełniam. Nie ma oznakowania CE ani obietnicy
wsparcia. To nie jest porada prawna.

| Dokument | Co w nim jest |
|---|---|
| [Zakres](../cra/scope.md) | dlaczego prawo dziś nie ma zastosowania |
| [Ocena ryzyka](../cra/risk-assessment.md) | co może pójść źle i co się z tym robi |
| [Wymagania](../cra/requirements.md) | każde wymaganie i gdzie jest w kodzie |
| [Wsparcie](../cra/support.md) | czego się spodziewać, a czego nie |
| [Informacje dla użytkownika](../cra/user-information.md) | informacje, których wymaga prawo |
| [Plan awaryjny](../cra/incident.md) | kroki, gdy coś się stanie |
