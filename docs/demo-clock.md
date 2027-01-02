# The demo clock

A tool for people who test Caruspex or build on it. It is not in the released app: the Cargo feature `demo-clock` switches
it on, and the tests have it always.

```bash
cd app && npm run build && cd ..
cargo run --release -p caruspex-app --features demo-clock -- --demo-clock
cargo run --release -p caruspex-cli --features demo-clock -- log --demo-clock --demo-vehicle demo-car
```

Started with `--demo-clock`, the app runs the demo car or a recording on one clock that you can control. Such an instance
offers no real adapters and no network connections.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

The vehicle or recording is chosen with `--demo-vehicle`, `--demo`, `--demo-pack` or `--replay`, or in a startup
configuration file given with `--demo-config`. Whatever is chosen on the **Connect** page, the demo car there is that
one. It stays in memory when you disconnect, so connecting again continues the same run at the current time.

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
| `--demo-record-costs <file>` | write the measured processing times to a file, with real processing, for `--demo-cost-profile` |
| `--demo-log-scheduling` | write the scheduling log of the simulator |
| `--demo-debug-clock-events` | send every event of the clock, to find out why it misbehaves; a lot of data |
| `--replay-pacing realtime\|fast` | the starting playback of a recording |

During recording playback the same panel shows the number of the pass. Real-time playback runs at rate 1, fast playback
as fast as possible, and any other rate can be chosen. The recording does not set the clock: its answers are scheduled
on the run time, and when a pass ends the next one begins.

With `--demo-idle skip` and at the rate `max` run time moves as fast as the computer allows while something is measured
or scripted. Otherwise it stands still, so an app that nobody uses keeps no core busy. The window gets values ten times a
second, however fast run time goes, and asks for the state of the clock five times a second. Events of the clock and of a
script (`<script>.events.jsonl`) come only with `--demo-debug-clock-events` or `"debug_clock_events": true` in the startup
configuration file.

The command line tool runs the same harness scripts with `caruspex_cli log --demo-clock --demo-script <file>` and records costs with `--demo-record-costs <file>`. It has no window and rejects script commands that control the time control panel. If a script command fails, the command line tool stops with an error. A fast forward in the command line tool polls and writes every log line on its way, as in the app; a jump skips the polls in between.

A pause takes effect at once, or when the running check has ended. A fast forward, a jump and a step move a
paused clock, and it is paused again afterwards.
