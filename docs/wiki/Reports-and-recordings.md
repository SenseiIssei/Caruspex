# Reports and recordings

## Diagnostic report

The report puts vehicle, health check, faults, readiness, freeze frame and component tests on paper, for you or the workshop.

- In the app: from the garage while the car is connected, or at the end of a check. On a computer it is a PDF, on a phone an
  HTML page that every browser can show and print.
- From a terminal: `caruspex_cli report --port COM5 report.pdf`
- **Share report** hands a short version to another phone, as a QR code or as text to copy. Of the VIN it shows only maker,
  model and year.

The report itself contains the whole VIN, because a workshop needs it. Look at it before you pass it on.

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
| the last digits of the VIN, port and address of the adapter, the time of day, serial numbers and workshop codes | requests and answers, adapter type, protocol, date |

A recording can be played back on the **Connect** page or with `--replay <file>`, in the app and on the command line.

## The log

The log shows what Caruspex and the car say to each other. VIN, serial numbers and addresses are hidden there, so a
screenshot does not give them away. **Copy** takes the whole text along, for example for a question on GitHub, and leaves out
the name of the adapter too. Of the VIN at most maker, model and year stay.

A log file, which you can switch on in the [settings](Settings.md), holds everything. Do not post it.

## Values as CSV

**Live values** saves CSV files, and so does `caruspex_cli log`. **Compare drives** reads both.
