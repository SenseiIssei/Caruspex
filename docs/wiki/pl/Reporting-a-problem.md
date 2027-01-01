<!-- en: c2b7611d -->
# Zgłaszanie problemu

## Najprostszy sposób

Naciśnij **Zgłoś problem** na pasku tytułu lub w ustawieniach. Caruspex tworzy raport na twoim urządzeniu i pokazuje ci
**dokładny tekst**, zanim cokolwiek się z nim stanie. Dopisz zdanie, jeśli chcesz, a potem wybierz:

| Sposób | Kto co widzi |
|---|---|
| **Zgłoś na GitHubie** | raport jest publiczny, z nazwą twojego konta |
| **Wyślij e-mailem** | dostaję go tylko ja, z twoim adresem e-mail |
| **Wyślij anonimowo** | dostaję go tylko ja, bez twojego imienia; serwer widzi twój adres IP i go nie zapisuje |

Możesz go też skopiować albo zapisać. Jeśli serwer jest nieosiągalny, raport czeka na twoim urządzeniu i wychodzi później. Długi raport jest dołączany w postaci spakowanej, jako jedno długie słowo na końcu. Jeśli nawet wtedy jest za długi, Caruspex go kopiuje i mówi, gdzie go wkleić.

| W raporcie | Nigdy w raporcie |
|---|---|
| wersja, system, język | siedem ostatnich znaków VIN |
| komunikat błędu | numery seryjne i numer immobilizera |
| rodzaj adaptera i protokół | adresy i nazwa adaptera |
| marka, model i rocznik auta | twoje notatki w garażu |
| ostatnie zapytania do auta z odpowiedziami | twój folder domowy |
| ostatnie strony i przyciski oraz to, co robił program | to, co wpisano gdziekolwiek indziej |

## Brakuje sterowników albo nie można się połączyć

Naciśnij **Sprawdź całe auto**. Przycisk jest obok błędu, gdy połączenie się nie uda, na stronie startowej, gdy nie znaleziono sterowników, w oknie zgłaszania problemu i w ustawieniach. Włącz zapłon, stój i poczekaj kilka minut. Caruspex tylko odczytuje: adapter, auto, każdą wartość jeden raz, usterki i każdy sterownik.

Na końcu jest **jeden plik** ze wszystkim, co powiedziały adapter i auto, z czasami. Najpierw możesz wszystko obejrzeć; czego nigdy nie ma w zgłoszeniu, tego nie ma i tam. **Wyślij plik** wysyła go na mój serwer i pokazuje numer, który możesz podać na GitHubie. Jeśli to się nie uda: **Zapisz i otwórz pocztę** zapisuje plik, pokazuje go w folderze i otwiera wiadomość do mnie: przeciągnij do niej plik. Nie wstawiaj go na GitHub, tam każdy może go przeczytać.

## Którą drogą

| Co | Gdzie |
|---|---|
| coś nie działa | [zgłoszenie błędu](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| działa albo nie działa na moim aucie | [raport z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| czegoś mi brakuje | [propozycja funkcji](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| mam pytanie | [dyskusje](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| luka w zabezpieczeniach | prywatnie, zobacz [Bezpieczeństwo IT](Security.md) |
| pytanie albo brak konta na GitHubie | mail na [dev@senseiissei.dev](mailto:dev@senseiissei.dev) |

Możesz pisać po niemiecku lub po angielsku.

## Co pomaga najbardziej

1. Wersja Caruspex i twojego systemu.
2. Marka, model, rocznik i silnik auta.
3. Adapter, z nazwą nadrukowaną na obudowie.
4. Jakie były twoje kroki, czego oczekujesz i co się stało.
5. [Nagranie](Reports-and-recordings.md#recordings) zrobione przyciskiem **Udostępnij nagranie**.

**Wszystko na GitHubie jest publiczne.** Nie publikuj pełnego VIN, numeru rejestracyjnego ani swojego nazwiska.

Zajmuję się Caruspex sam, w wolnym czasie. Czytam każdy raport, ale nie mogę obiecać, kiedy do niego dotrę.
