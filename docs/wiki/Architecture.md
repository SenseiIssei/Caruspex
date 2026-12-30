# Architecture

Caruspex is one Cargo workspace in Rust with a Tauri app on top. The interface is React and TypeScript in the web view of the
system. The full map is [docs/ARCHITECTURE.md](../ARCHITECTURE.md), this is the overview.

```mermaid
flowchart TD
  page["Page<br/>app/src"] -- command --> tauri["Tauri command"]
  tauri -- job --> worker["Worker thread"]
  worker --> protocol["Protocol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Car"]
  worker -- events --> page
```

## The idea

- **One thread owns the connection.** The worker does one job after the other. The interface never waits for the car.
- **Everything looks like an ELM327.** Network cables, CAN interfaces, the demo car and recordings end in something that
  answers like an ELM327. The protocols above do not care what is below.
- **No car needed.** The demo car and recordings are ordinary transports, so all tests run without hardware.

## The crates

| Crate | What it holds |
|---|---|
| `caruspex-link` | the ways to an adapter: serial, TCP, Bluetooth, K-line, the ELM327 driver |
| `caruspex-net` | ENET, DoIP and raw CAN interfaces with their own transport protocol |
| `caruspex-j2534` | J2534 drivers and the helper for 32-bit ones |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-line, J1939 |
| `caruspex-data` | fault codes, PIDs, control unit addresses |
| `caruspex-vehicles` | VIN, vehicle catalog, sockets, dimensions, recalls |
| `caruspex-record` | recordings, replay, packs of maker values, problem reports |
| `caruspex-analysis`, `caruspex-advice` | health check, used car check, battery test; what to do |
| `caruspex-demo` | the demo car and truck |
| `caruspex-tune` | the tuning simulator, without any way to a car |
| `caruspex-pdf` | a small PDF writer |
| `caruspex-i18n` | the 20 languages |
| `caruspex-mcp`, `caruspex-local` | the server for AI programs, and the connection between it and the open app |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | command line tool, code lookup, browser version |
| `app/src-tauri` | the app: window, worker, settings, garage, updater |

The conventions of the Rust code are in [crates/README.md](../../crates/README.md).

## Following one click

"Read the fault memory" goes from `FaultsPage.tsx` through the command `read_faults` in `commands.rs` as a job to the worker,
from there through `caruspex_protocols::Obd2` and the ELM327 driver to the adapter. The answer comes back as the event `faults`.
Every command and event is declared in `app/src/api/contract.ts`. In a plain browser a simulated backend takes the place of
Rust.

## Small and fast

Measured numbers, the benchmark and the guard tests are in [docs/performance.md](../performance.md).
