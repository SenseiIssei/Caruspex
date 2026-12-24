<!-- en: b4c6cc36 -->
# Bezpieczeństwo i ograniczenia

Caruspex to darmowy projekt hobbystyczny bez żadnej gwarancji, jak mówi [licencja MIT](../../LICENSE). Używasz go na własne ryzyko.

## Zasady dla ciebie

- **Nigdy nie obsługuj go podczas jazdy.** Ustaw wszystko na postoju. Pasażer może obserwować wartości.
- Wszystko, co każe autu coś zrobić, rób tylko na zaparkowanym i zabezpieczonym aucie i tylko na autach, przy których wolno ci pracować.
- Caruspex nie zastępuje warsztatu. Hamulce, poduszki powietrzne i układ kierowniczy powinny trafić w ręce fachowca.
- Zostaw w spokoju układ wysokiego napięcia w autach elektrycznych.

## Co Caruspex może zmienić w aucie

Cała reszta tylko odczytuje.

| Co | Gdzie | Ograniczenia |
|---|---|---|
| Kasowanie kodów usterek | pamięć usterek, sterowniki, strony K-line | najpierw pyta; pojedynczy sterownik tylko, gdy znalazło go ostatnie skanowanie |
| Test wyjść | kabel KKL | najpierw pyta; tylko silnik, klimatyzacja i centralna elektryka; porusza prawdziwymi częściami |
| Podstawowe ustawienie przepustnicy | kabel KKL | najpierw pyta; tylko silnik przez KWP1281, tylko bloki 060 i 098 |

Narzędzie wiersza poleceń może tylko kasować i robi to bez pytania, bo samo polecenie jest decyzją.

Polecenia wpisywane ręcznie i listy twoich własnych wartości mogą tylko odczytywać. Niektóre wartości wymagają rozszerzonej sesji diagnostycznej, którą
Caruspex otwiera tylko po to, żeby je odczytać, zobacz [Wartości na żywo](Live-values.md#values-of-the-maker).

## Czego ta wersja nie robi

Nie koduje sterowników i nie zapisuje wartości adaptacji.

## Czego nigdy nie robi

- flashowania sterowników ani zapisu do ich pamięci
- przebiegu, immobilizera, kluczyków, danych poduszek powietrznych i danych o wypadkach, tachografów
- kodowania hamulców ani układu kierowniczego
- wyłączania kontroli emisji
- obchodzenia chronionego dostępu do sterownika, zbierania ani odgadywania kodów dostępu

To się nie zmieni, a pull requesty, które to dodają, są zamykane. Wiele z tego jest w wielu krajach nielegalne.

## Ograniczenia wyniku

- Kod usterki nazywa objaw, nie zawsze przyczynę.
- Znaczenia mogą pochodzić z jednego źródła i wtedy aplikacja o tym informuje.
- Większość aut i adapterów nie jest jeszcze potwierdzona w prawdziwym aucie, zobacz [Przetestowane auta](Tested-cars.md).
- Kasowanie to nie naprawa i może sprawić, że przez jakiś czas badanie emisji spalin się nie powiedzie.
