# How Caruspex is built

This is the map for people who want to change Caruspex. How to build it and what a pull request needs is in
[CONTRIBUTING.md](../CONTRIBUTING.md); the conventions of the Rust code are in [crates/README.md](../crates/README.md).

```
page (app/src)  --call-->  Tauri command  --Job-->  worker thread  -->  protocol  -->  transport  -->  adapter  -->  car
page (app/src)  <--event-- app.emit       <--Sink-- worker/*.rs    <--  answers   <--  transport  <--  adapter  <--  car
```

## The crates

One Cargo workspace (`Cargo.toml` at the root). Each crate has a short module comment at the top of `src/lib.rs`
that says more.

| Crate | What it does |
|---|---|
| `caruspex-i18n` | The 20 languages: `l(de, en)` and `Text`, the catalogs built from `translations/` at compile time, packed per language with the English texts stored once, and unpacked on first use. |
| `caruspex-vehicles` | VIN decoding, the WMI table, the vehicle catalog with plugs, buses and socket locations, motorcycles and trucks, engine codes, real dimensions and the drivetrain layout for the X-ray view. |
| `caruspex-data` | Fault codes with plain explanations, PIDs, monitor tests, control unit addresses, VAG fault numbers, fault locations. |
| `caruspex-link` | The ways to an adapter: the `Transport`, `ByteStream`, `FrameLink` and `MessageLink` traits, serial with USB detection, TCP, Bluetooth LE and classic Bluetooth, the K-line, the ELM327 driver with the STN extras, the adapter check. |
| `caruspex-j2534` | SAE J2534 PassThru drivers, and the 32-bit helper program `caruspex-j2534-bridge` for 32-bit drivers on Windows. |
| `caruspex-protocols` | The diagnosis protocols: OBD-II, UDS with the control unit scan, KWP1281, KWP2000, the VAG K-line, KWP2000 over VAG TP 2.0, BMW on the K-line, SAE J1939 for trucks. |
| `caruspex-net` | BMW ENET (HSFZ), DoIP and raw CAN interfaces (SLCAN, GVRET, candleLight, SocketCAN, J2534, PCAN, Kvaser) with their own ISO-TP, each ending in something that answers like an ELM327. Also VAG TP 2.0, J1939 on raw CAN and CAN signals for listening. |
| `caruspex-record` | Recordings and replay, "Share recording", custom PIDs with Torque equations, the built-in PID packs, JSON output. |
| `caruspex-analysis` | Health check, battery test, readiness, drive cycles, trip computer, performance timer, comparison of two drives. |
| `caruspex-advice` | "What should I do now?" from faults, readiness, health check and live values, and the checklist of the connection assistant. |
| `caruspex-demo` | The built-in demo car and demo truck behind a simulated ELM327 or OBDLink. |
| `caruspex-tune` | The tuning simulator: a full-load model of the BMW N55 with its limits and the comparison with a recording. Simulation only, it has no way to a car and writes no maps. |
| `caruspex-mcp` | The MCP server for AI programs (`caruspex_cli mcp`, [mcp.md](mcp.md)): reads, and clears fault codes only with a switch and a yes of the person. Also both ends of the way over the running app, where it only reads. |
| `caruspex-local` | The door between two programs of the same user on one computer: a named pipe on Windows, a socket file elsewhere. Used by "AI reads along" (`app/src-tauri/src/share.rs`, `worker/ai.rs`). |
| `caruspex-cli` | `caruspex_cli`, the command-line tool on the same core, with golden-file tests. |
| `app/src-tauri` (`caruspex-app`) | The app: window, Tauri commands, the worker thread, settings, garage, report, crash reports, the signed updater. A library (`lib.rs`) that `main.rs` starts on the desktop and the Android project loads. |

The interface is React 19 and TypeScript in `app/src/`: `pages/` (one file per sidebar page), `shell/` (window
frame, sidebar, dialogs, the page list in `shell/pages.tsx`), `state/` (stores fed by backend events), `api/`
(the contract with the backend and the mock backend), `xray/` (the 3D view), `report/`, `i18n/`.

## How a connection flows

Take "read the fault memory" on the faults page:

1. **Page.** `app/src/pages/FaultsPage.tsx` calls `call("read_faults")` from `app/src/api`. Every command and
   event, with its argument and payload types, is declared in `app/src/api/contract.ts`.
2. **Backend choice.** `app/src/api/index.ts` uses the Tauri backend (`api/tauri.ts`, `invoke` and `listen`) inside
   the app window, and the mock backend (`api/mock/`, a simulated worker with the demo car) in a plain browser.
   Only the development server and `npm --prefix app run build:demo` contain the mock backend; the app build
   leaves it out, together with the core catalogs it translates its texts with.
3. **Tauri command.** `read_faults` in `app/src-tauri/src/commands.rs` puts `Job::ReadFaults` into the worker's
   channel and returns at once. Commands that only look something up (fault code texts, the catalog) answer
   directly instead. All commands are registered in `generate_handler!` in `app/src-tauri/src/lib.rs`.
4. **Worker.** One thread (`app/src-tauri/src/worker.rs`) owns the connection and runs the jobs one after another.
   The handling is split by area in `app/src-tauri/src/worker/`: `connect.rs` (every way to connect, the demo car,
   replay, recording), `faults.rs`, `live.rs`, `health.rs`, `uds.rs`, `kkl.rs`, `bmw.rs`, `truck.rs`,
   `used_car.rs`, `adapter.rs`. Timers such as the live loop are deadlines checked between two jobs, so a stop
   request always gets through.
5. **Protocol.** The worker asks `caruspex_protocols::Obd2` (or `Uds`, `Kwp1281`, `Kwp2000`, `J1939Session`, ...),
   which builds the requests and decodes the answers, with texts from `caruspex-data`.
6. **Transport.** The protocol talks through `caruspex_link::Elm327` to a `Transport`: a serial port, TCP,
   Bluetooth, the demo car, a replay, or a front end in `caruspex-net` that turns ENET, DoIP or a CAN interface into
   ELM327 answers. K-line protocols use a `ByteStream` instead.
   Every transport can say whether the way to the adapter is gone (`Transport::lost`, which asks the operating
   system and sends nothing); `worker/link.rs` looks every two seconds and after each job, and ends the
   connection with the reason in the `closed` event. A fault memory that could not be read is an error, never
   an empty list.
7. **Events back.** The worker emits events through its `Sink` (`TauriSink` in `lib.rs`), for example
   `faults` with the rows; `app.emit` sends them to the window. Pages and the stores in `app/src/state/` subscribe
   with `on(...)` or `useBackendEvent(...)`. The log lines take the same way
   (`log_line`, to the window as `log_lines`).

The tests of the worker use a `Sink` that collects events in a list (`app/src-tauri/src/worker/tests.rs`).

The checks in `caruspex-analysis` follow one layout: the types, the limits and the function that runs
everything in the module file (`health_check.rs`, `used_car.rs`, `truck_health.rs`, `truck_used.rs`), one rule
module per area of the car in the folder of the same name (`health_check/trims.rs`, `used_car/mileage.rs`, ...).
The texts of the vehicle checks are `message::Message` patterns; statistics over recorded values are in
`series.rs`. Large files elsewhere are split the same way: `caruspex-demo/src/adapter/` (OBD, UDS, AT commands,
J1939), `caruspex-record/src/recording/` (JSON, recorder, replay) and `custom_pids/` (equations, Torque CSV,
reading), `caruspex-cli/src/commands/` (one module per group of commands).

## Where the data comes from

| Data | Edited in | Generator | Generated into |
|---|---|---|---|
| Fault codes, causes, checks | `tools/dtc/*.py` | `tools/gen_dtc.py` | `crates/caruspex-data/src/generated/` |
| Vehicle catalog, OBD socket spots | `data/vehicles/*.csv`, `data/obd_sockets.csv`, `data/search_names.csv` | `tools/gen_vehicles.py` | `crates/caruspex-vehicles/src/generated/` |
| Control unit addresses | `data/ecus/*.csv`, `data/ecu_one_model.csv` (units known from one model only) | `tools/gen_ecus.py` | `crates/caruspex-data/src/generated/` |
| PID packs | `data/pids/*.csv`, `data/obdb/`, `data/opendbc/` | `tools/gen_pids.py` | `crates/caruspex-record/src/generated/` |
| Engine codes (Wikipedia, CC BY-SA) | `data/engines/` | `tools/gen_engines.py` | `crates/caruspex-vehicles/src/generated/` |
| VIN maker codes only Wikibooks has (CC BY-SA); the rest is in `vin.rs` (NHTSA vPIC, Wikidata) | `data/wmi/` | `tools/gen_wmi.py` | `crates/caruspex-vehicles/src/generated/` |
| Frame numbers of cars built for Japan (register of New Zealand, CC BY 4.0; lists of the Japanese transport ministry, PDL 1.0) | `data/vin/frames.csv` | none, read as text | built into `crates/caruspex-vehicles/src/frames.rs` |
| Dimensions (makers' data sheets, then Wikidata CC0, then the Dutch vehicle register RDW, CC0) | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` (written by `tools/gen_rdw.py`) | `tools/gen_dimensions.py` | `crates/caruspex-vehicles/src/generated/` |
| Chinese, Japanese and Korean names of brands and models (Wikidata, CC0; characters from the Unihan database, Unicode-3.0) | `data/names/` | `tools/gen_names.py` | `crates/caruspex-vehicles/src/generated/` |
| Body shapes of the X-ray view | `data/shapes/*.csv` | `tools/gen_shapes.py` | `crates/caruspex-vehicles/src/generated/` |
| Recalls per generation (RDW, CC0; NHTSA, public domain) | (from the sources) | `tools/gen_recalls.py` | `data/recalls/recalls.z`, embedded by `crates/caruspex-vehicles/src/recalls.rs` |
| Defects per generation at the British roadworthiness test (DVSA, Open Government Licence v3.0) | (from the source) | `tools/gen_defects.py` | `data/defects/defects.z`, embedded by `crates/caruspex-vehicles/src/defects.rs` |
| Catalog copy for the browser preview and UI tests | (from the Rust catalog) | `app/scripts/extract-catalog.py` | `app/src/api/mock/data/` |
| Interface text catalogs | `translations/`, `app/src/i18n/new-texts*.json` | `app/scripts/gen-i18n.mjs` (on every UI build) | `app/src/i18n/generated/` (not in git) |
| Core text catalogs | `translations/` | `crates/caruspex-i18n/build.rs` (at compile time) | the build directory |
| Licences of everything shipped | `Cargo.lock`, `app/package-lock.json`, the Android build file, the data table in the script | `tools/gen_notices.py` | `THIRD_PARTY_NOTICES.md`, copied into `app/public/legal/` on every UI build |

Files in `generated/` folders and `app/src/api/mock/data/` are never edited by hand. The CI runs the generators
and fails when the result differs from what is committed.

Some sources need the network: `tools/gen_obdb.py --fetch`, `tools/gen_opendbc.py --fetch`,
`tools/gen_recalls.py --fetch`, `tools/gen_defects.py --fetch` `tools/gen_dimensions.py --fetch` and `tools/gen_names.py --fetch` fill a download cache in `.cache/` (not committed). The CI only checks the
conversions offline on fixtures. Once a month `.github/workflows/data-check.yml` runs `tools/check_sources.py`
and opens an issue when an upstream source has something new.

## Demo car, recordings and replay

- **Demo car** (`crates/caruspex-demo`): `DemoTransport` is a `Transport` that plays an ELM327 character by
  character, with a simulated car behind it whose state is a function of the time since "ignition on". It has
  OBD-II and UDS control units, units on the extra buses of an OBDLink, and a demo truck on J1939. The app
  connects to it with `--demo` or the Connect page, the CLI with `--demo`, and the tests use it everywhere.
- **Recordings** (`crates/caruspex-record/src/recording.rs`): `RecordingTransport` sits between the ELM327 driver
  and the real transport and writes every write and read with a timestamp as JSON Lines.
- **Replay**: `ReplayTransport` reads such a file and answers each command with what was recorded, so a session on
  somebody's car can be reproduced at the desk (`--replay <file.jsonl>` in the app and the CLI).
- **Share recording** (`crates/caruspex-record/src/share.rs`): a copy of a recording that is fit for a public
  issue, with the last digits of every VIN, the port or address and the time of day removed. The user sees a
  preview of what stays before the file is saved.
- **Browser preview**: the mock backend in `app/src/api/mock/` simulates the worker with the same demo car data,
  so the whole interface runs with `npm --prefix app run dev` and no Rust at all.

## The X-ray view

The X-ray page (`app/src/pages/XrayPage.tsx`) shows the connected car, or any generation of the catalog, as a
3D glass model with three.js, loaded only when the page opens.

- `caruspex-vehicles` provides the facts: body type, dimensions, drivetrain layout, the socket spot.
- `data/shapes/` holds one row per generation and body variant with what makes it recognisable (overhangs, glass,
  roof line, lamps, grille, one wheel in the middle or two steered axles). The rows are packed into the program (`caruspex_vehicles::shapes`, one byte per value)
  and the interface gets only those of the car shown. A generation without a row is drawn with the plain body of its
  type and era.
- `app/src/xray/shape.ts` turns both into the shape of the body, with defaults per body type and era for what a row
  leaves open, `moto.ts` and `heavy.ts` do the same for motorcycles, trucks and buses (`scale.ts` brings a light truck down to its size).
- `app/src/xray/layout.ts` places the parts, the control units the scan found (by kind and name) and the bus lines
  between them; `scene.ts` draws what the layout computed. Faults color their zone, live values hang on their part.
- `app/src/xray/body/` computes the body: `surface.ts` describes it as one mathematical surface, `mesh.ts` meshes
  that surface and cuts it along the joints, `panels.ts` says where the doors, windows and flaps are, `face.ts` and
  `details.ts` add lamps, grille, mirrors and handles. Only the left half is computed, the right one is its mirror
  image. `body/heavy/` does the same for truck cabs, box bodies and buses. A motorcycle has no closed body; its
  fairing, tank and mudguards are thin sheets in `parts/bodywork.ts`, like the double walls of a pickup's bed.
- `app/src/xray/parts/` gives the parts their form: `kit.ts` is the box of building blocks (turned, pressed, bent and
  bolted pieces), the other files build engines, gearboxes, axles, wheels, seats and so on from the box that
  `layout.ts` gave the part. A part without a detailed form is drawn as the plain body of the layout, and the plain
  body also stands in for the mouse.
- `app/src/xray/engines.ts` knows the kind of engine of a model line: in line, V or flat, how many cylinders, cooled
  by water or air. It is the typical engine of the line, not the one of the individual car; without an entry it is a
  four in line.
- Both run in a web worker that ends when it is done (`aside.ts`), so the page stays responsive while a car is built;
  the arrays are freed once the graphics card has them. A change of the theme keeps the geometry. Phones get a
  coarser version.
- `app/src/xray/labels.ts` puts the live values beside the car instead of on it, with a fine line to their part.
- Without WebGL the page falls back to the 2D side view (`components/VehicleDiagram.tsx`).
- `app/src/xray/layout.test.ts` builds a model of every generation of the catalog and checks it (wheels on the
  ground, parts inside the body). `tools/xray_shots.py` takes pictures of many generations with the built app for a
  contact sheet; `tools/xray_bench.py` takes pictures of the scene alone from the development server, with the
  number of triangles and draw calls.

## Release and updater

- A release starts with `bash tools/release.sh <version>`, which prepares a branch locally (version in
  `Cargo.toml` and `app/package.json`, `changelog/<version>.md` in German and English, every check of a pull
  request through `tools/check_all.sh`, packages, smoke test, screenshots) and pushes nothing.
- After the pull request is merged, the maintainer pushes the tag `v<version>`. The CI builds and smoke-tests the
  packages on Windows, Linux and macOS; the `release` job checks that the tag matches the version, signs the update
  packages with the updater key held as a repository secret, runs `tools/release_assets.py` (checks every signature
  against the two public keys built into the app, writes `latest.json`) and publishes the GitHub release. The Android APK
  is signed and attached only when its signing secrets exist.
- The updater in the app (`app/src-tauri/src/update.rs`) asks the newest release of this repository for
  `latest.json`, downloads only from this repository's releases and installs a package only when its signature
  matches one of the two public keys in the app (the release key, or the backup key kept offline, see
  [incident.md](cra/incident.md)). Both the check and the installation can be switched off in the settings.
- Next to the packages every release carries `SHA256SUMS`, a Sigstore bundle of GitHub's build provenance for
  every file (`actions/attest-build-provenance`) and one SBOM per platform (`tools/sbom.py`, CycloneDX). The job
  waits for the audit of the dependencies and the sanitizers as well. These
  files have their own names and are added before the release is created, so `latest.json` and the update
  packages stay exactly as the updater expects them. How to check a download is in
  [SECURITY.md](../SECURITY.md#checking-a-download).
- None of the release steps run for pull requests or in forks.

## Security and the Cyber Resilience Act

[docs/cra/](cra/scope.md) holds the scope assessment for the EU Cyber Resilience Act, the risk assessment of
Caruspex, the mapping of the essential requirements to the code ([requirements.md](cra/requirements.md)), the user
information, the support statement, the [checklist for a release](cra/release-checklist.md) and the
[steps for an emergency](cra/incident.md). Keep [risk-assessment.md](cra/risk-assessment.md) current when a change
adds a new way to an adapter, a new file format, a network request, something written to a car or a step in the
release workflow.
