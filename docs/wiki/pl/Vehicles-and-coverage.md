<!-- en: 13f59ccb -->
# Pojazdy i zakres obsługi

## Krótka odpowiedź

- **Dane silnika i usterki** działają w każdym aucie z OBD-II lub EOBD: w USA od 1996, w Europie benzynowe od 2001 i
  diesle od 2004.
- **Wszystkie sterowniki** zależą od marki i rocznika, zobacz [Sterowniki](Control-units.md#which-way-reaches-what).
- **Starsze auta** koncernu VW od około 1990 roku działają z kablem KKL.
- **Motocykle** od Euro 5 działają z przejściówką do ich wtyczki, **ciężarówki i autobusy** przez SAE J1939.
- Auta bez gniazda diagnostycznego też są w katalogu, a Caruspex mówi, że nie ma do czego się podłączyć.

Strona **Pojazdy** w trybie profesjonalnym mówi dla każdego modelu, jakie ma gniazdo, gdzie ono jest i która droga działa. Sprawdza też
VIN.

<img src="../screenshot-vehicles.png" alt="Katalog pojazdów" width="800">

## W liczbach

| Co | Ile |
|---|---:|
| Marki | {{brands}} |
| Generacje modeli | {{generations}} |
| Generacje z dokładnym miejscem gniazda | {{sockets}} |
| Sterowniki znane z nazwy | {{units}} |
| Rodziny marek tych sterowników | {{unit-families}} |

Liczby są liczone z aktualnego kodu źródłowego, więc mogą trochę wyprzedzać najnowsze wydanie.

## Bycie w katalogu to nie to samo co bycie przetestowanym

| Poziom | Co oznacza |
|---|---|
| W katalogu | Caruspex zna model, jego gniazdo i protokół. |
| Są dane | Są dla niego adresy sterowników, kody producenta lub wartości producenta z darmowych źródeł. |
| Przetestowane | Ktoś wypróbował Caruspex na tym aucie i to zgłosił, zobacz [Przetestowane auta](Tested-cars.md). |

Wiele danych pochodzi ze Stanów Zjednoczonych. Producent może w aucie na inny rynek używać kodu inaczej.

## Jak czytać listę zakresu

[docs/coverage.md](../coverage.md) to niemiecka lista dla opiekunów projektu, którą `tools/coverage.py` pisze sam. Pokazuje, dla
jakiej części generacji coś jest: model z VIN, wymiary, kody silników, wartości producenta, sterowniki,
kody producenta i gniazdo. Kolumny *ważone* liczą każdą generację tyle razy, jak często spotyka się ją na drodze, więc popularne
auto liczy się bardziej niż rzadkie. Niżej jest lista braków, najbardziej przydatne na górze.

## Czegoś brakuje albo coś jest źle?

Daj mi znać [raportem](Reporting-a-problem.md) albo dodaj to sam:
[Dodawanie danych i adapterów](Adding-data-and-adapters.md).
