# Demo car

The demo car is built into Caruspex. It is a simulated adapter with a simulated car behind it, so every page can be tried
without a car, an adapter or the internet.

## Starting it

- In the app: **Connect**, then **Demo car**.
- From a terminal: `caruspex --demo`, or with the command line tool `caruspex_cli read --demo`.

## What it simulates

- A modern petrol car on CAN that starts cold and drives a round of about 17 km in 17 minutes: side street, town, country
  road, motorway, traffic jam, home. There it is parked for a moment, starts again and drives the same round warm.
- Values that fit each other: engine speed follows gear and road speed, fuel follows air mass and fuel trims, coolant and oil
  warm up as slowly as in a real car, and the voltage drops while the starter turns.
- For the battery test the engine is switched off and started again, so step 2 shows the dip at once.
- An engine and a gearbox control unit with stored and pending faults, freeze frame, readiness and component tests.
- ABS, airbag, instrument cluster and climate control, which only answer over UDS, as in a real car.
- Clearing: the faults go away and the readiness monitors start from zero, just like in reality.
- A truck with five control units on SAE J1939 that pulls away, cruises at 80 km/h over gentle hills, brakes and stands.
- For the KKL and BMW pages there are simulated cars in the port list: an Audi A2, a BMW E46 and a BMW E60.

The car is made up. Its faults and values say nothing about any real model.

## For developers

| Switch | What it does |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` or `obdlink-ex` | the demo adapter answers like an OBDLink with its extra networks |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | pulls the cable after that time, to see what a lost connection looks like |

A real session can be played back in the same way, see [recordings](Reports-and-recordings.md#recordings).

## Vehicle packs

The demo always runs a vehicle pack: `demo-car` for the demo car and `demo-truck` for the demo truck, unless another pack is chosen. A pack is a JSON file that describes a car: protocol, control
units, values, VIN and faults. It is meant for people who test Caruspex or build on it.

On the **Connect** page choose the demo car, then the pack in the list below it. The field **Seed** takes a number or `random`.
The same seed repeats a run.

| Built-in pack | What it is |
|---|---|
| `demo-car` | the built-in demo car as a pack, with its test variants and the writable service unit |
| `demo-car-healthy` | the demo car without any fault |
| `demo-car-vacuum-leak` | P0171: the fuel trims are high at idle and nearly normal on the motorway |
| `demo-car-misfire` | P0303: rough idle, misfire counts on cylinder 3 |
| `demo-car-worn-catalyst` | P0420: the sensor behind the catalyst swings along with the one in front |
| `demo-car-weak-battery` | P0562: the voltage drops far below normal while the starter turns |
| `demo-car-stuck-thermostat` | P0128: the coolant does not get properly warm |
| `demo-truck` | the built-in demo truck (SAE J1939) as a pack, with its odometer and tool-on-F9 variants |
| `j1850-pwm-no-vin` | J1850 PWM, no VIN, fuel level only from the maker's own request |
| `j1850-vpw` | J1850 VPW with VIN and fuel level |
| `iso9141-no-vin` | ISO 9141-2, no VIN, only a few values |
| `can29-two-units` | CAN with 29 bits, two units answer the same request |
| `kwp-fast` | KWP2000 with fast init |
| `multi-ecu-legacy` | J1850 VPW, the speed answers of two units collide, the gearbox has a fault code |
| `refuel-and-disconnect` | the tank is filled and the connection breaks off, at a fixed time |
| `intermittent-faults` | faults and silence that come by chance |
| `wrong-fuel-sender` | CAN, a fuel sender that reads 75 % at a true level of 50 %, with slosh, and the fuel rate at 015E |
| `random-drive-car` | CAN, a car whose driving route and physics are random and written as formulas |
| `tank-sim-random-van` | J1850 PWM, a van whose tank and refuelling are random, with realistic noise; fuel level only from 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, the same van with low noise: the `low_noise` variant of `tank-sim-random-van` |

### Starting a pack without the page

| Command line | App | What it does |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | loads a built-in pack or a file |
| `--demo-variant <name>` | | applies a named variant of the pack (repeatable) |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | sets the seed |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | repairs small mistakes in the pack and lists them |

### A pack from your own recording

`caruspex_cli pack-from-recording <recording> -o <pack.json>` turns a [recording](Reports-and-recordings.md#recordings) into a
pack that answers like the recorded car.

- The VIN, serial numbers, workshop codes and addresses are replaced by made-up ones. With `--include-vin` they stay.
- The summary shows every replaced value next to the original. Keep it to yourself.
- An existing file is only replaced with `--force`. The recording is never changed.

### Writing a pack

- **Values** can be fixed, follow the built-in car or truck drive (`builtin`, including `phase`, `run_time`, `gear`, `gear_ratio`,
  fuel trims, O2 sensors, torque, `time`, and `truck.*` fields), or be a ramp, a curve, steps, a sequence, noise, conditional (`if`), arithmetic (`math`), or J1939 fault state (`j1939_dm`). A `sequence` moves on
  each time it is read; with `repeat` false it stays at its last value. `battery_volts` accepts either a fixed number or
  `{ "signal": "<name>", "offset": <number> }` so `ATRV` follows cranking and charging.
- **What is wrong with the car (`condition`)**: a list of `vacuum_leak`, `misfire`, `worn_catalyst`, `weak_battery` and
  `stuck_thermostat`. The built-in car values follow it. It sets no fault codes, those stand under `diagnostics`.
- **SAE J1939 (`j1939`)**: a pack speaking protocol `A` can define `bitrate_kbit` (250 or 500), `nodes` (address, 64-bit
  hex `identity`, per-PGN `pgns` replies, and `dm` active/previous faults), periodic `broadcasts` (`node`, `pgn`,
  `period_ms`, `priority`, optional `phase_ms` and `reply`), and competing `tools` (address claims). Supports `ATMA`,
  global/direct Request PGN, BAM and RTS/CTS multi-packet transport, and DM11/DM3 clears.
- **Named buses (`buses`)**: a pack can define named buses (`high`, `medium`, `single`, ...) with `protocol`, `stp` preset
  numbers, `response_ms`, and `frame_ms`. Each unit can name its `bus`, and only units on the bus selected with `STP` answer.
- **Per-unit UDS (`uds`) and extended addressing (`extended_address`)**: each unit can define UDS `sessions` (with `s3_seconds`,
  `p2_ms`, `p2_star_10ms`, and optional `refuse_sessions`), `dids` (with optional `session` gating, `text` shorthand, or any reply),
  `faults` or `faults_from_diagnostics` for `19 02` / `14 FF FF FF`, and `pending_first` delays for `7F <sid> 78` replies.
  A unit with `uds` and no `mode01` supported values, `mode09` or `diagnostics` answers unknown physical requests with `7F <service> 11` (service not supported).
  `writes` lists writable DIDs (`bytes`, and `initial` as hex) that answer `22` and can be written with `2E`.
  Units with `extended_address` (`target`, `tester`, optional `pad`) answer raw `ATCAF0` extended ISO-TP frames including
  multi-frame flow control.
- **Named variants (`variants`)**: a pack can declare named variants that apply `remove_units`, `refuse_sessions`, `signals`
  overrides, `j1939_tools`, a `name`, a `condition`, `diagnostics` (by unit, replaces the parts it names) or `clear_faults`
  (units that start without fault codes) when selected (via `VehiclePack::with_variant` or `DemoOptions::variants`). A pack that defines
  the variants `no_gearbox`, `refuse_extended`, or `odometer_mismatch` also applies them when `transmission_ecu` is false,
  `refuse_extended_session` is true, or `truck_odometer_mismatch` is true.
- **Service hook (`service_hook`)**: physical requests to a unit with `service_hook: true` are answered by the
  `DemoService` in `DemoOptions::service`, the writable test unit of the built-in car. The same handle's engine-off and
  fixed-voltage switches apply to the pack's built-in car signals and `battery_volts`.
- **Per-unit diagnostics (`diagnostics`)**: each unit can define a diagnostic lifecycle over a chosen `clock` signal:
  `faults` (pre-clear state, post-clear pending/stored return times, `permanent`), `readiness` (supported mask, pre-clear incomplete
  mask, per-monitor completion times, `never_complete`, generating `[0101]` and `[0141]`), `freeze_frames` (Mode 02 snapshots
  reusing the unit's Mode 01 encodings with optional signal overrides), and `mode06` monitor records tied to readiness. Clear-relative
  counters (`time_since_clear`, `time_mil_on`, `distance_since_clear`, `distance_mil_on`, `fuel_since_clear`,
  `warmups_since_clear`, `misfire_current`, `misfire_average`) are readable through `{ "diag": { "unit": "...", "metric": "..." } }` signals.
- **Per-unit Mode 09 (`mode09`)**: each unit can define a `mode09` map from hex info type (such as `02`, `04`, `06`, `08`, `0A`, `17`)
  to an object with an optional `count` byte plus either `text` (with optional `pad` byte width and `pad_byte`) or any standard
  reply (`bytes`, `fields`, `signal` + `encode`, `sequence`). Support masks (`0900`, `0920`, ...) are generated automatically.
- **Reply layouts (`fields`)**: a reply can pack a list of fields (signal, `const`, literal hex `bytes`, or `text` with optional
  `bytes` width and `pad`). Numeric fields take `bits` (1 to 32) or `bytes` (1 to 4), optional `scale` and `offset`
  (`raw = (value - offset) / scale`), `signed`, `endian` (`big` or `little`), and `round` (`nearest`, `floor`, `ceil`, `trunc`).
- **Formula signals, `step_s` and `curves`**: a signal written as `{ "formula": "..." }` uses the equation language
  (`docs/equations.md`) with pack-only `RANDOM`, `POISSON`, `BINOMIAL`, `GAMMA`, `KEEP`, `SMOOTHNOISE` and `FEEDBACK`, and advances once per fixed
  simulation step (`step_s`, default `0.1` s, from `0.01` to `1` s) so its result does not depend on polling rate.
  Top-level `curves` defines named linear or step curves for `INTERP` and `RANDOM(curve='name')`. A formula signal that
  gives the invalid marker (`-` or `#`) answers `NO DATA`.
- **Events** come at a fixed time (`at_s`), after a number of requests (`at_request`) or by chance (`chance_per_request`,
  `rate_per_minute`, limited by `cooldown_s`, `max_times`, `after_s` and `before_s`). They break the connection, silence a
  unit or change its faults. An optional `"when": "<formula>"` skips the occurrence when the formula evaluates to 0 or
  invalid without consuming `max_times` or `cooldown_s`. `at_s`, `disconnect.seconds`, `silence.seconds`, `delay.ms` and
  `set_signal.value` also accept a formula string instead of a fixed number:

  ```json
  {
    "step_s": 0.1,
    "curves": {
      "dropout_kind": { "points": [[0, 0], [0.8, 1], [0.95, 2]], "interp": "step" }
    },
    "signals": {
      "rpm_base": { "builtin": "rpm" },
      "rpm_noisy": { "formula": "val{rpm_base} + 15 * SMOOTHNOISE(RANDOM('normal':limits=-2~2):1.5)" },
      "drift": { "formula": "FEEDBACK(val{drift}:0) + 0.05 * RANDOM('normal')" }
    },
    "events": [
      {
        "rate_per_minute": 6,
        "when": "val{rpm_base} > 1000",
        "disconnect": { "seconds": "1 + 3 * RANDOM()" }
      }
    ]
  }
  ```
- **Collisions**: `collision` makes an answer arrive as `data_error`, `garbled` or `duplicate`.
- **After a break** caused by an event, connecting again goes on with the same run. If you disconnect yourself or choose another
  pack or seed, it starts again.
- **Repeating a run**: events that go by time can hit another request on a slower computer.
- **Notes (`note`)**: every object in a pack can have a string `"note"`, a comment for people who read the pack. It is not stored, changes nothing while the pack runs, is not shown in the app and is not translated. Other unknown fields are still reported.
- By convention, intermediate signals that are not part of what the car reports are named `tmp_<part>_...`, where `<part>` names the part of the pack they belong to, such as `tmp_trip_`, `tmp_tank_` or `tmp_noise_`, and the signals of each part stand together in the file. An intermediate signal that only one formula reads is folded into that formula when the pack loads.
- In `random-drive-car`, `starts` (engine starts so far) and `litres_used` (fuel used since the start of the run) are there for looking at while testing; nothing in the pack reads them.
- **Limits**: a file has at most 1 MB. Unknown fields, values that refer to each other in a circle and chains of more than 16
  values are refused, and so are values that need more than 4096 evaluations and J1939 broadcasts that do not fit on the bus. Every mistake is named with its place, for example `signals.fuel.then[1].clamp`.
