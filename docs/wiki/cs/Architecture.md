<!-- en: db23fa71 -->
# Architektura

Caruspex je jeden Cargo workspace v Rustu s aplikací Tauri nahoře. Rozhraní je v Reactu a TypeScriptu ve webovém
zobrazení systému. Úplná mapa je v [docs/ARCHITECTURE.md](../ARCHITECTURE.md), tady je přehled.

```mermaid
flowchart TD
  page["Stránka<br/>app/src"] -- příkaz --> tauri["Příkaz Tauri"]
  tauri -- úloha --> worker["Pracovní vlákno"]
  worker --> protocol["Protokol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adaptér"]
  adapter --> car["Auto"]
  worker -- události --> page
```

## Myšlenka

- **Spojení vlastní jedno vlákno.** Pracovní vlákno (worker) dělá jednu úlohu po druhé. Rozhraní na auto nikdy nečeká.
- **Všechno vypadá jako ELM327.** Síťové kabely, CAN rozhraní, demo auto i záznamy končí v něčem, co odpovídá jako
  ELM327. Protokolům nahoře je jedno, co je pod nimi.
- **Auto není potřeba.** Demo auto a záznamy jsou obyčejné transporty, takže všechny testy běží bez hardwaru.

## Crates

| Crate | Co obsahuje |
|---|---|
| `caruspex-link` | cesty k adaptéru: sériová linka, TCP, Bluetooth, K-linka, ovladač ELM327 |
| `caruspex-net` | ENET, DoIP a surová CAN rozhraní s vlastním transportním protokolem |
| `caruspex-j2534` | ovladače J2534 a pomocník pro ty 32bitové |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-line, J1939 |
| `caruspex-data` | chybové kódy, PID, adresy řídicích jednotek |
| `caruspex-vehicles` | VIN, katalog vozidel, zásuvky, rozměry, svolávací akce |
| `caruspex-record` | záznamy, přehrávání, sady hodnot výrobce, hlášení problémů |
| `caruspex-analysis`, `caruspex-advice` | kontrola zdraví, kontrola ojetého auta, test baterie; co dělat |
| `caruspex-demo` | demo auto a nákladní vůz |
| `caruspex-tune` | simulátor tuningu, bez jakékoli cesty do auta |
| `caruspex-pdf` | malý zapisovač PDF |
| `caruspex-i18n` | 20 jazyků |
| `caruspex-mcp`, `caruspex-local` | server pro programy s AI a spojení mezi ním a otevřenou aplikací |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | nástroj pro příkazový řádek, vyhledávání kódů, verze pro prohlížeč |
| `app/src-tauri` | aplikace: okno, pracovní vlákno, nastavení, garáž, aktualizace |

Konvence kódu v Rustu jsou v [crates/README.md](../../crates/README.md).

## Cesta jednoho kliknutí

"Přečíst paměť závad" jde z `FaultsPage.tsx` přes příkaz `read_faults` v `commands.rs` jako úloha do pracovního vlákna,
odtud přes `caruspex_protocols::Obd2` a ovladač ELM327 k adaptéru. Odpověď se vrací jako událost `faults`. Každý
příkaz a událost jsou deklarované v `app/src/api/contract.ts`. V obyčejném prohlížeči nahrazuje Rust simulovaný backend.

## Malé a rychlé

Naměřená čísla, benchmark a hlídací testy jsou v [docs/performance.md](../performance.md).
