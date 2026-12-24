<!-- en: 16e719f9 -->
# Raporty i nagrania

## Raport diagnostyczny

Raport przenosi na papier dane pojazdu, kontrolę kondycji, usterki, gotowość, zamrożone dane i testy podzespołów, dla ciebie albo dla warsztatu.

- W aplikacji: z garażu, gdy auto jest połączone, albo na koniec kontroli. Na komputerze to PDF, na telefonie
  strona HTML, którą każda przeglądarka potrafi pokazać i wydrukować.
- Z terminala: `caruspex_cli report --port COM5 report.pdf`
- Kod QR może przekazać krótką wersję na inny telefon.

Raport zawiera VIN, bo warsztat go potrzebuje. Obejrzyj go, zanim przekażesz dalej.

## Raport z testu

**Odczytaj wszystko** na stronie startowej kończy się przyciskiem **Utwórz raport z testu**. Jest przeznaczony dla projektu i pomija VIN
oraz numer rejestracyjny. Najpierw widzisz tekst i sam decydujesz, czy go skopiować, zapisać, wysłać mailem czy opublikować.

## Nagrania

Nagranie zawiera każde polecenie i każdą odpowiedź z sesji. Pomaga znaleźć błąd w Caruspex bez twojego auta.

1. Otwórz dziennik na dole i naciśnij **Nagraj**.
2. Zrób to, co chcesz nagrać, potem **Zatrzymaj nagrywanie**.
3. **Udostępnij nagranie** tworzy kopię dla innych i pokazuje, co w niej zostaje.

| Usunięte z kopii | Zostaje w niej |
|---|---|
| ostatnie cyfry VIN, port i adres adaptera, godzina | zapytania i odpowiedzi, typ adaptera, protokół, data |

Nagranie można odtworzyć na stronie **Połącz** albo z `--replay <file>`, w aplikacji i w wierszu poleceń.

## Wartości jako CSV

**Wartości na żywo** zapisują pliki CSV, podobnie `caruspex_cli log`. **Porównaj przejazdy** czyta oba.
