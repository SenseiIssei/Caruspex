# Demo car

The demo car is built into Caruspex. It is a simulated adapter with a simulated car behind it, so every page can be tried
without a car, an adapter or the internet.

## Starting it

- In the app: **Connect**, then **Demo car**.
- From a terminal: `caruspex --demo`, or with the command line tool `caruspex_cli read --demo`.

## What it simulates

- A modern petrol car on CAN that starts, warms up at idle and then repeats a drive: accelerate, cruise, brake, stand.
- An engine and a gearbox control unit with stored and pending faults, freeze frame, readiness and component tests.
- ABS, airbag, instrument cluster and climate control, which only answer over UDS, as in a real car.
- Clearing: the faults go away and the readiness monitors start from zero, just like in reality.
- A truck with five control units on SAE J1939.
- For the KKL and BMW pages there are simulated cars in the port list: an Audi A2, a BMW E46 and a BMW E60.

The car is made up. Its faults and values say nothing about any real model.

## For developers

| Switch | What it does |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` or `obdlink-ex` | the demo adapter answers like an OBDLink with its extra networks |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | pulls the cable after that time, to see what a lost connection looks like |

A real session can be played back in the same way, see [recordings](Reports-and-recordings.md#recordings).

## The demo clock

Started with `--demo-clock`, the app runs the demo car or a recording on one clock that you can control. Without the
option the app works as before. Such an instance offers no real adapters and no network connections.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

The vehicle or recording is chosen with `--demo-vehicle`, `--demo`, `--demo-pack` or `--replay`, or in a startup
configuration file given with `--demo-config`. Only that one is offered on the **Connect** page. It stays in memory
when you disconnect, so connecting again continues the same run at the current time.

The title bar shows the run time. It opens the time control panel, which pauses the clock while it is open. The panel
shows the preset and the timing settings and offers:

- the rate: a number field, the buttons 0.25, 0.5, 1, 2 and 10, and **As fast as possible**;
- **Pause** and **Resume**;
- fast forward by a number of seconds or to a run time, which runs every event on the way;
- jump by a number of seconds, which moves ahead without running the events in between and distorts the simulation.

| Option | What it does |
|---|---|
| `--demo-rate <r>` or `--demo-rate max` | the starting rate, or as fast as possible |
| `--demo-preset <name>` | one of `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | how the simulator timestamps its answers |
| `--demo-app-processing real\|encoded\|zero` | measured, fixed or no time for processing in the app |
| `--demo-idle paced\|skip` | wait out idle time, or move straight to the next event |
| `--demo-start-date <date>` | the calendar date of run time 0 |
| `--demo-script <file>` | run harness commands at given run times |
| `--demo-record-costs <file>` | write the measured processing times to a file, with real processing |
| `--demo-log-scheduling` | write the scheduling log of the simulator |
| `--demo-debug-clock-events` | only for debugging the app's clock: send every clock event. Very noisy and generates a lot of data; off by default |
| `--replay-pacing realtime\|fast` | the starting playback of a recording |

The command line tool runs the same harness scripts with `caruspex_cli log --demo-clock --demo-script <file>` and records costs with `--demo-record-costs <file>`. It has no window and rejects script commands that control the time control panel. If a script command fails, the command line tool stops with an error.

Normally the app sends no `demo_clock` events. The interface reads the current state of the clock five times a
second. Use `--demo-debug-clock-events`, or `"debug_clock_events": true` in the startup configuration file of
`--demo-config`, only to find out why the clock misbehaves. This debugging mode is very noisy and generates a lot
of data. It is off by default. The command line tool accepts the same configuration field, but writes no clock
events.

During recording playback the same panel shows the number of the pass. Real-time playback runs at rate 1, fast playback
as fast as possible, and any other rate can be chosen. The recording does not set the clock: its answers are scheduled
on the run time, and when a pass ends the next one begins.

## Vehicle packs

Instead of the built-in car the demo can load a vehicle pack. That is a JSON file that describes a car: protocol, control
units, values, VIN and faults. It is meant for people who test Caruspex or build on it.

On the **Connect** page choose the demo car, then the pack in the list below it. The field **Seed** takes a number or `random`.
The same seed repeats a run.

| Built-in pack | What it is |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, no VIN, fuel level only from the maker's own request |
| `j1850-vpw` | J1850 VPW with VIN and fuel level |
| `iso9141-no-vin` | ISO 9141-2, no VIN, only a few values |
| `can29-two-units` | CAN with 29 bits, two units answer the same request |
| `kwp-fast` | KWP2000 with fast init |
| `multi-ecu-legacy` | J1850 VPW, the answers of two units collide |
| `refuel-and-disconnect` | the tank is filled and the connection breaks off, at a fixed time |
| `intermittent-faults` | faults and silence that come by chance |
| `wrong-fuel-sender` | CAN, a fuel sender that reads 75 % at a true level of 50 %, with slosh, and the fuel rate at 015E |

### Starting a pack without the page

| Command line | App | What it does |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | loads a built-in pack or a file |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | sets the seed |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | repairs small mistakes in the pack and lists them |

### A pack from your own recording

`caruspex_cli pack-from-recording <recording> -o <pack.json>` turns a [recording](Reports-and-recordings.md#recordings) into a
pack that answers like the recorded car.

- The VIN, serial numbers, workshop codes and addresses are replaced by made-up ones. With `--include-vin` they stay.
- The summary shows every replaced value next to the original. Keep it to yourself.
- An existing file is only replaced with `--force`. The recording is never changed.

### Writing a pack

- **Values** can be fixed, follow the built-in drive, or be a ramp, a curve, steps, a sequence or noise. A `sequence` moves on
  each time it is read; with `repeat` false it stays at its last value.
- **Events** come at a fixed time (`at_s`), after a number of requests (`at_request`) or by chance (`chance_per_request`,
  `rate_per_minute`, limited by `cooldown_s`, `max_times`, `after_s` and `before_s`). They break the connection, silence a
  unit or change its faults.
- **Collisions**: `collision` makes an answer arrive as `data_error`, `garbled` or `duplicate`.
- **After a break** caused by an event, connecting again goes on with the same run. If you disconnect yourself or choose another
  pack or seed, it starts again.
- **Repeating a run**: events that go by time can hit another request on a slower computer.
- **Limits**: a file has at most 1 MB. Unknown fields, values that refer to each other in a circle and chains of more than 16
  values are refused. Every mistake is named with its place, for example `signals.fuel.then[1].clamp`.
