<!-- en: e7c0706c -->
# Kontrola kondycji

Jeden przycisk, krótki pomiar i wynik od 0 do 100. Każdy utracony punkt jest wyjaśniony.

<img src="../screenshot-health.png" alt="Wynik kontroli kondycji" width="800">

## Jak to zrobić

1. Połącz się i uruchom silnik. Rozgrzany silnik daje najlepszy wynik.
2. Otwórz **Kontrola kondycji**, wybierz 15, 30 lub 90 sekund i zacznij.
3. Czytaj wyniki od góry do dołu: najgorsze są na początku.

## Co jest sprawdzane

Kody usterek i kontrolka silnika, gotowość, mieszanka paliwowa, sondy lambda, wypadanie zapłonu, chłodzenie i inne temperatury,
zasilanie 12 V, własne testy podzespołów w aucie (tryb 06) oraz jak daleko auto przejechało od skasowania pamięci albo z
zapaloną kontrolką. Ciężarówki mają własne testy.

To, na co auto nie odpowiedziało, jest wymienione osobno. Wynik nigdy nie udaje, że wie więcej, niż powiedziało auto.

## Jak powstaje wynik

Zaczyna się od 100. Każda uwaga kosztuje 3 punkty, każde ostrzeżenie 12, każdy poważny problem 30. Przy ostrzeżeniu wynik nigdy nie
przekracza 84, przy poważnym problemie nigdy 49, żeby jeden duży problem nie mógł się ukryć za wieloma dobrymi rezultatami. Jeśli auto nie
odpowiada na żaden z testów, nie ma wyniku.

## Pojedyncze kontrole

Szczegóły pokazują dwie strony w trybie profesjonalnym:

- **Kontrole i emisja spalin**: monitory gotowości od skasowania i w tym przejeździe, jak dokończyć te otwarte oraz
  zamrożone dane. Badanie techniczne wymaga kompletnych monitorów.
- **Monitorowanie komponentów**: wyniki własnych testów auta ze zmierzoną wartością i jej granicami, nie tylko zaliczone lub
  niezaliczone. Są przechowywane w [garażu](Garage-and-backup.md), a od trzeciego wyniku Caruspex pokazuje, czy wartość
  zmierza do granicy.

**Kontrole i emisja spalin** mają też pole na wpisywane polecenia adaptera, takie jak `ATI` czy `0100`. Dozwolone jest tylko to,
co odczytuje albo konfiguruje adapter.
