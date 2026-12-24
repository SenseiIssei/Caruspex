<!-- en: ad612b92 -->
# Garaż i kopia zapasowa

Każde auto, które widział Caruspex, dostaje wpis w **Garażu**, rozpoznawany po VIN. Wszystko zostaje na twoim urządzeniu.

## Co ma auto

| Zakładka | Co w niej jest |
|---|---|
| Przebieg | każda kontrola z wynikiem, usterkami i stanem licznika; ostrzeżenie, gdy licznik się cofnął |
| Serwis | co i kiedy trzeba zrobić, według przebiegu lub czasu |
| Przejazdy | przejazdy z komputera pokładowego |
| Dziennik tankowań | tankowania; dwa do pełna dają rzeczywiste zużycie |
| Skanowania | ostatnie skanowania wszystkich sterowników i co się między nimi zmieniło |
| Testy podzespołów | jak blisko granic są z czasem własne testy auta |
| Uwaga | wszystko, co chcesz zapamiętać |

Starszych aut bez VIN w sterowniku nie da się ponownie rozpoznać.

## Kopia zapasowa

1. **Kopia zapasowa garażu** zapisuje wszystko do jednego pliku JSON.
2. **Wczytaj kopię zapasową** dodaje auta z takiego pliku. Niczego nie usuwa.

Tak też przenosisz garaż na inny komputer. Plik zawiera pełne numery VIN i twoje notatki, więc nie publikuj go
w sieci.

**Usuń** kasuje jedno auto razem z historią. Tego nie da się cofnąć.

## Gdzie są pliki

**Otwórz miejsce przechowywania** w ustawieniach otwiera folder. Garaż to jeden plik, `garage.json`. Jeśli nie da się go otworzyć,
bo na przykład trzyma go program do kopii zapasowych, Caruspex o tym informuje i próbuje ponownie. Jeśli jest uszkodzony, stary plik zostaje zachowany.
