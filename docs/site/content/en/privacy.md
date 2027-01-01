# Privacy

Caruspex works on your computer. It has no account, no cloud and no tracking.

## What is stored

Everything stays on your computer:

| What | When | Where |
|---|---|---|
| Settings | always | the settings folder of your system (the button **Open storage location** in the settings shows it) |
| Garage: VIN, car, checks, odometer readings, the last ten scans of all control units (part numbers, software versions, fault codes), the last twenty results of the component tests (mode 06), the last working connection, what tells cars without a VIN apart (serial number and software of the control units), adapters you tied to a car | after connecting a car | next to the settings, in the Caruspex data folder |
| What Caruspex has written to a car (so far only the demo car): time, VIN, part number of the control unit, old and new value, fault codes before and after | only when you have something written | the `writes` folder next to the garage |
| Recordings and CSV files | only when you start them | where you save them |
| The last minutes of live values, at most ten | while you measure live values | only in memory, until the next car is connected or Caruspex is closed |
| Calendar file with the service dates: name of the car, services with their notes, without the VIN | only when you save it | where you save it |
| Log file | only if you switch it on in the settings | the path you choose |
| Crash reports | only if Caruspex crashes | the `crash-reports` folder next to the garage |
| Problem reports | only when you report one that has to wait for the internet, and the numbers of the reports you sent | the `problem-reports` folder next to the garage |
| Your own live values | only when you import a list | `custom_pids.csv`, `kept_values.json`, next to the settings |
| Test reports of the KKL first test | only when you save one | the `test-reports` folder in the settings folder; the VIN and the immobiliser number are shortened unless you tick the box |
| Calibration data of a sensor | only when you add a curve in the garage | the `calibration` folder next to `garage.json`, without date, position or VIN |

You can delete any of these files at any time. On a phone, the backup of the system (Google, iCloud) can contain a copy.

## What is sent

On every installation, also after updating from an older version, Caruspex asks once whether it should look for updates. Only after a yes does it ask GitHub whether there is a newer version, at start and every six hours while it runs. Nothing about you or the car is sent with it. Without a yes no request goes to GitHub. You can change this any time in the settings under **Window and language**. Apart from that Caruspex goes online only when you send a problem report or the file of a whole check (see below). Talking to a Wi-Fi adapter, an ENET cable or a DoIP car stays in your local network.

From version 0.42 on there is one more request, and only if you pick a country for the fuel price in the trip computer. Caruspex then loads, at most once a day, a small file with the average prices of all countries from its website, which runs on GitHub. The country you picked is not sent. GitHub sees your IP address and the version of Caruspex.

Only the release builds published on GitHub look for updates; a copy you build yourself never does. When Caruspex looks for an update or downloads one, GitHub sees, like with any download, your computer's IP address and the version of Caruspex; Caruspex itself sends and stores nothing else, and nobody else, the project included, sees it. GitHub's privacy statement applies to that. Updates are downloaded only from the releases of the Caruspex repository. Buttons such as **Report on GitHub** only open your browser; what you post there is up to you. Installed from F-Droid, Caruspex does not ask and never looks for updates: F-Droid brings them.

## iPhone and iPad

Caruspex asks for Bluetooth to reach a Bluetooth LE adapter, and for the local network to reach a Wi-Fi adapter. It never asks for your location. From version 0.42 on, the version from TestFlight asks once whether it may look for new versions on GitHub, as described above. Otherwise the app goes online only when you send a problem report or the file of a whole check; new versions come through Apple. If you install a test version through TestFlight, Apple passes crash reports, usage figures and the feedback you send on to the project. Apple's privacy policy applies to that.

## Android

Up to Android 11 the system lets an app find Bluetooth LE adapters only with the location permission. Caruspex asks for it for that reason alone and never reads your location. From Android 12 on it asks for the Bluetooth permission instead, marked as never used for location. If a classic Bluetooth adapter refuses the connection, Caruspex looks whether the app Torque is installed, because it may hold the adapter. This only serves a hint on the screen.

## Problem reports only on request

If something does not work or Caruspex crashes, **Report a problem** makes a report on your computer: version, system, language, the open page, the error, the kind of adapter and whether it is connected, how many control units and codes were found, the protocol, make, model and year of the car, and the last requests to the car with their answers. It also says which pages you opened, which buttons you pressed and what the program was doing, with times, but never what you typed. Cut out are the last seven characters of the VIN, serial numbers, the immobiliser number, addresses, the name of the adapter, your garage notes and your home folder. **What is sent?** shows the exact text. You can copy it, save it or report it on GitHub, where it is public. On Android, the iPhone and the Mac it also says whether Caruspex may use Bluetooth. For a Bluetooth LE device it also lists the technical numbers of its services, without its name and address. You can send it by mail as well; the project then sees your mail address. On GitHub the name of your account stands next to it.

**Check the whole car** reads everything once and writes down every request to the adapter and the car with its answer and time, also when the log is switched off. Out of that Caruspex makes one file: this log and a report as above, with the fault codes. The same data is cut out of it. The window shows what is in it, and it goes nowhere unless you press **Send the file** or save it and pass it on yourself. The uncleaned log is deleted as soon as the file is made, and the file when you close the window. On your device only what you saved stays.

**Send anonymously** and **Send the file** send the report or the file to the project's server, and only when you press them. The server is run by the developer of Caruspex (SenseiIssei, dev@senseiissei.dev) and stands at IONOS SE in Germany. Reports and files stay there for at most 30 days and are then deleted. To fix a fault, a copy can come onto the project's computer; it is deleted after 180 days at the latest. The transfer is encrypted. During it the server sees your IP address, keeps it in memory for a few minutes as a protection against floods of requests, and writes it down nowhere. If sending does not work at the moment, a report waits on your device for at most 30 days and goes out as soon as it works again; until then you can delete it in the settings under **My reports**. A file does not wait. Your mail address is in the report only if you enter it yourself because you want an answer; the report is then no longer anonymous.

After a repair Caruspex asks what it was. The answer stays on your device. If you press **Share**, the window shows the text before anything goes out: the fault code, the kind of car, the part and the sentence you wrote. You can send it anonymously to the server named above, or open GitHub in your browser or a mail; nothing is sent by itself.

## Who is responsible, and your rights

Responsible for the data that reach the project is:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex is a hobby project of a private person, not a company.

**Legal basis:** I process reports and files with your consent (Art. 6(1)(a) GDPR), which you give by pressing the button. That the server keeps the IP address in memory for a short time is based on the legitimate interest in protecting it against a flood of requests (Art. 6(1)(f) GDPR). You do not have to send anything; Caruspex works without it too.

**Your rights:** You can ask for access to your data, have them corrected, deleted or restricted, receive them in a common format and object to the processing. You can withdraw your consent at any time for the future. To do so, write to the address above and give the number of your report. Without the number an anonymous report cannot be matched to anybody.

**Complaint:** You can lodge a complaint with a data protection supervisory authority, for example the one where you live.

## AI programs (MCP server)

From version 0.33 on, the command-line tool `caruspex_cli` can serve AI programs such as Claude Desktop as an MCP server. It runs only when you enter it there yourself. Caruspex still sends nothing to the internet for this, but it hands its answers to the AI program, and most of these pass them on to the maker of the AI.

These answers contain fault codes, live values, make, model and year of the car, part numbers and a shortened VIN. The full VIN and serial numbers are only in them if you start the server with `--full-ids`. The garage is never read. What the maker of the AI does with the answers is in its own privacy policy.

The app can lend its connection to this server, but only if you switch on **AI reads along** in the settings, and only until you close Caruspex. The same answers then go to the AI, always with a shortened VIN, even with `--full-ids`. A sign in the title bar shows that it is on and what is being read. The last 20 requests are kept in memory only.

## Sharing recordings without personal data

Recordings of real cars help to make Caruspex better for more cars. **Share recording** prepares a copy and shows you exactly what stays and what goes:

- **Removed**: the last digits of the VIN (everywhere in the file), the port name and the Bluetooth or network address of the adapter, the time of day, serial numbers and workshop codes, the numbers of the immobiliser and the adapter.
- **Never in a recording**: your location and user data.
- **Stays**: the requests and answers, the adapter type, the protocol and the date. Where a maker keeps a serial number in a place of its own, it can still be in an answer.

The file stays on your computer until you save it and attach it to a GitHub issue yourself. Nothing is uploaded automatically.

## The test programme

The [test report form](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) asks for the car, year, engine and adapter. It asks for a shortened VIN only; never post the full VIN, your number plate or your name.

## Caruspex Web

Caruspex Web runs entirely in the browser. The page loads only its own files from GitHub Pages; like any website, GitHub sees the IP address. The adapter talks only to the open tab, the fault codes are sent nowhere, and nothing is kept after the visit: no account, no cookies, no counting. The page's security policy blocks connections to any other address. Fault codes are cleared only after you confirm.
