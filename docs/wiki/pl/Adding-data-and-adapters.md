<!-- en: dc3e4280 -->
# Dodawanie danych i adapterów

Krótka wersja najczęstszych zmian. Długa jest w
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Nie masz jeszcze kodu? [Raport](Reporting-a-problem.md) ze
źródłem też pomaga.

## Pojazd

1. Dodaj wiersz do odpowiedniego pliku w `data/vehicles/`, po jednym na generację modelu, ze źródłem w ostatniej kolumnie. Nowa
   marka najpierw trafia do `brands.csv`.
2. Jeśli znasz dokładne miejsce gniazda, dodaj je do `data/obd_sockets.csv`.
3. Uruchom generatory i testy:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Kod usterki

1. Kody ogólne są w `tools/dtc/generic.py` i `extended.csv`, kody producentów w `brand_codes.csv` i `brands.py`.
2. Podaj źródło. Kod liczy się jako *potwierdzony* przy dwóch niezależnych źródłach, w przeciwnym razie jako *pojedynczy*, i aplikacja o tym informuje.
3. Uruchom `python tools/gen_dtc.py`. Nowe teksty potrzebują wszystkich języków, zobacz [Tłumaczenia](Translations.md).

## Sterownik

Dodaj wiersz do pliku marki w `data/ecus/` z adresem, nazwami po niemiecku i angielsku oraz źródłem. Uruchom
`python tools/gen_ecus.py`. Jeśli zapytanie sterownika może uruchomić alarm auta, zaznacz to w kolumnie `alarm`.

## Wartości producenta

CSV w `data/pids/` w formacie aplikacji Torque z kilkoma dodatkowymi kolumnami. Każda wartość podaje swoje źródło. Uruchom
`python tools/gen_pids.py`, potem wypróbuj pakiet na nagraniu:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Wartości w `data/obdb/` i `data/opendbc/` pochodzą z innych projektów. Popraw je tam.

## Adapter

1. Nowa droga do ELM327 implementuje `Transport` w `caruspex-link`. Kabel linii K implementuje `ByteStream`. Interfejs sieciowy lub CAN
   trafia do `caruspex-net` i kończy się czymś, co odpowiada jak ELM327.
2. Przetestuj go na imitacji urządzenia.
3. Dodaj zadanie w workerze, polecenie i wybór na stronie Połącz.
4. Opisz go na stronie internetowej i w tym wiki oraz dodaj do formularza raportu z testu.

## Przetestowane auto

Wpis w `data/tested.json` z numerem publicznego raportu. Potem uruchom `python tools/readme_languages.py`.
