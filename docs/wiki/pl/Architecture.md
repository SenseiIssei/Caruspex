<!-- en: 07b6c315 -->
# Architektura

Caruspex to jeden workspace Cargo w Rust z aplikacją Tauri na wierzchu. Interfejs jest w React i TypeScript w widoku WWW
systemu. Pełna mapa jest w [docs/ARCHITECTURE.md](../ARCHITECTURE.md), tu jest przegląd.

```mermaid
flowchart LR
  page["Page<br/>app/src"] -- command --> tauri["Tauri command"]
  tauri -- job --> worker["Worker thread"]
  worker --> protocol["Protocol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Car"]
  worker -- events --> page
```

## Główna idea

- **Połączenie należy do jednego wątku.** Worker wykonuje zadania jedno po drugim. Interfejs nigdy nie czeka na auto.
- **Wszystko wygląda jak ELM327.** Kable sieciowe, interfejsy CAN, samochód demo i nagrania kończą się czymś, co
  odpowiada jak ELM327. Protokołom powyżej jest obojętne, co jest pod spodem.
- **Auto nie jest potrzebne.** Samochód demo i nagrania to zwykłe transporty, więc wszystkie testy działają bez sprzętu.

## Crate'y

| Crate | Co zawiera |
|---|---|
| `caruspex-link` | drogi do adaptera: port szeregowy, TCP, Bluetooth, linia K, sterownik ELM327 |
| `caruspex-net` | ENET, DoIP i surowe interfejsy CAN z własnym protokołem transportowym |
| `caruspex-j2534` | sterowniki J2534 i program pomocniczy dla 32-bitowych |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-line, J1939 |
| `caruspex-data` | kody usterek, PID, adresy sterowników |
| `caruspex-vehicles` | VIN, katalog pojazdów, gniazda, wymiary, akcje serwisowe |
| `caruspex-record` | nagrania, odtwarzanie, pakiety wartości producenta, raporty o problemach |
| `caruspex-analysis`, `caruspex-advice` | kontrola kondycji, kontrola używanego auta, test akumulatora; co robić |
| `caruspex-demo` | samochód demo i ciężarówka |
| `caruspex-tune` | symulator tuningu, bez żadnej drogi do auta |
| `caruspex-pdf` | mały generator PDF |
| `caruspex-i18n` | 19 języków |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | narzędzie wiersza poleceń, wyszukiwarka kodów, wersja do przeglądarki |
| `app/src-tauri` | aplikacja: okno, worker, ustawienia, garaż, aktualizator |

Konwencje kodu w Rust są w [crates/README.md](../../crates/README.md).

## Śledzenie jednego kliknięcia

"Odczytaj pamięć usterek" idzie z `FaultsPage.tsx` przez polecenie `read_faults` w `commands.rs` jako zadanie do workera,
stamtąd przez `caruspex_protocols::Obd2` i sterownik ELM327 do adaptera. Odpowiedź wraca jako zdarzenie `faults`.
Każde polecenie i zdarzenie jest zadeklarowane w `app/src/api/contract.ts`. W zwykłej przeglądarce miejsce Rusta zajmuje symulowany
backend.

## Mały i szybki

Zmierzone liczby, benchmark i testy strażnicze są w [docs/performance.md](../performance.md).
