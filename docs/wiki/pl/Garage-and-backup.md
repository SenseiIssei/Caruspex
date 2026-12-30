<!-- en: b21ffc04 -->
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
| Kalibracja | krzywe tego pojazdu i zebrane dla nich pomiary |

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

## Kalibracja

Niektóre czujniki mierzą coś związanego z wartością, którą chcesz zobaczyć, a krzywa przelicza jedno na drugie: położenie pływaka czujnika poziomu paliwa na ilość paliwa w zbiorniku, napięcie akumulatora na pozostały ładunek albo napięcie czujnika temperatury na temperaturę. `INTERP(expr:'name')` w równaniu czyta taką krzywą z nazwanej tabeli pojazdu, której punkty trzeba inaczej wpisać ręcznie do `garage.json`.

Karta **Kalibracja** pojazdu zbiera pomiary, z których można wyznaczyć taką krzywą. Każdy pojazd może mieć kilka krzywych, zapisanych w `calibration/<car>/<curve>/` obok `garage.json`.

- **Krzywe.** Dodaj krzywą z szablonu (poziom paliwa, naładowanie akumulatora, temperatura lub ciśnienie, własny czujnik) i zmień jej ustawienia: nazwę tabeli, czujnik osi x z żądaniem, pakietem i nagłówkiem, jednostkę wyjściową, czy krzywa rośnie czy maleje, opcjonalny zakres wiarygodny dla czujników z martwymi strefami, opcjonalny czujnik przepływu, którego wskazania są sumowane w czasie (zużycie paliwa na czas lub prąd akumulatora), opcjonalną pojemność, na przykład pojemność zbiornika, oraz to, których sposobów zapisu krzywa używa. Szablon poziomu paliwa przejmuje źródło poziomu paliwa i pojemność zbiornika pojazdu. Zmiana czujników krzywej, która ma już pomiary, jest odrzucana, aby nie mieszać danych z różnych czujników; zamiast tego utwórz kolejną krzywą.
- **Zbieranie danych.** Zbieranie podczas jazdy i zachowywanie surowych wartości są wyłączone, dopóki nie włączysz ich dla krzywej. Wiersz stanu mówi, czy dane są właśnie zbierane, a karta pokazuje, ile z 8 MiB pamięci pojazdu jest zajęte. Gdy pamięć jest pełna, zbieranie zostaje wstrzymane, a karta proponuje usunięcie pomiarów jednej krzywej.
- **Zapis ręczny.** Prowadzone zmierzone kroki: rozpocznij sesję, poczekaj, aż wartość będzie stabilna, przyjmij wartość początkową, dodaj zmierzoną ilość, na przykład litry z dystrybutora, i zapisz następną stabilną wartość, tyle razy, ile trzeba. Punkty odniesienia: poczekaj, aż wartość będzie stabilna, i wpisz znaną wartość rzeczywistą. Oba działają także wtedy, gdy zbieranie podczas jazdy jest wyłączone. Wymagają, aby wybrany pojazd był połączony.
- **Zebrane dane.** Pomiary są wypisane według rodzaju: przejazdy, ustabilizowane postoje, zmierzone kroki i punkty odniesienia. Każdy można wykluczyć, ponownie uwzględnić lub usunąć. Dane jednej krzywej można wyeksportować jako JSON lub JSONL, co wystarcza, aby samemu wyznaczyć krzywą i wpisać ją jako tabelę.
- **Obliczanie krzywej.** Karta **Oblicz i użyj krzywej** pokazuje używaną tabelę i obliczoną propozycję jako obraz krzywej, a dla krzywych, których wejście i wyjście mają tę samą jednostkę, także obraz odchylenia (wartość skorygowana minus wskazanie czujnika). Jego oś y biegnie od -35 % do +10 %, a wartość poniżej 0 oznacza, że wskaźnik pokazuje więcej niż wartość skorygowana. Części zakresu bez danych są rysowane linią przerywaną. Karta pokazuje wiarygodność propozycji jako liczbę na 100 (dobra, średnia lub wstępna), jaka część zakresu ma dane, oraz szacowaną pojemność, jeśli jest. Wybierz metodę obliczeń spośród tych, na które pozwalają zebrane dane, albo zostaw automatyczną, i naciśnij **Oblicz teraz**. **Oblicz krzywą na końcu każdej jazdy** jest wyłączone, dopóki go nie włączysz; wtedy koniec każdej jazdy oblicza w tle nową propozycję. Propozycja nigdy sama nie zmienia używanej tabeli.
- **Używanie krzywej.** **Użyj tej krzywej** pyta raz, informuje, że funkcja jest eksperymentalna, i zapisuje propozycję do tabeli krzywej w Garażu. Tabela, która była tam wcześniej, na przykład wpisana ręcznie, zostaje zachowana jako kopia. **Odrzuć** usuwa propozycję i pozostawia używaną tabelę bez zmian. **Wróć do poprzedniej tabeli** przywraca zachowaną kopię, a **Wróć do surowej wartości czujnika** usuwa tabelę, jeśli wcześniej jej nie było. Jeśli tabela została edytowana ręcznie po zastosowaniu krzywej, przed użyciem innej propozycji, powrotem do poprzedniej tabeli i usunięciem krzywej pojawi się pytanie; jeśli kontynuujesz, edytowana tabela zostanie zachowana w Garażu pod nazwą taką jak `fuel_level_saved_1`. Usunięcie używanej krzywej przywraca tabelę sprzed zastosowania krzywej. Jeśli zapis się nie powiedzie, nic się nie zmieni.
- **Poziom paliwa 012F.** Dopóki używana jest krzywa paliwa, poziom paliwa 012F jest odczytywany z czujnika tej krzywej i przepuszczany przez używaną tabelę, tak że 012F pokazuje część pełnego zbiornika. Czujnik to ten zapisany w krzywej, na przykład wartość producenta, albo samo 012F. Wartości zapisane dla auta nie są zmieniane. **Użyj tej krzywej** jest odrzucane i nic nie zostaje zapisane, jeśli jakaś wartość jest używana jako wartość standardowa dla poziomu paliwa i odczytuje inną wartość niż czujnik krzywej; komunikat wymienia tę wartość. Jeśli taka wartość zostanie ustawiona później, gdy krzywa jest używana, 012F pokazuje tę wartość zamiast krzywej, a karta **Oblicz i użyj krzywej** mówi, że używana krzywa paliwa nie jest używana dla 012F i dlaczego. Karta mówi to także wtedy, gdy czujnika krzywej nie można odczytać jako źródła 012F, jest on wyłączony dla tego auta lub nie jest odczytywany, gdy tabeli krzywej nie ma już w Garażu albo gdy inna używana krzywa paliwa jest tą, za którą podąża 012F. **Wróć do poprzedniej tabeli** (lub **Wróć do surowej wartości czujnika**) przywraca zachowaną kopię albo usuwa tabelę, jeśli wcześniej jej nie było, i przestaje używać krzywej dla 012F. 012F jest wtedy znów odczytywany jak wcześniej: z wartości używanej jako jego wartość standardowa, ze źródła poziomu paliwa znalezionego dla auta albo z własnego 012F auta. Krzywa, która nie jest krzywą paliwa, na przykład krzywa akumulatora, nie zmienia 012F.
- **Obliczenia bez aplikacji.** Narzędzie wiersza poleceń może wyznaczyć krzywą z wyeksportowanego pliku bez aplikacji: `caruspex_cli calibrate export.json`. Wypisuje wyznaczoną tabelę i ocenę jakości na 100. `--method` wybiera metodę, `--trusted-min` i `--trusted-max` zastępują zakres zaufania, `--json` wypisuje wynik jako JSON, `--chart file.svg` zapisuje obrazy krzywej i odchylenia, a `--animate file.html` zapisuje animację tego, jak krzywa zmienia się wraz z kolejnymi pomiarami. `--reference curve.json` nakłada znaną krzywą na obrazy, tylko na ostatniej klatce animacji, chyba że podano `--reference-all-frames`.

Podczas jazdy moduł zbierający zapisuje wskazanie czujnika przed zastosowaniem jakiejkolwiek krzywej, zapisuje krótkie odcinki jazdy w ruchu oraz, osobno, postoje, na których wskazanie się ustabilizowało. Zapisane pomiary nie zawierają daty, pozycji ani VIN. Połączenia demo i odtwarzania nigdy nie czytają ani nie zapisują danych kalibracji pojazdu. **Usuń wszystkie dane** usuwa także dane kalibracji.

Zbieranie działa w tle aplikacji zawsze, gdy samochód jest połączony, niezależnie od otwartej strony. Na Androidzie Caruspex uruchamia też podczas aktywnego zbierania usługę pierwszego planu z cichym stałym powiadomieniem, dzięki czemu dane są dalej zbierane po przełączeniu aplikacji lub wyłączeniu ekranu; usługa zatrzymuje się po rozłączeniu lub wyłączeniu zbierania. Android 13 i nowsze proszą raz o uprawnienie do powiadomień, aby móc wyświetlać to powiadomienie. Uruchomiony komputer podróży utrzymuje usługę w ten sam sposób, a usługa działa, dopóki potrzebuje jej zbieranie lub komputer podróży. Ustawienie **Działaj dalej w tle** steruje usługą i jest domyślnie włączone.
