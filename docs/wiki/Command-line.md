# Command line

`caruspex_cli` does without a window what the app does with one: for scripts, servers and people who like a terminal. It
comes with the Windows installer and as an archive of its own for Windows, Linux and macOS.

## First examples

```bash
# Without a car
caruspex_cli read --demo

# Find the port, then read faults and readiness
caruspex_cli ports
caruspex_cli read --port COM5

# A Wi-Fi adapter, and a BMW with a network cable
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# A report as PDF, in German
caruspex_cli report --port COM5 --lang de report.pdf
```

On Linux a port is called `/dev/ttyUSB0`, on macOS `/dev/cu.usbserial-...`.

## More examples

```bash
# Live values as CSV: engine speed, road speed and coolant, twice a second for a minute
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# For other programs
caruspex_cli read --port COM5 --json

# Test a KKL cable without the car, then scan an older Volkswagen
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# The same K-line through an OBDLink instead of a KKL cable
caruspex_cli kline --port COM3 --baud 115200 --scan

# Maker values for a model
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Record a session and play it back later
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Turn a recording into a car for the demo
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# A problem report, or the text of an issue with one
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# A truck
caruspex_cli j1939 --port COM5
```

## Every command and option

This is the output of `caruspex_cli help`:

```text
{{cli-usage}}
```

## Good to know

- `clear`, and `j1939 --clear`, clear the fault memory only after you answer `y`. `--yes` skips the question, for scripts. Read
  [what clearing does](Faults-and-what-to-do.md#clearing-faults) first. All other commands only read; with
  `mcp` clearing has to be allowed first.
- `caruspex_cli mcp` is meant for [AI programs](AI-programs.md). In a terminal it only waits.
- `ecus --json` gives `null` with a reason for `status` and `misfires` when they could not be read.
- `-v` hides the VIN, serial numbers and addresses, so you can post its lines. With `--include-vin` it shows everything.
- `log` never overwrites an existing file.
- With `--json` or CSV on the standard output, the lines of `-v` go to the error output.
- `--did` needs `--ids`, and `--groups` needs `--address`.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | everything worked |
| 1 | wrong command or option, or the file for `log` exists already |
| 2 | the port or the connection could not be opened |
| 3 | the adapter or the control unit does not answer, or a scan could not ask every unit |
| 4 | the car gave no answer to this question |
| 5 | `log` ended because the connection was lost, or the report could not be written |

## Options of the app

The app itself has options too. `caruspex --help` lists them.

| Option | What it does |
|---|---|
| `--demo` | connect to the demo car |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | connect at the start |
| `--replay <file.jsonl>` | play back a recording |
| `--report <file>` | write a report after connecting, then quit |
| `--page <name>` | open this page, for example `faults` or `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | only for this run |
| `--shot <file.png>`, `--size <WxH>` | save a picture of the window, then quit |
