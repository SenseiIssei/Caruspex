# Reports and recordings

## Diagnostic report

The report puts vehicle, health check, faults, readiness, freeze frame and component tests on paper, for you or the workshop.

- In the app: from the garage while the car is connected, or at the end of a check. On a computer it is a PDF, on a phone an
  HTML page that every browser can show and print.
- From a terminal: `caruspex_cli report --port COM5 report.pdf`
- A QR code can hand a short version to another phone.

The report contains the VIN, because a workshop needs it. Look at it before you pass it on.

## Test report

**Read everything** on the start page ends with **Make a test report**. It is meant for the project and leaves out the VIN
and the number plate. You see the text first and decide whether to copy, save, mail or post it.

## Recordings

A recording contains every command and every answer of a session. It helps to find a fault in Caruspex without your car.

1. Open the log at the bottom and press **Record**.
2. Do what you want to record, then **Stop recording**.
3. **Share recording** makes a copy for others and shows what stays in it.

| Removed from the copy | Stays in it |
|---|---|
| the last digits of the VIN, port and address of the adapter, the time of day | requests and answers, adapter type, protocol, date |

A recording can be played back on the **Connect** page or with `--replay <file>`, in the app and on the command line.

## Values as CSV

**Live values** saves CSV files, and so does `caruspex_cli log`. **Compare drives** reads both.
