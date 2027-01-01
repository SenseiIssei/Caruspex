<!-- en: cfdd6d38 -->
# Wiersz poleceń

`caruspex_cli` robi bez okna to, co aplikacja z oknem: dla skryptów, serwerów i osób, które lubią terminal. Jest
w instalatorze dla Windows oraz jako osobne archiwum dla Windows, Linux i macOS.

## Pierwsze przykłady

```bash
# Bez auta
caruspex_cli read --demo

# Znajdź port, potem odczytaj usterki i gotowość
caruspex_cli ports
caruspex_cli read --port COM5

# Adapter Wi-Fi oraz BMW z kablem sieciowym
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Raport jako PDF, po niemiecku
caruspex_cli report --port COM5 --lang de report.pdf
```

W Linuksie port nazywa się `/dev/ttyUSB0`, w macOS `/dev/cu.usbserial-...`.

## Więcej przykładów

```bash
# Wartości na żywo jako CSV: obroty, prędkość i płyn chłodzący, dwa razy na sekundę przez minutę
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Dla innych programów
caruspex_cli read --port COM5 --json

# Sprawdź kabel KKL bez auta, potem przeskanuj starszego Volkswagena
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Wartości producenta dla modelu
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Nagraj sesję i odtwórz ją później
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Zrób z nagrania auto do trybu demo
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Raport o problemie albo tekst zgłoszenia, które go zawiera
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Ciężarówka
caruspex_cli j1939 --port COM5
```

## Wszystkie polecenia i opcje

To wynik `caruspex_cli help`:

```text
{{cli-usage}}
```

## Dobrze wiedzieć

- `clear` oraz `j1939 --clear` kasują pamięć usterek dopiero po odpowiedzi `y`. `--yes` pomija pytanie, na potrzeby skryptów. Najpierw przeczytaj,
  [co robi kasowanie](Faults-and-what-to-do.md#clearing-faults). Wszystkie inne polecenia tylko odczytują; w trybie
  `mcp` na kasowanie trzeba najpierw pozwolić.
- `caruspex_cli mcp` jest przeznaczone dla [programów AI](AI-programs.md). W terminalu tylko czeka.
- `ecus --json` podaje `null` wraz z powodem dla `status` i `misfires`, gdy nie udało się ich odczytać.
- `-v` ukrywa VIN, numery seryjne i adresy, więc możesz opublikować jego linie. Z `--include-vin` pokazuje wszystko.
- `log` nigdy nie nadpisuje istniejącego pliku.
- Przy `--json` lub CSV na standardowym wyjściu linie z `-v` trafiają na wyjście błędów.
- `--did` wymaga `--ids`, a `--groups` wymaga `--address`.

## Kody wyjścia

| Kod | Znaczenie |
|---|---|
| 0 | wszystko się udało |
| 1 | błędne polecenie lub opcja albo plik dla `log` już istnieje |
| 2 | nie udało się otworzyć portu lub połączenia |
| 3 | adapter lub sterownik nie odpowiada albo skan nie mógł zapytać każdego sterownika |
| 4 | auto nie odpowiedziało na to pytanie |
| 5 | `log` zakończył się, bo utracono połączenie, albo nie udało się zapisać raportu |

## Opcje aplikacji

Sama aplikacja też ma opcje. Wypisuje je `caruspex --help`.

| Opcja | Co robi |
|---|---|
| `--demo` | łączy z samochodem demo |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | łączy przy starcie |
| `--replay <file.jsonl>` | odtwarza nagranie |
| `--report <file>` | zapisuje raport po połączeniu i kończy działanie |
| `--page <name>` | otwiera tę stronę, na przykład `faults` lub `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | tylko dla tego uruchomienia |
| `--shot <file.png>`, `--size <WxH>` | zapisuje zdjęcie okna i kończy działanie |
