<!-- en: 1b4bbed6 -->
# Prywatność

Caruspex działa na twoim urządzeniu. Nie ma konta, chmury ani śledzenia.

## Co jest przechowywane na twoim urządzeniu

| Co | Kiedy |
|---|---|
| Ustawienia | zawsze |
| Garaż: VIN, kontrole, stan licznika, skanowania, przejazdy, twoje notatki | po połączeniu z autem |
| Dane kalibracji: odczyty wybranych przez ciebie czujników, bez daty, miejsca i VIN | tylko jeśli włączysz to dla auta |
| Nagrania, pliki CSV, raporty | tylko gdy je zapiszesz |
| Plik dziennika | tylko gdy go włączysz |
| Raporty o awariach i problemach | tylko po awarii albo gdy sam je utworzysz |

**Otwórz miejsce przechowywania** w ustawieniach pokazuje folder, **Usuń wszystkie dane** go opróżnia.

## Co idzie przez internet

- **Sprawdzanie aktualizacji**, dopiero po twoim "tak". Pyta GitHuba o najnowszą wersję. Jak przy każdej stronie, GitHub widzi twój
  adres IP. Nic o tobie ani o aucie nie jest wysyłane.
- Od wersji 0.42 jest jeszcze jedno zapytanie, i to tylko wtedy, gdy w komputerze pokładowym wybierzesz kraj dla ceny paliwa. Caruspex pobiera wtedy, najwyżej raz dziennie, mały plik ze średnimi cenami wszystkich krajów ze swojej strony, która działa na GitHubie. Wybrany kraj nie jest wysyłany. GitHub widzi twój adres IP i wersję Caruspex.
- **Zgłoszenie problemu albo plik z pełnego sprawdzenia**, tylko gdy naciśniesz **Wyślij anonimowo** albo **Wyślij plik**. Trafia na mój serwer w Niemczech i jest tam usuwane najpóźniej po 30 dniach, a kopia do naprawy błędu najpóźniej po 180 dniach. Serwer widzi twój adres IP i go nie zapisuje.
- **Nic więcej samo z siebie.** Przyciski takie jak *Zgłoś na GitHubie* tylko otwierają przeglądarkę.
- **Co to było w końcu?** zostaje na twoim urządzeniu. Gdy naciśniesz **Udostępnij**, najpierw widzisz tekst. Potem wysyłasz go anonimowo na mój serwer albo otwierasz GitHub lub swój program pocztowy; te dwie drogi nie są anonimowe. Nie ma w nim VIN.
- **[Programy AI](AI-programs.md)**, tylko jeśli któryś ustawisz: Caruspex przekazuje swoje odpowiedzi temu programowi, a
  większość programów wysyła je dalej do producenta AI. VIN jest w nich skrócony.
- Adaptery z Wi-Fi i kable sieciowe zostają w twojej sieci lokalnej.
- Od wersji 0.42 także wersja na iPhone'a z TestFlight pyta, zanim zacznie szukać aktualizacji. Dla TestFlight obowiązują zasady Apple.

## Zanim coś przekażesz dalej

| Plik | Zawiera |
|---|---|
| Raport z testu | bez VIN i numeru rejestracyjnego |
| Raport o problemie | VIN bez siedmiu ostatnich znaków, bez numerów seryjnych, bez adresów, za to z użytymi stronami i przyciskami |
| Udostępnione nagranie | VIN bez ostatnich cyfr, bez godziny |
| Raport diagnostyczny, kopia zapasowa garażu, plik dziennika | **pełny VIN** |

Pełna strona o prywatności jest na [stronie internetowej](https://senseiissei.github.io/Caruspex/en/privacy.html).
