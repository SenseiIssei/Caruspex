<!-- en: db23fa71 -->
# Architectuur

Caruspex is één Cargo-workspace in Rust met daarbovenop een Tauri-app. De interface is React en TypeScript in de webweergave
van het systeem. De volledige kaart is [docs/ARCHITECTURE.md](../ARCHITECTURE.md), dit is het overzicht.

```mermaid
flowchart TD
  page["Pagina<br/>app/src"] -- commando --> tauri["Tauri-commando"]
  tauri -- taak --> worker["Werkthread"]
  worker --> protocol["Protocol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Auto"]
  worker -- gebeurtenissen --> page
```

## Het idee

- **Eén thread is de baas over de verbinding.** De worker doet de ene taak na de andere. De interface wacht nooit op de auto.
- **Alles ziet eruit als een ELM327.** Netwerkkabels, CAN-interfaces, de demo-auto en opnames eindigen in iets dat antwoordt
  als een ELM327. De protocollen erboven maakt het niet uit wat eronder zit.
- **Geen auto nodig.** De demo-auto en opnames zijn gewone transports, dus alle tests draaien zonder hardware.

## De crates

| Crate | Wat erin zit |
|---|---|
| `caruspex-link` | de wegen naar een adapter: serieel, TCP, Bluetooth, K-lijn, het ELM327-stuurprogramma |
| `caruspex-net` | ENET, DoIP en ruwe CAN-interfaces met een eigen transportprotocol |
| `caruspex-j2534` | J2534-stuurprogramma's en het hulpprogramma voor 32-bits versies |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-lijn, J1939 |
| `caruspex-data` | foutcodes, PID's, adressen van regeleenheden |
| `caruspex-vehicles` | VIN, voertuigcatalogus, aansluitingen, afmetingen, terugroepacties |
| `caruspex-record` | opnames, afspelen, pakketten met fabrikantwaarden, probleemmeldingen |
| `caruspex-analysis`, `caruspex-advice` | gezondheidscheck, tweedehandsautocheck, accutest; wat te doen |
| `caruspex-demo` | de demo-auto en demo-vrachtwagen |
| `caruspex-tune` | de tuningsimulator, zonder enige weg naar een auto |
| `caruspex-pdf` | een kleine PDF-schrijver |
| `caruspex-i18n` | de 20 talen |
| `caruspex-mcp`, `caruspex-local` | de server voor AI-programma's, en de verbinding tussen die server en de geopende app |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | opdrachtregelprogramma, codes opzoeken, browserversie |
| `app/src-tauri` | de app: venster, worker, instellingen, garage, updater |

De afspraken voor de Rust-code staan in [crates/README.md](../../crates/README.md).

## Eén klik volgen

"Foutgeheugen uitlezen" gaat van `FaultsPage.tsx` via het commando `read_faults` in `commands.rs` als taak naar de worker,
van daar via `caruspex_protocols::Obd2` en het ELM327-stuurprogramma naar de adapter. Het antwoord komt terug als de
gebeurtenis `faults`. Elk commando en elke gebeurtenis staat beschreven in `app/src/api/contract.ts`. In een gewone browser
neemt een gesimuleerde backend de plaats van Rust in.

## Klein en snel

Gemeten getallen, de benchmark en de bewakingstests staan in [docs/performance.md](../performance.md).
