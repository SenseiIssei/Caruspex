<!-- en: e05103cc -->
# Wartości na żywo

## Strona

**Wartości na żywo** (tryb profesjonalny) pokazują, co czujniki mierzą w tej chwili. Caruspex pyta auto, jakie wartości ma, więc widzisz
tylko to, co twoje auto oferuje.

<img src="../screenshot-live.png" alt="Wartości na żywo z wykresem" width="800">

- Zaznacz wartości, żeby narysować je na jednym wykresie, resztę wyszukaj lub przefiltruj.
- Każda wartość ma minimum, średnią i maksimum.
- **Własne progi ostrzegawcze**: gdy wartość przekroczy próg, na każdej stronie pojawia się komunikat, jeśli chcesz, to z dźwiękiem.
- **Zapisz ostatnie minuty** zachowuje po fakcie do dziesięciu minut, nawet gdy nie trwało żadne nagrywanie.
- **Zapisz nagranie** zapisuje wartości, **Zapisz listę wartości** zapisuje, jakie wartości oferuje auto.
- Mniej wartości naraz to szybsze wartości. Auta na linii K są z natury wolne.

## Wszystkie wartości

**Wszystkie wartości** pokazuje wszystko, co podaje twoje auto, z nazwą, liczbą i jednostką, na pełnym ekranie. Przycisk jest na
stronie startowej, także w trybie dla początkujących. Nie musisz najpierw niczego wybierać.

- Odpytywane są tylko wartości widoczne na ekranie. Gdy przewijasz, odpytywanie przesuwa się razem z tobą.
- Wartość, której auto trzy razy z rzędu nie poda, znika. Ostatni wiersz mówi, ile jest ukrytych, a **Zapytaj ponownie**
  przywraca je.

Niektóre starsze auta mówią, że nie mają żadnych wartości, a mimo to kilka wysyłają. Caruspex sam pyta wtedy o te zwykłe. Ten
sposób nie był jeszcze sprawdzony na prawdziwym aucie.

## Wartości producenta

Oprócz wartości standardowych są pakiety dla pojedynczych marek i modeli, na przykład temperatura oleju, ciśnienie w oponach czy
ogniwa akumulatora. Większość pochodzi z darmowego projektu OBDb i jest proponowana sama, gdy twoje auto zostanie rozpoznane.

Niektóre silniki podają część wartości tylko w swojej *rozszerzonej sesji diagnostycznej*. W trybie profesjonalnym Caruspex otwiera ją tylko po to, żeby je odczytać,
oznacza te wartości napisem **Sesja 03** i potem wraca. Można to wyłączyć w ustawieniach.

Możesz też wczytać listę w formacie CSV aplikacji Torque. Caruspex wysyła z niej tylko wiersze, które **odczytują**, i tylko pod
zwykłe adresy diagnostyczne. Inne wiersze pomija i mówi dlaczego.

Taka lista może zawierać wzory z warunkami, tekstami, sumami i średnimi, zobacz [Equations](../equations.md) (po angielsku).
Tabela punktów prostuje czujnik, który mierzy nierówno, na przykład ten w zbiorniku paliwa. Przy wartości, która sumuje lub
wygładza w czasie, wybierasz, czy przy następnym pomiarze tego auta liczy dalej.

Przycisk obok takiej wartości ustawia ją dla tego auta: wyłącz ją na stałe, odczytuj przy każdym pomiarze albo użyj jako
wartości standardowej. Jeśli auto nie podaje poziomu paliwa w zwykły sposób, twoja własna wartość wypełni kafelek,
tablice i komputer pokładowy. Wartość obliczana z innych sama je odczytuje.

Wzór może też korzystać z tego, co garaż wie o aucie, na przykład `car{TankCapacity}` dla pojemności zbiornika. Wszystkie nazwy
są w [Równaniach](../equations.md).

## Gdy czujnik pokazuje błędne wartości

Wskaźnik paliwa w niektórych autach pokazuje pół zbiornika, choć tak nie jest. Jeśli wiesz, który odczyt odpowiada jakiej ilości, tabela
punktów to naprawi. Caruspex może zbierać takie punkty, gdy jeździsz i tankujesz. Jest to wyłączone, dopóki nie włączysz tego dla
auta, w sekcji [Kalibracja](Garage-and-backup.md#calibration) w garażu.

## Tablice

Twoje własne wskaźniki, do sześciu tablic na auto. Każda wartość może być liczbą, okrągłym zegarem, paskiem albo linią z jej przebiegu.
Auto jest pytane tylko o to, co widać na ekranie.

## Tryb jazdy

Duże wartości do szybkiego rzutu okiem. Może co 30 sekund pilnować nowych usterek i czytać ostrzeżenia na głos głosem
urządzenia. Widok na szybę odbija obraz w lustrze, dla telefonu leżącego nocą na desce rozdzielczej.

> Ustaw wszystko na postoju. Obsługiwać może pasażer, kierowca nigdy.

## Inne strony pomiarowe

| Strona | Co robi |
|---|---|
| Komputer pokładowy | dystans, zużycie, koszt i styl jazdy; przejazd jest zapisywany w garażu. Paliwo i pojemność silnika są zapisane dla każdego auta |
| Moc | czasy 0 do 100 km/h, 80 do 120 km/h, 0 do 60 mph, ćwierć mili i hamowanie, tylko na drogach zamkniętych |
| Porównaj przejazdy | pokazuje zapisany przejazd z najniższymi i najwyższymi wartościami albo nakłada na siebie dwa, na przykład przed naprawą i po niej. W pojedynczym przejeździe możesz nazwać wybraną chwilę przyciskiem **Oznacz punkt**, wrócić do niej i zapisać wartości wokół niej jako plik |
| Statystyki | minimum, średnia i maksimum bieżącego pomiaru |

Zużycie, którego auto samo nie podaje, jest liczone z masy powietrza i to tylko szacunek.
