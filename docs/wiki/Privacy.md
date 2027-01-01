# Privacy

Caruspex works on your device. There is no account, no cloud and no tracking.

## What is stored on your device

| What | When |
|---|---|
| Settings | always |
| Garage: VIN, checks, odometer, scans, trips, your notes | after connecting a car |
| Calibration data: readings of the sensors you chose, without date, place and VIN | only if you switch it on for a car |
| Recordings, CSV files, reports | only when you save them |
| Log file | only if you switch it on |
| Crash and problem reports | only after a crash or when you make one |

**Open storage location** in the settings shows the folder, **Delete all data** empties it.

## What goes over the internet

- **The update check**, only after you said yes. It asks GitHub for the newest version. As with every website, GitHub sees your
  IP address. Nothing about you or the car is sent.
- From version 0.42 on there is one more request, and only if you pick a country for the fuel price in the trip computer. Caruspex then loads, at most once a day, a small file with the average prices of all countries from its website, which runs on GitHub. The country you picked is not sent. GitHub sees your IP address and the version of Caruspex.
- **A problem report or the file of a whole check**, only when you press **Send anonymously** or **Send the file**. It goes
  to my server in Germany and is deleted there after 30 days at the latest; a copy for fixing the fault after 180 days at the
  latest. The server sees your IP address and does not store it.
- **Nothing else by itself.** Buttons such as *Report on GitHub* only open your browser.
- **What was it in the end?** stays on your device. If you press **Share**, you see the text first. Then you send it
  anonymously to my server, or open GitHub or your mail program; those two ways are not anonymous. There is no VIN in it.
- **[AI programs](AI-programs.md)**, only if you set one up: Caruspex hands its answers to that program, and most programs send
  them on to the maker of the AI. The VIN in them is shortened.
- Adapters with Wi-Fi and network cables stay in your local network.
- From version 0.42 on, the iPhone version from TestFlight also asks before it looks for updates. Apple's rules apply to TestFlight.

## Before you pass something on

| File | Contains |
|---|---|
| Test report | no VIN and no number plate |
| Problem report | the first ten characters of the VIN (maker, model, year), the pages and buttons you used, no serial numbers, no addresses |
| Shared recording | the VIN without its last digits, no time of day |
| Diagnostic report, garage backup, log file | **the full VIN** |

The complete privacy page is on the [website](https://senseiissei.github.io/Caruspex/en/privacy.html).
