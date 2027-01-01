<!-- en: bbd42c89 -->
# Dane i generatory

Wiedza Caruspex mieszka w plikach tekstowych. Skrypty w Pythonie zamieniają je w tabele Rust, które są wbudowywane w program.
**Nigdy nie edytuj pliku w folderze `generated`**: zmień jego źródło i uruchom generator. CI porównuje oba.

| Dane | Źródło | Generator |
|---|---|---|
| Kody usterek, przyczyny, kontrole | `tools/dtc/` | `tools/gen_dtc.py` |
| Pojazdy, miejsca gniazda | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Adresy sterowników | `data/ecus/` | `tools/gen_ecus.py` |
| Pakiety wartości producenta | `data/pids/` | `tools/gen_pids.py` |
| Wartości z OBDb i opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Kody silników | `data/engines/` | `tools/gen_engines.py` |
| Kody producentów z VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Wymiary | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Chińskie, japońskie i koreańskie nazwy aut | `data/names/` | `tools/gen_names.py` |
| Kształty nadwozi dla widoku 3D | `data/shapes/` | `tools/gen_shapes.py` |
| Akcje serwisowe | urzędy | `tools/gen_recalls.py` |
| Przetestowane auta | `data/tested.json` | `tools/readme_languages.py` |

Kolumny każdego pliku są opisane na początku jego generatora.

## Zasady dla danych

- **Każdy wiersz potrzebuje źródła**, a źródło musi być wolne: domena publiczna, CC0, CC BY, CC BY-SA albo licencja liberalna.
- Nic z oprogramowania producentów, płatnych baz, płatnych norm, forów, wycieków dokumentów ani projektów GPL.
- Bierz fakt, nie sformułowanie. Teksty są własne Caruspex.
- Dane na CC BY-SA zostają w osobnym folderze ze swoją licencją.
- Zły wzór jest gorszy niż żaden. Jeśli źródło nie jest pewne, pomiń wartość.

Wszystkie źródła, które sprawdzono, także te nieprzydatne, są w [docs/code-sources.md](../code-sources.md).

## Sieć

Generatory działają offline. Tylko te z `--fetch` pobierają ze swojego źródła do folderu `.cache`. Raz w miesiącu
workflow sprawdza, czy w źródłach są nowości, i otwiera zgłoszenie.
