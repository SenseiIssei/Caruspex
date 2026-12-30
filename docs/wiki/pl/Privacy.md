<!-- en: 6e005ab5 -->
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
- **Nic więcej samo z siebie.** Przyciski takie jak *Zgłoś na GitHubie* tylko otwierają przeglądarkę.
- **Co to było w końcu?** zostaje na twoim urządzeniu. Gdy naciśniesz **Udostępnij**, najpierw widzisz tekst, potem otwiera się
  GitHub albo twój program pocztowy. Nie ma w nim VIN, ale nie jest anonimowy.
- **[Programy AI](AI-programs.md)**, tylko jeśli któryś ustawisz: Caruspex przekazuje swoje odpowiedzi temu programowi, a
  większość programów wysyła je dalej do producenta AI. VIN jest w nich skrócony.
- Adaptery z Wi-Fi i kable sieciowe zostają w twojej sieci lokalnej.
- Wersja na iPhone'a nie sprawdza aktualizacji. Przy wersji testowej z TestFlight obowiązują zasady Apple.

## Zanim coś przekażesz dalej

| Plik | Zawiera |
|---|---|
| Raport z testu | bez VIN i numeru rejestracyjnego |
| Raport o problemie | VIN bez siedmiu ostatnich znaków, bez numerów seryjnych, bez adresów, za to z użytymi stronami i przyciskami |
| Udostępnione nagranie | VIN bez ostatnich cyfr, bez godziny |
| Raport diagnostyczny, kopia zapasowa garażu, plik dziennika | **pełny VIN** |

Pełna strona o prywatności jest na [stronie internetowej](https://senseiissei.github.io/Caruspex/en/privacy.html).
