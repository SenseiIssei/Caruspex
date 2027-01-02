# Caruspex

<!-- languages -->
**English** · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Free, open-source vehicle diagnostics for every car brand, on Windows, Linux, macOS and Android.
Plug in a cheap ELM327 or another common adapter, then read and clear fault codes, watch live data,
check emission readiness and the battery, and see in plain words what a code means and whether the car
is still safe to drive. Beyond standard OBD-II, Caruspex talks to every control unit over UDS, to BMW over
ENET, to newer cars over DoIP, listens to Tesla's CAN bus, reads EV battery health and drives VW/Audi
control units byte by byte over a KKL K-Line cable.

![Overview with live gauges](docs/screenshot-overview.png)

<!-- start -->
## Start in three steps

**1. An adapter for the diagnostic socket**

| Your car | What fits |
|---|---|
| Almost any car: petrol from 2001, diesel from 2004, in the US from 1996 | An [ELM327 adapter](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html) over USB, Bluetooth or Wi-Fi, or an [OBDLink](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html) |
| VW, Audi, Seat and Skoda from about 1990 to 2004 | A [KKL cable](https://senseiissei.github.io/Caruspex/en/kkl.html) (VAG 409.1), best with an FTDI chip: it reaches every control unit |
| BMW and Mini from the F series on | An ELM327 adapter, or an [ENET cable](https://senseiissei.github.io/Caruspex/en/enet.html) |

No adapter yet? The built-in demo car shows you everything without one. All other cables are under [adapters and interfaces](https://senseiissei.github.io/Caruspex/en/interfaces.html).

**2. Download, free and without an account**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [all files](https://github.com/SenseiIssei/Caruspex/releases/latest)

The packages are not signed yet, so the system asks once. Windows: "More info", then "Run anyway". macOS: after the first try, System Settings, Privacy & Security, "Open Anyway". Android: open the file and allow your browser once to install unknown apps. Android asks because the app does not come from the Play Store.

**3. Plug in, ignition on, "Find adapters"**

Caruspex lists what it found, one click connects. It reads; it only clears fault codes or moves a part after asking you. The iPhone app is in test through [TestFlight](https://testflight.apple.com/join/R3R5avF2) and not in the App Store yet. Only a few real cars have been tried so far, so a [test report](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) helps everyone.
<!-- /start -->

<!-- docs -->
**Documentation:** [install, first steps, every adapter and interface, privacy, FAQ](https://senseiissei.github.io/Caruspex/en/index.html), in all 18 languages.

**Wiki:** [every page of the app, all adapters, the command line and how Caruspex is built](https://github.com/SenseiIssei/Caruspex/wiki).

**Without installing:** [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=en) reads and clears fault codes in Chrome or Edge (prototype), and the [fault code database](https://senseiissei.github.io/Caruspex/en/dtc/index.html) explains more than 3,400 generic codes, each on its own page.
<!-- /docs -->

<!-- contrib -->
**Contributing:** code, translations and test reports are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md). Questions, ideas and talk about your car go into the [Discussions](https://github.com/SenseiIssei/Caruspex/discussions).
<!-- /contrib -->

<!-- ask -->
**A question or a problem?** Write a mail to [dev@senseiissei.dev](mailto:dev@senseiissei.dev) or post on [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose), both are fine. On GitHub everyone can read it. Leave out the VIN and other private data if you do not want to share them.
<!-- /ask -->

The name comes from the *haruspex*, the Roman seer who read omens from the entrails. Caruspex reads the car's.

The application speaks 20 languages, the interface and every fault code text alike: English, German, Spanish,
French, Portuguese, Italian, Dutch, Polish, Czech, Russian, Ukrainian, Turkish, Arabic and Hebrew (right to left), Chinese (simplified and traditional),
Japanese, Korean, Hindi and Indonesian. It follows the system language, can be switched in the settings, or
forced per run with `--language fr` and so on. How translations are made and checked is in
[translations/TRANSLATING.md](translations/TRANSLATING.md).

## Features

### Knows the car
- After connecting, Caruspex reads the VIN and tells you which car it is: make, model, generation, model year.
- A catalog of more than 8,800 model generations from 583 brands, 1980 to today, including brands that no longer exist.
- For every generation: which diagnostic connector, where it sits, which protocol, and whether OBD-II, a KKL cable or only the maker's own tools will work.
- A VIN checker for any VIN: manufacturer, country, model year, check digit, model code.
- A garage that recognises every car by its VIN and keeps the history of its checks and odometer readings.
- Component tests (mode 06) over time: the garage shows whether a value is heading for its limit, long before the warning lamp.
- Scans of all control units kept per car, with a comparison of two of them: new and gone fault codes, other software, another unit.

![Vehicles](docs/screenshot-vehicles.png)

### One-button health check
- Reads the fault memory, readiness monitors and component tests, then watches mixture, temperatures, oxygen sensors and charging voltage for half a minute.
- A score from 0 to 100 where every point lost is explained in plain words, with the next step.
- Ready for the emissions test? Which monitor is still open and how to drive to finish it.
- An inspection report as PDF, for printing or for the workshop.

![Health check](docs/screenshot-health.png)

### Fault memory
- Stored, pending and permanent codes; with several control units, each code shows who reported it (engine, gearbox).
- About 9,400 standard codes (P, C, B, U) plus manufacturer codes for VAG, Ford, GM, Toyota, Honda, Nissan, Hyundai/Kia, Subaru and more. A P1 code is read the way the detected brand means it.
- A traffic light per code and the question everyone asks first: may I keep driving?
- Usual causes, things you can check yourself, and a rough cost class.
- The car in see-through view shows where the affected part sits.
- Clearing with a clear warning and an automatic re-read; CSV export.
- After a repair it asks what it was in the end. The answer stays with the car, and you can share it.

![Fault memory](docs/screenshot-faults.png)

### What should I do now?
- One page that sorts everything Caruspex found into three steps: stop now, to the workshop soon, can wait.
- Every point with one plain sentence why, a rough cost range and a note to show at the workshop (code, control unit, area, usual causes).
- OBD cannot see whether the engine light flashes or a red warning light is on: two tick boxes ask, and a flashing light with misfires moves the point to "stop now".

![What should I do now](docs/screenshot-todo.png)

### Used car check
- For the viewing before you buy: does the VIN in the car match the papers and the catalog, does the mileage agree between control units, were the faults cleared shortly before (distance and time since clearing)?
- Readiness monitors, stored faults, the health check and, on electric cars, the battery state.
- A traffic light, the questions to ask the seller and a PDF for the purchase.

![Used car check](docs/screenshot-used-car.png)

### X-ray view in 3D
- The connected car as a glass model you can turn: engine or motors, gearbox, tank or high-voltage battery, exhaust, radiator, the 12 V battery and the OBD socket, laid out after the body type and drivetrain of the detected car.
- Every control unit found by the scan sits where it usually is, joined by its data lines (powertrain and comfort CAN); while Caruspex reads, small packets travel to the unit being asked.
- Faults light up their area and turn the responsible control unit red, live values sit on the part they belong to, and "Check car" flies the camera to each finding. Layers can be switched off one by one.
- Typical dimensions for the body type and era, not a replica of the exact model: the makers' design data and wiring diagrams are not freely available.

![X-ray view](docs/screenshot-xray.png)

![Cars and motorcycles of the catalog in the X-ray view](docs/xray-cars.png)

### Live data
- Every mode 01 value of SAE J1979 up to PID C4: 145 PIDs with more than 300 readings, grouped and searchable. Plus 15 for the battery of electric cars, up to PID D2: charging power, cell voltages and temperatures, energy, limits, certified energy and range.
- Odometer, gear, oil temperature, fuel rate, torque, boost, exhaust temperatures, particulate filter, AdBlue, NOx and hybrid battery, as far as the car reports them.
- Rolling chart and CSV recording.
- Smallest, average and largest reading for every value, and your own warning limits with a message on every page and an optional tone.
- While values are running it asks for pending faults every 30 seconds and reports a new code at once, often before the engine light comes on. Off until you switch it on.

![Live data](docs/screenshot-live.png)

### Measuring
- Trip computer: consumption live and on average, cost, CO2, distance and a gentle driving style score, even for cars without a trip computer of their own.
- Compare drives: two saved drives on top of each other by engine speed, road speed or load, for example before and after a repair, with clear differences first.
- Performance: 0 to 100 km/h, 80 to 120, quarter mile and braking distance from the speed signal (closed roads only).
- Battery and alternator: resting voltage, cranking dip, charging voltage with and without load, guided in four steps.

### Inspection
- Readiness monitors in plain words, freeze frame, VIN.
- Readiness on this drive as well (PID 41): which self-tests have finished on the current drive, which are still running and which the car switched off this time (too cold outside, tank too empty), next to the state since clearing. For every test still open, how to drive to finish it, cold start ones first.
- Mode 06 component monitoring with value and limits, misfire counts per cylinder.
- ECU names, calibration IDs and checksums from mode 09, per control unit.
- Raw ELM327 terminal.

### Adapter check
- Genuine ELM327 or clone? It asks for the commands of each version, measures the response time and says honestly what follows from that.
- Recognises OBDLink and other STN adapters.
- Never writes anything to the adapter.

![Adapter check](docs/screenshot-adapter.png)

### Every cable, every way into the car
Caruspex finds out by itself what is plugged in and what the car speaks.

| Interface | Examples | How |
|---|---|---|
| ELM327 over USB, Bluetooth, Bluetooth LE, Wi-Fi | cheap ELM327, Vgate, vLinker, Veepeak | serial port, paired or direct BLE, TCP |
| STN chips | OBDLink SX, EX, MX+, CX | as ELM327, with faster timing |
| SAE J2534 PassThru | Tactrix OpenPort 2.0, Mongoose, VCX Nano, Scanmatik, Godiag, VAS 5054A in J2534 mode | the maker's 64-bit driver, CAN with ISO-TP done by Caruspex |
| SLCAN / Lawicel | CANable, USBtin, CANUSB | serial port, found by the automatic port search; boards that offer it over Wi-Fi, also on a phone |
| candleLight (Windows, macOS) | CANable, CANtact | straight over USB, no driver to install |
| GVRET | Macchina M2 and A0, ESP32RET | serial port or Wi-Fi, the latter also on a phone |
| SocketCAN (Linux) | PEAK PCAN-USB, Kvaser, CANable with candleLight, Raspberry Pi CAN hats | can0 and friends |
| KKL cable (VAG 409.1) | FTDI or CP2102 cables | K-Line, KWP1281 and KWP2000 |
| ENET cable or Wi-Fi adapter | BMW and Mini from the F series | HSFZ over Ethernet, or over the adapter's own Wi-Fi, also on a phone |
| DoIP cable | many cars from about 2016 | ISO 13400 over Ethernet |

On every one of them the same functions work: OBD-II and OBD on UDS, every control unit over UDS, BMW
addressing, listening to broadcast values (Tesla), recording and replay. candleLight, GVRET, and CAN and
ENET over Wi-Fi have only been tried against simulated devices so far, not with real hardware.

![Connect](docs/screenshot-connect.png)

### All control units over CAN (UDS)
- With a plain ELM327, Caruspex asks every control unit one by one: engine, gearbox, ABS, airbag, instrument cluster, climate and more, on most cars from about 2008.
- Fault memory per unit with the failure type (short circuit, open circuit, implausible ...), part number, software and hardware version.
- Address lists for VAG, BMW and Mini, Ford, Mazda, GM, Toyota, Nissan, Hyundai/Kia, Renault and PSA; for everything else a sweep over the usual addresses.
- BMW and Mini from the F series on with BMW's own extended addressing over 6F1, plus a sweep over all 160 diagnostic addresses; fault codes in BMW's format as ISTA shows them (e.g. 480A10).
- Clearing per unit, with a warning.

![All control units](docs/screenshot-ecus.png)

### VW and Audi over a KKL cable (KWP1281 and KWP2000)
- Throttle body adaptation: the real basic setting in measuring block 060 or 098 (only over KWP1281; closed for now over KWP2000 and TP 2.0, because no safe way is documented).
- Scan every control unit, including ABS, airbag, instrument cluster and comfort, with a printable report.
- Adaptation channels, deliberately read-only, and the output test (it switches real parts and starts only after you confirm).

### Manufacturer and custom values
- Electric car batteries: state of health, charge, cell voltages with spread, temperatures, for Hyundai Kona and Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf and Tesla Model 3 and Y (by listening on the CAN bus); every value with a documented source.
- Manufacturer values for about 640 more vehicles from the [OBDb](https://github.com/OBDb) project (battery, tyre pressure, oil, odometer and more), offered automatically for the detected car; every equation is checked against OBDb's own decoder.
- Load your own values in the widely used Torque CSV format, with a complete evaluator for Torque equations.

![Battery and charging](docs/screenshot-battery.png)

### Record and replay
- Record a session with the car into a file and play it back later without the car, handy for troubleshooting.

### Without a car or adapter
- A built-in demo car: it drives, warms up, has a few faults stored and talks like a real ELM327 over CAN.
- An offline lexicon of all codes, filterable by brand.

### Look and feel
- A new interface in the style of Odysync: calm, dark, with smooth transitions.
- Step-by-step connecting with an automatic search over all ports, and when it fails a short checklist for that kind of connection (driver, pairing, ignition, bit rate, clone adapters) with what Caruspex already found out.
- Beginner and pro mode: beginners see the everyday pages, the workshop tools (KKL, adaptation, raw commands, addresses) appear in pro mode.
- 20 languages; settings apply immediately.
- Updates itself: at start it asks GitHub for the newest release and nothing else (no data about you or the car).
  A newer version is downloaded from the GitHub releases, installed only if its signature matches one of the two
  keys built into the app, and Caruspex restarts; it asks first unless "Install updates automatically" is on. Both
  can be switched off in the settings.

## Supported vehicles

Any vehicle with OBD-II or EOBD: in Europe petrol cars from 2001 and diesels from 2004, in the US from 1996. Older VW, Audi, Seat and Skoda from about 1990 work over the KKL cable. The Vehicles page tells you which way works for a given car.

| Era | Bus | Examples |
|---|---|---|
| until about 1995 | manufacturer specific | VAG with KKL through the 2x2 plugs, otherwise workshop tools only |
| 1996 to about 2003 | K-Line (ISO 9141-2, KWP2000) | Audi A2, VW Golf IV, Toyota, Renault |
| from about 2004 | CAN (ISO 15765-4) | Audi A4 B7, VW Golf V, modern Japanese cars |
| US until about 2005 | SAE J1850 PWM and VPW | Ford, Chevrolet |
| newest cars | OBD on UDS (SAE J1979-2) | required in the US from model year 2027, already in some newer cars; detected and translated automatically |
| BMW and Mini from the F series | ENET (HSFZ over Ethernet) or D-CAN with 6F1 addressing | every control unit |
| many cars from about 2016 | DoIP (ISO 13400) with a DoIP cable | OBD over Ethernet, found automatically |
| Tesla Model 3 and Y | no OBD: broadcast CAN frames | battery, cells, temperatures, speed, odometer by listening (adapter cable at the rear of the centre console, not on the diagnostic connector) |

Pure electric cars do not have to offer OBD-II emissions data. Some answer partly anyway; for cars without any answer but with traffic on the bus, Caruspex connects for listening and reads what the built-in packs know (Tesla Model 3 and Y so far).

## Supported adapters

- Any **ELM327**-compatible adapter: USB, classic Bluetooth (directly over RFCOMM on Windows and Linux once paired, or through its COM port), **Bluetooth LE**
  (Vgate iCar Pro BLE, vLinker, OBDLink CX, Veepeak BLE and other adapters with the usual GATT services; found by a
  scan, no pairing) or Wi-Fi via TCP
- An **ENET cable** (OBD to RJ45) for BMW and Mini from the F series on: Caruspex finds the car on the network
  (HSFZ, ports 6811 and 6801) and reads every control unit over Ethernet, no adapter chip in between. The computer
  needs an automatic address (169.254.x.x), which Windows, macOS and Linux assign by themselves when no DHCP answers.
  Caruspex only reads here as well; coding and flashing stay with E-Sys, ISTA or the tuning tools.
- Any **KKL cable (VAG 409.1)**. FTDI or CP2102 based cables are far more reliable on the K-Line than the
  cheapest clones; for KWP1281 a genuine FTDI FT232RL is recommended.
  On an Android phone with an OTG adapter too, for reading only (new in 0.36, not tried on a car yet).
- The open-source **OpenDIAG adapter** (ESP32-S3): ELM327 over USB and Bluetooth LE, and its J2534 driver. Firmware in
  [opendiag-firmware](https://github.com/maximus64/opendiag-firmware), board in
  [opendiag-hardware](https://github.com/maximus64/opendiag-hardware). Tested with cars over USB and Bluetooth LE, not yet over J2534.

Proprietary interfaces such as Delphi DS150E, Autocom or VAS 5054A are not supported, they do not speak ELM327.

| Function | ELM327 | KKL 409.1 |
|---|---|---|
| Read and clear engine faults | yes | yes |
| Live data, freeze frame, readiness | yes | yes |
| ABS, airbag, instrument cluster, comfort | over CAN, from about 2008 | yes |
| Manufacturer measuring blocks | **no** | yes |
| **Throttle body adaptation** | **no** | yes |

This is a hardware limit, not a software one: KWP1281 is a block protocol in which every byte is
acknowledged by the other side. The ELM327 firmware only handles whole request/response pairs.
A KKL cable passes the K-Line through raw, so Caruspex can speak the protocol itself.

### Two VAG protocols, detected automatically

| Protocol | Typical for | Basic settings |
|---|---|---|
| KWP1281 (block protocol) | 1.4 MPI engines | dedicated command (block 0x28) |
| KWP2000 (ISO 14230) | 1.6 FSI with Bosch MED | closed for now, no safe way is documented |

Adaptation channels and output tests are currently implemented on the KWP1281 path; on KWP2000 the
application says so instead of failing silently.

VW, Audi, Seat and Skoda from about 2004 to 2012 use VW TP 2.0 over CAN. The app reaches all control units there through a raw CAN interface (J2534, SLCAN, SocketCAN, PCAN, Kvaser). The command line program (`caruspex_cli tp20`) also does it through an ELM327 or STN adapter, read-only. So far this is tested against simulated control units, not on a car.

## Highlights

- **Two complete diagnostic stacks**: standard OBD-II/EOBD through any ELM327 adapter, and VW/Audi
  manufacturer diagnostics (KWP1281 and KWP2000) over a raw KKL K-Line cable.
- **Protocols implemented from scratch**: KWP1281 acknowledges every single byte with its one's complement,
  something ELM327 firmware cannot do. Caruspex drives the K-Line itself, including the 5-baud wake-up
  address that is bit-banged by toggling the serial break signal with deadline-based timing, so OS
  scheduling jitter does not accumulate across the ten bits.
- **Automatic protocol detection**: after the wake-up, the ECU's two key bytes tell whether it speaks
  KWP1281 or KWP2000 (ISO 14230); Caruspex switches accordingly.
- **Modular Rust workspace**: one crate per area (adapter links, protocols, network and CAN, vehicles, data,
  recordings, analysis, demo car, command-line tool), and the Tauri application on top. The core knows nothing
  about the interface, so the app and the command-line tool run on exactly the same code.
- **Tested without a car**: simulated ECUs (`crates/caruspex-protocols/tests/common/`) reproduce the
  byte-by-byte handshake, fake gateways stand in for ENET and DoIP, a fake J2534 driver covers the PassThru path,
  and a Python ELM327 simulator allows end-to-end runs of the app.
- **One set of translations**: the core and the interface share the same translation files in
  `translations/<code>/`, in 20 languages. The core looks its texts up by the English text, the interface builds
  its catalogs from the same files.
- **Recognises every car**: a VIN decoder with 1,280 manufacturer codes and a catalog of more than 8,800
  model generations since 1980 tell which car is connected and what works with it.
- **Built-in demo car**: an in-process ELM327 with an engine and a gearbox on CAN, so everything can be tried
  without hardware.
- **Generated data, not hand-typed**: about 16,000 trouble codes, many of them computed from regular code families
  (per cylinder, per bank, per oxygen sensor) by `tools/gen_dtc.py`.

## Tech stack

| Area | Technology |
|---|---|
| Language | Rust (edition 2024) |
| Interface | Tauri 2 with React 19 and TypeScript, built with Vite |
| Libraries | `serialport` (serial ports), `btleplug` (Bluetooth LE), `libloading` (J2534 drivers) |
| Localization | One set of JSON files in `translations/` for core and interface, 20 languages |
| Build | Cargo workspace, npm for the interface |
| Tests | `cargo test` against simulated ECUs, fake gateways and a fake J2534 driver |
| Tooling | Python 3 (code and table generators, translation checks, ELM327 simulator) |
| Platforms | Windows 10 and 11, Linux, macOS, Android |

<!-- tested -->
## Tested with

What has really been tried with Caruspex so far, listed honestly. Everything else is built after the specifications and tested against simulated control units, fake gateways and fake drivers, but not yet on a real car.

| Car | Interface | Works | Still open | Version, report |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | live values, readiness and faults over OBD (the car reports no VIN) | changed in 0.34.1, not yet confirmed on the car | 0.34.0, [#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • VIN, readiness and faults over OBD<br>• faults read: engine, ABS, airbag, climate control, instrument cluster, immobiliser, comfort system | tried with the reporter's own build, not yet with a release | 0.40.0, [#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | VIN, readiness and faults over OBD | single control units | 0.29.0, [#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | KKL cable, VAG 409.1, FTDI FT232R | • faults read: engine, ABS, airbag, instrument cluster<br>• answers: immobiliser<br>• measuring blocks | • not found: climate control<br>• changed in 0.30.0, not yet confirmed on the car | 0.29.0, [#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | KKL cable, FTDI FT232R | • faults read: engine, ABS, airbag, instrument cluster<br>• answers: immobiliser<br>• measuring blocks | • answers only sometimes: ABS<br>• not found: climate control<br>• changed in 0.30.0, not yet confirmed on the car | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d)), [#72](https://github.com/SenseiIssei/Caruspex/issues/72), [#110](https://github.com/SenseiIssei/Caruspex/issues/110), [#133](https://github.com/SenseiIssei/Caruspex/issues/133), with log |
| BMW i4 G26 | ENET network cable | • 28 control units with their faults<br>• high-voltage battery and odometer | OBD values over this cable | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5)), [#117](https://github.com/SenseiIssei/Caruspex/issues/117), [#119](https://github.com/SenseiIssei/Caruspex/issues/119), with log |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | live values, readiness and faults over OBD (the car reports no VIN) | single control units | 0.34.0, [#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | live values, readiness and faults over OBD (the car reports no VIN) |  | 0.34.0, [#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| Ford F-150, 2017, 2.7 EcoBoost | OBDLink MX+, Bluetooth | • VIN, readiness and faults over OBD<br>• 15 control units with their faults |  | 0.41.0, [#713](https://github.com/SenseiIssei/Caruspex/issues/713) |
| Opel Combo E, 2020 | OpenDIAG, USB and Bluetooth LE | • VIN, readiness and faults over OBD<br>• faults read: engine, ABS | answers only sometimes: ABS | 0.41.0, [#690](https://github.com/SenseiIssei/Caruspex/issues/690), [#692](https://github.com/SenseiIssei/Caruspex/issues/692) |
| Opel Zafira B, 2012 | OpenDIAG, USB and Bluetooth LE | VIN, readiness and faults over OBD | single control units | 0.41.0, [#687](https://github.com/SenseiIssei/Caruspex/issues/687), [#689](https://github.com/SenseiIssei/Caruspex/issues/689) |
| VW Golf IV, 2001, 1.6 (AZD) | KKL cable, VAG 409.1, CH340 | • faults read: engine, ABS, airbag, climate control, instrument cluster, comfort system<br>• faults cleared: engine, ABS, airbag, climate control, comfort system | • answers only sometimes: airbag, climate control<br>• tried with the reporter's own build, not yet with a release | 0.39.0, [#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| none, adapter test without a car | OBDLink with the STN2232 chip | chip, firmware and commands recognised |  |  |
|  | every other adapter and interface |  | not yet tested on a real car |  |

Tried Caruspex on your car? Please send a [test report](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): every report goes into this list, per brand and interface.
<!-- /tested -->

<!-- help -->
## How you can help

Caruspex is a hobby project I work on in my free time. Some things I cannot do on my own, and each of them helps every user:

- **Try it on your car.** Beyond the demo car, almost everything is only tested against simulated control units so far. A short [test report](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) with car, adapter and what worked or failed is the most useful help of all. I especially need:
  - cars with a K-line, such as the VW group up to about 2005 or BMW E-series, with a KKL or OBDLink cable;
  - VW group diesels: whether the engine control unit allows the extended diagnostic session for the soot values, at idle and while driving;
  - newer cars with DoIP (VW MEB, Volvo, Mercedes with MBUX): the list of control units a scan finds;
  - electric cars, above all Tesla Model S and X, BYD, Xpeng and NIO.
- **Share a recording.** Record a session in the app and use **Share recording**: it removes personal data and shows you what stays before anything leaves your computer. Recordings show exactly how a car answers and let me support it without having it here.
- **Point me to free sources.** Manufacturer fault codes (for example BMW, Opel, Renault, PSA and Volvo), the exact spot of the OBD socket and signals for more cars only go in from sources that may be used freely (CC0, CC BY, CC BY-SA, MIT or public domain). If you know one, open an issue with the link. Telling me where the socket sits in your own car helps too.
- **Improve a translation.** Caruspex speaks 20 languages, and no native speaker has checked most of them yet. If something reads oddly in your language, [translations/TRANSLATING.md](translations/TRANSLATING.md) shows how to fix it.
- **Code.** Pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md).
- **Buy me a coffee.** Caruspex is free and stays free. If it saved you a trip to the workshop, you can support it on [GitHub Sponsors](https://github.com/sponsors/SenseiIssei), [PayPal](https://paypal.me/DevMercySF) or [Ko-fi](https://ko-fi.com/senseiissei).

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## Download

Ready-made packages are on the [releases page](https://github.com/SenseiIssei/Caruspex/releases):

| System | File | Notes |
|---|---|---|
| Windows 10 and 11, 64-bit | `Caruspex-<version>-windows-x64-setup.exe` | Installs without admin rights and can put `caruspex_cli` on the search path. It updates an installed 0.8 in place and installs the WebView2 runtime only if it is missing |
| Windows 10 and 11, 64-bit | `Caruspex-<version>-windows-x64.zip` | Portable, unzip and start. Needs the WebView2 runtime, which Windows 10 and 11 already have |
| macOS 13 and newer, Apple Silicon | `Caruspex-<version>-macos.dmg` | Drag the app to Applications |
| Linux, x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` and start it |
| Debian and Ubuntu, 64-bit | `Caruspex-<version>-linux-amd64.deb` | Install with `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |
| Android 8 and newer (ARM, 64-bit) | `Caruspex-<version>-android-arm64.apk` | Open the file and allow your browser once to install unknown apps. Android asks because the app does not come from the Play Store. |
| Command-line tool only | `caruspex_cli-<version>-windows-x64.zip`, `caruspex_cli-<version>-linux-x86_64.tar.gz`, `caruspex_cli-<version>-macos.tar.gz` | For scripts and servers, no interface |

The packages are not signed yet, so the system asks once. Windows: "More info", then "Run anyway". macOS: after the first try, System Settings, Privacy & Security, "Open Anyway".

## Building

Requirements: the stable Rust toolchain (edition 2024, Rust 1.94 or newer), Node 26 with npm, and Python 3 for
the generators and translation checks. On Linux the system packages the interface and the adapter links need
(Debian and Ubuntu names):

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

Windows needs the C++ build tools of Visual Studio (the workload "Desktop development with C++" of the
[Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)) and the WebView2 runtime (part of Windows 10
and 11), macOS needs the command line tools of Xcode (`xcode-select --install`).

Install the interface dependencies once, then build the command-line tool and the application:

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app` starts the application with live reload while you work on it. The
interface alone, without the Tauri window, runs in a normal browser with the built-in demo car:

```bash
npm --prefix app run dev
```

Open `http://localhost:5287/?demo` to connect to the demo car at once. `?lang=de` picks a language and
`?theme=light` the light theme, for example `?demo&lang=de&theme=light`. Without the Tauri shell there is no
adapter access, so the browser version only knows the demo car.

### Serial port permissions on Linux

To access the adapter without `sudo`:

```bash
sudo usermod -aG dialout $USER
```

Then log out and back in.

## Build outputs

| Output | Description |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | The application with the Tauri interface (`tauri build` also writes the installers and bundles to `target/release/bundle/`) |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | Scriptable command-line tool on the same core, see [Command-line tool](#command-line-tool) |

### Packages and releases

`bash tools/package.sh` builds the packages of the current system into `dist/`: the installer and two zips on
Windows (the installer needs [Inno Setup 6](https://jrsoftware.org/isinfo.php)), the dmg and the command-line archive
on macOS, the AppImage, the `.deb` and the command-line archive on Linux. `bash tools/smoke_test.sh` then installs or
opens them like a user would, starts both programs and removes them again. The CI does both on every run.

A release comes from a tag. `bash tools/release.sh <version>` prepares it on its own branch without pushing anything:
it sets the version in `Cargo.toml` and `app/package.json`, creates `changelog/<version>.md` (German and English),
runs the checks, tests, packages and smoke test, and refreshes the README screenshots (`tools/screenshots.sh de` and
`tools/screenshots.sh en`). After the pull request is merged, tag `v<version>` and push the tag. The CI builds all
three systems and publishes the release with the packages and the change list.

The CI (`.github/workflows/build.yml`) first runs formatting, the generated-table check, the translation check, the
interface build and clippy on Linux, then tests, packages and smoke-tests Windows, Linux and macOS.
A second workflow (`.github/workflows/data-check.yml`) looks once a month for new VIN codes, vehicles and DBC files
upstream and opens an issue with what is new.

## Tests

```bash
cargo test --workspace
```

About 2,000 tests run in a few minutes, all without a car. They cover the ELM327 response parser, trouble-code
decoding, PID conversion, vehicle profiles and the VIN decoder, the OBD-II and UDS services against the demo car,
full KWP1281 and KWP2000 sessions against simulated control units, ENET (HSFZ) and DoIP against fake gateways,
SLCAN, GVRET, candleLight and the J2534 path against fake devices and drivers, recordings and replay, and the analysis (health check, battery test,
trip computer, performance timer). The command-line tests run the built `caruspex_cli` and compare its output with
the golden files in `crates/caruspex-cli/tests/golden/`, which hold what the earlier C++ version printed for the same
commands, so any difference to the old tool shows up.

The checks the CI runs besides the tests:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

The first two are formatting and lints. `tools/i18n_rust.py --strict` fails when a text in the core is missing from
the translation files or a translation is missing in one of the 20 languages; the interface build checks its own
texts the same way when `I18N_STRICT=1` is set. Run `python tools/gen_dtc.py`, `gen_vehicles.py`, `gen_ecus.py` and
`gen_pids.py` to refresh the generated tables; the CI fails if they differ from what is checked in.

## Try it without a car

The quickest way is the built-in demo car: pick "Demo car" on the Connect page, or start with

```bash
target/release/caruspex --demo --language en
```

`caruspex --help` lists every option of the application: `--tcp`, `--port`, `--bluetooth`, `--enet`, `--can`,
`--replay`, `--report`, `--language`, `--theme`, `--page`, `--shot` and `--size`.

The Python simulator plays either the Audi A2 engine on the K-Line or, with `--can`, a CAN car with engine
and gearbox (headers, ISO-TP, modes 06 and 09 per control unit):

```bash
python tools/mock_elm327.py --can
```

Then connect the application (on Windows the binary is `target/release/caruspex.exe`):

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

The command-line tool works against the simulator as well:

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### Command-line tool

`caruspex_cli <command>` with `--demo`, `--tcp HOST[:PORT]`, `--port NAME [--baud N]`, `--enet HOST|auto`,
`--can SPEC` or `--replay FILE`:

| Command | What it does |
|---|---|
| `read` | Warning lamp, readiness (since clearing and on this drive) and fault codes, with the meaning for the make when the VIN gives it away |
| `vin` | VIN, what it says (maker, country, model year, check digit) and the matching car from the catalog |
| `freeze` | Every freeze frame, one per stored fault |
| `lifetime` | Distance, fuel and engine run time since the car was new, as new cars in the EU have to give them out since 2021. Unconfirmed: the layout of the answer was checked on one car only |
| `health` | Health check: faults, readiness, mode 06 and a live series (`--seconds N`, 15 by default) |
| `probe` | Adapter test: what the ELM327 really is, which commands it knows, round trip times |
| `uds` | UDS on CAN: identification and fault memory of every control unit (`--ids A,B,...` for your own addresses) |
| `custom` | Maker and custom values of a built-in pack (`--pack NAME`) or a Torque CSV (`--csv FILE`), once |
| `log` | Live values as CSV, line by line into a file or to the standard output (`--pids 0C,0D`, `--every MS`, `--seconds N`), with the same small memory after a minute and after a day |
| `pids` | The live values the car offers (mode 01) as CSV, or with `--json` as JSON. No VIN in the CSV |
| `live`, `info`, `clear`, `ecus`, `ports`, `kklcheck` | Live values, VIN and first freeze frame, clearing, all per control unit, serial ports, KKL cable self-test |
| `enet`, `interfaces` | Looks for BMW and Mini cars and DoIP cars on the network; lists the CAN interfaces of this computer (J2534 drivers, SocketCAN) |
| `mcp` | MCP server: AI programs such as Claude Desktop, Claude Code, VS Code or Cursor read the car through Caruspex, see [docs/mcp.md](docs/mcp.md) |
| `version`, `help` | Version of the program, the full list of commands and options |

`--json` prints `read`, `clear`, `live`, `vin`, `health`, `probe`, `freeze`, `info`, `ecus`, `uds` and `custom` as JSON for scripts, `--record FILE`
saves the whole session with the adapter for `--replay`, `--fast-timing` switches the adapter to aggressive adaptive
timing, `--no-can` keeps a Toyota 4Runner of 2003 or 2004 off CAN (even an attempt can upset its stability control),
`-v` logs every adapter command (to stderr together with `--json`). `caruspex_cli help` lists everything.

```bash
target/release/caruspex_cli health --demo --json > health.json
```

The screenshots on this page come from the demo car, taken by the app itself:
`--demo --page faults --shot shot.png --size 1440x920` opens a page, saves a picture of the window after a
few seconds and quits (`tools/screenshots.sh` takes the whole set).

## Project structure

```
crates/caruspex-i18n/       Languages: German and English in the code, the other 17 from translations/
crates/caruspex-vehicles/   VIN decoder and the vehicle catalog (brands, models, generations, sockets, buses)
crates/caruspex-data/       Trouble codes, PIDs, control unit addresses, code-to-component mapping
crates/caruspex-link/       Ways to the adapter (serial, TCP, Bluetooth LE), ELM327 driver, adapter check
crates/caruspex-protocols/  OBD-II, UDS, KWP2000 and KWP1281 (K-Line, byte by byte)
crates/caruspex-net/        BMW ENET (HSFZ), DoIP, SLCAN, GVRET, candleLight, SocketCAN, J2534 PassThru
crates/caruspex-record/     Recordings and replay, custom values (Torque CSV, PID packs), JSON writer
crates/caruspex-analysis/   Health check, drive cycle guide, trip computer, performance timer, battery test
crates/caruspex-demo/       The built-in demo car: an ELM327 with simulated control units
crates/caruspex-local/      The local pipe or socket over which the app lends its connection to caruspex_cli mcp
crates/caruspex-mcp/        The MCP server for AI programs (caruspex_cli mcp)
crates/caruspex-cli/        The command-line tool, with its golden-file tests
app/src/                    The interface: React 19 and TypeScript (pages, shell, state, report, i18n)
app/src-tauri/              The Tauri application: window, commands, updater, command-line options
translations/               Shared translation files for core and interface, 20 languages
data/                       The vehicle catalog as hand-maintained CSV, control unit and PID sources
tools/                      Generators, translation checks, packaging, release and screenshot scripts, ELM327 simulator
docs/                       Screenshots of the README
packaging/                  Windows installer script, Linux desktop file, macOS Info.plist
changelog/                  Release notes per version, German and English
```

The trouble-code database is generated: `tools/gen_dtc.py` expands the regular EOBD code families and the
curated lists in `tools/dtc/` into `crates/caruspex-data/src/generated/*.rs`. Re-run it after changing the data:

```bash
python tools/gen_dtc.py
```

The vehicle catalog works the same way: edit the CSV files in `data/vehicles/`, then run

```bash
python tools/gen_vehicles.py
```

Control unit addresses and PID packs have `tools/gen_ecus.py` and `tools/gen_pids.py`. Translations are described
in [translations/TRANSLATING.md](translations/TRANSLATING.md); after adding a text in the code,
`python tools/i18n_rust.py` lists what still needs translating.

## A note on clearing codes

OBD mode 04 clears the fault memory, the freeze frame and the readiness monitors. Right afterwards the
car will fail an emissions test until it has completed several full drive cycles, and a code whose cause
is still present will come back after a short drive. Clearing is not a repair.

<!-- people -->
## Contributors

Code, data and translations by:

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

Reports from real cars and computers that led to a fix: [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## Safety and liability

Caruspex is a free hobby project and comes without any warranty, as the [MIT licence](LICENSE) says. You use it at your own risk.

- Never operate it while driving. Set it up with the car parked; a passenger can watch the live values.
- Clearing faults, output tests and basic settings make the car do something. Caruspex asks before each of them; do them only with the car parked and secured, and only on vehicles you are allowed to work on.
- Caruspex is not a substitute for a workshop. A fault code names a symptom, not always its cause. Brakes, airbags, steering and everything that matters for safety belong in trained hands.
- Clearing is not a repair. Cleared faults and reset readiness monitors can make an emissions or roadworthiness test fail.
- Caruspex does not change the mileage, the immobiliser, keys, emissions control or a tachograph, and the project does not accept contributions that do. Tampering with odometers, emissions control or tachographs is illegal in many countries.

## Trademarks

Names of vehicle makers, models, adapters, programs and standards (for example Volkswagen, Audi, BMW, Mercedes-Benz, Tesla, OBDLink, ELM327, VCDS or ISTA) are trademarks of their respective owners. They appear only to say which cars, adapters and interfaces Caruspex works with. Caruspex is an independent project and is not affiliated with, endorsed by or sponsored by any vehicle maker, adapter maker or software vendor. The app and this repository use no logos of these companies.

## License and credits

The code is under the MIT licence, see [LICENSE](LICENSE). The libraries in the programs and their licences are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); the app shows them under Settings. Data built into the programs:

- Manufacturer values for about 640 vehicles, converted from [OBDb](https://github.com/OBDb), under CC BY-SA 4.0 like OBDb: kept apart from the code in [data/obdb](data/obdb) with the licence and the list of sources ([ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)).
- CAN signal definitions from [opendbc](https://github.com/commaai/opendbc) (comma.ai) and [model3dbc](https://github.com/joshwardell/model3dbc), MIT licence ([data/opendbc](data/opendbc), [data/tesla](data/tesla)).
- Battery values for the Hyundai Ioniq and Kona, the Kia e-Niro, the Nissan Leaf and the Renault Zoe after OBDb (CC BY-SA 4.0, like these packs), the [Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) and [evDash](https://github.com/nickn17/evDash) (both MIT): [data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md)).
- Engine codes from Wikipedia articles, CC BY-SA 4.0 ([data/engines](data/engines), with article and revision in every row).
- VIN manufacturer codes checked against [NHTSA vPIC](https://vpic.nhtsa.dot.gov) (public domain) and [Wikidata](https://www.wikidata.org) (CC0), model codes and shared codes against counts from the [NHTSA complaints](https://www.nhtsa.gov/nhtsa-datasets-and-apis) (public domain) and the Dutch vehicle register RDW (CC0); the codes that only the [WMI list on Wikibooks](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) has are under CC BY-SA 4.0 and kept apart in [data/wmi](data/wmi). Models named from the VIN come from counts in the open vehicle registers of New Zealand (NZTA Waka Kotahi), Finland (Traficom), Ukraine (Ministry of Internal Affairs) and Spain (DGT), CC BY; frame numbers of cars built for Japan also from the lists of the Japanese transport ministry [MLIT](https://www.mlit.go.jp/jidosha/), edited, Public Data License 1.0.
- Vehicle dimensions from [Wikidata](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl), CC0.
- Chinese, Japanese and Korean names of brands and models from [Wikidata](https://www.wikidata.org), CC0; traditional and simplified characters from the [Unihan database](https://www.unicode.org/reports/tr38/), Unicode License V3.
- Fonts under the SIL Open Font License 1.1: JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)).
<!-- /legal -->
