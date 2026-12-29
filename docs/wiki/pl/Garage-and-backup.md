<!-- en: 3c0b36cc -->
# Garaż i kopia zapasowa

Każde auto, które widział Caruspex, dostaje wpis w **Garażu**, zwykle rozpoznawany po VIN. Wszystko zostaje na twoim
urządzeniu.

## Co ma auto

| Zakładka | Co w niej jest |
|---|---|
| Przebieg | każda kontrola z wynikiem, usterkami i stanem licznika; ostrzeżenie, gdy licznik się cofnął |
| Serwis | co i kiedy trzeba zrobić, według przebiegu lub czasu; **Do kalendarza** zapisuje terminy jako plik dla telefonu lub komputera |
| Przejazdy | przejazdy z komputera pokładowego |
| Dziennik tankowań | tankowania; dwa do pełna dają rzeczywiste zużycie |
| Skanowania | ostatnie skanowania wszystkich sterowników i co się między nimi zmieniło |
| Testy podzespołów | jak blisko granic są z czasem własne testy auta |
| Uwaga | wszystko, co chcesz zapamiętać, pojemność zbiornika paliwa oraz paliwo i pojemność silnika używane przez komputer pokładowy |

## Auta bez VIN

Wiele starszych aut nie podaje VIN. Caruspex rozpoznaje je po innych rzeczach, na przykład po numerze seryjnym sterownika
silnika. Jeśli nie ma pewności, pyta.

- **Dodaj samochód bez VIN** tworzy takie auto ręcznie.
- **Ten adapter zostaje na stałe w tym pojeździe** przypisuje adapter do jednego auta. To pomaga, gdy auto nie podaje zupełnie
  nic.
- Jeśli to było nie to auto, **To nie ten pojazd: zapisz jako nowy samochód** to naprawia.
- Wybierz model na stronie startowej. Opisy usterek i dodatkowe wartości będą się do niego odnosić, także następnym razem.

## Kopia zapasowa

1. **Kopia zapasowa garażu** zapisuje wszystko do jednego pliku JSON.
2. **Wczytaj kopię zapasową** dodaje auta z takiego pliku. Niczego nie usuwa, a auto, które jest w obu,
   zostaje połączone. W przypadku samochodu, który już jest w garażu, z kopii zapasowej przywracane są pojemność zbiornika i jej źródło, paliwo oraz pojemność silnika. Jeśli któraś wartość się różni, Caruspex pokazuje zmiany i pyta przed ich zastąpieniem. Anulowanie powoduje, że nic nie zostanie wczytane. Jeśli kopia zapasowa nie zawiera prawidłowej wartości, samochód zachowuje bieżącą wartość, a Caruspex o tym informuje.

Tak też przenosisz garaż na inny komputer. Plik zawiera pełne numery VIN i twoje notatki, więc nie publikuj go
w sieci.

**Usuń** kasuje jedno auto razem z historią. Tego nie da się cofnąć.

## Gdzie są pliki

**Otwórz miejsce przechowywania** w ustawieniach otwiera folder. Garaż to jeden plik, `garage.json`. Jeśli nie da się go
otworzyć, bo na przykład trzyma go program do kopii zapasowych, Caruspex o tym informuje i próbuje ponownie. Jeśli jest
uszkodzony, nie zostaje nadpisany, a trzy ostatnie kopie są zachowywane.
