<!-- en: db23fa71 -->
# Architettura

Caruspex è un unico workspace Cargo in Rust con sopra un'app Tauri. L'interfaccia è in React e TypeScript nella web view del
sistema. La mappa completa è [docs/ARCHITECTURE.md](../ARCHITECTURE.md), questa è la panoramica.

```mermaid
flowchart TD
  page["Pagina<br/>app/src"] -- comando --> tauri["Comando Tauri"]
  tauri -- attività --> worker["Thread di lavoro"]
  worker --> protocol["Protocollo"]
  protocol --> transport["Trasporto"]
  transport --> adapter["Adattatore"]
  adapter --> car["Auto"]
  worker -- eventi --> page
```

## L'idea

- **Un solo thread possiede il collegamento.** Il worker esegue un lavoro dopo l'altro. L'interfaccia non aspetta mai l'auto.
- **Tutto ha l'aspetto di un ELM327.** Cavi di rete, interfacce CAN, l'auto demo e le registrazioni finiscono in qualcosa che
  risponde come un ELM327. Ai protocolli sopra non importa cosa c'è sotto.
- **Non serve un'auto.** L'auto demo e le registrazioni sono trasporti normali, quindi tutti i test girano senza hardware.

## I crate

| Crate | Cosa contiene |
|---|---|
| `caruspex-link` | i modi per raggiungere un adattatore: seriale, TCP, Bluetooth, linea K, il driver ELM327 |
| `caruspex-net` | ENET, DoIP e interfacce CAN grezze con un proprio protocollo di trasporto |
| `caruspex-j2534` | driver J2534 e il programma di supporto per quelli a 32 bit |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW linea K, J1939 |
| `caruspex-data` | codici errore, PID, indirizzi delle centraline |
| `caruspex-vehicles` | VIN, catalogo dei veicoli, prese, dimensioni, richiami |
| `caruspex-record` | registrazioni, riproduzione, pacchetti di valori del costruttore, segnalazioni di problemi |
| `caruspex-analysis`, `caruspex-advice` | controllo della salute, controllo auto usata, test della batteria; cosa fare |
| `caruspex-demo` | l'auto e il camion demo |
| `caruspex-tune` | il simulatore di tuning, senza alcun accesso a un'auto |
| `caruspex-pdf` | un piccolo generatore di PDF |
| `caruspex-i18n` | le 20 lingue |
| `caruspex-mcp`, `caruspex-local` | il server per i programmi di IA, e il collegamento tra questo e l'app aperta |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | strumento da riga di comando, ricerca codici, versione per browser |
| `app/src-tauri` | l'app: finestra, worker, impostazioni, garage, aggiornamento |

Le convenzioni del codice Rust sono in [crates/README.md](../../crates/README.md).

## Seguire un clic

"Leggi la memoria errori" va da `FaultsPage.tsx` attraverso il comando `read_faults` in `commands.rs`, come lavoro, al worker,
da lì attraverso `caruspex_protocols::Obd2` e il driver ELM327 fino all'adattatore. La risposta torna come evento `faults`.
Ogni comando ed evento è dichiarato in `app/src/api/contract.ts`. In un normale browser un backend simulato prende il posto di
Rust.

## Piccolo e veloce

I numeri misurati, il benchmark e i test di controllo sono in [docs/performance.md](../performance.md).
