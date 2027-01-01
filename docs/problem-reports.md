# Problem reports

"Report a problem" makes a report that says nothing about the person, and sends it on a press. This page is for whoever
changes it, reads the reports or switches the sending off.

## How it works

| Part | Where |
|---|---|
| What a report holds, and the only place that cleans it | `crates/caruspex-record/src/report.rs` |
| What happened last, in a small ring in memory | `Trace` there (`report/trace.rs`), filled in `app/src-tauri/src/problem.rs` |
| Pages, buttons and what "read everything" waits for | `app/src/state/steps.ts` |
| Making, sending and listing reports | `app/src-tauri/src/problem.rs` |
| What waits for the internet, and the numbers of sent reports | `app/src-tauri/src/problem/queue.rs` |
| The request itself | `app/src-tauri/src/problem/send.rs`, on iOS `url_session.rs` |
| The system, its version and the Bluetooth permission | `app/src-tauri/src/problem/device.rs` |
| When to ask, and when to stay quiet | `app/src/state/problem.ts` |
| The window, loaded when it opens | `app/src/shell/ProblemDialog.tsx` |
| The issue and the mail | `app/src/lib/reportText.ts`, `app/src/lib/issue.ts`, opened by `app/src/shell/sendReport.ts` |

Rules that must stay true:

- What the window shows is what is sent, byte for byte. `problem_send` takes only the text of the last draft.
- A report is cleaned before it is stored anywhere, not only before it is sent.
- Nothing is sent without a press, one for each report. The backend still knows a yes for all later reports
  (`auto_report`), from the time before there was a receiver. The interface has no switch for it and never sends that way,
  whatever an old settings file says (`problem.test.ts`). Before that comes back, the privacy page, the entries in the
  stores and the documents in `docs/cra` have to say so.
- No question while driving, once per problem and run, never for the demo car or a replay.
- At most 10 reports wait, 60 KB each, for at most 30 days. They go out later without another press, and
  can be deleted under "My reports" until then.
- About the device a report says the system with its version and whether Bluetooth is allowed (`problem/device.rs`), and
  no name, model or number.
- About a Bluetooth LE device it says the numbers of its services (`services`), so that an adapter with an unknown name
  can be recognised later. No name and no address, also where a service number contains the address
  (`describe_services` in `crates/caruspex-link/src/ble_gatt.rs`).
- About the last search a report says numbers only (`found`: "0 of 17 control units; 3 codes"), and of a K-line cable
  the chip, never the name of the port.
- Every event that ends a search says why nothing answered (`error` or `note`), and the report takes that text
  (issue 356).
- The question what the user was doing is optional: an example and three sentences to tap make it easy. A press waits
  for a sentence only when the report says nothing by itself (`saysNothing` in `problem.ts`): no error, no adapter, no
  search, no exchanges. What is written there comes out of the cleaned report, on GitHub and in a mail too.
- Only HTTPS to the address in the program, no redirects, no identification of the device or installation.
- The answer of the server is foreign input: only a number in the fixed format is taken from it.
- A server that is full or away is no lost report: it stays in the queue, and the window says "later" and not
  "no internet".
- What each way shows stands in the window: on GitHub the name of the account, in a mail the address of the sender.
  Neither is anonymous, and the window never says so.
- A report never arrives cut off without a word. GitHub takes about 8000 characters in an address and Windows about 2000
  for a new mail. A longer report goes along packed (`pack_report`: deflate and base64url, one word that begins with
  `caruspex-report:1:`), with a readable summary and the last lines before it. If even that is too long, it is copied,
  and the issue or the mail has a place to paste it (`app/src/lib/reportText.ts`). The packed text is made with the
  report, because WebKit copies only right after a press; if copying fails, the way opens all the same and asks for it.
  60 KB are the most, so a pasted report fits into one issue.
- The same holds for a test report and the KKL test: what does not fit is copied whole, and the page says where it was
  cut. In Russian that begins with about 29 control units.
- Without a mail program Android gives an error, and Linux and iOS tell the program nothing. So every mail comes with a
  message that names the address, and after an error the text is copied (`sendReport`).
- `copyText` in `app/src/lib/clipboard.ts` is the only way to the clipboard. A text that is cleaned first goes there as a
  promise, never raw, and whoever calls it says what else helps when it fails.
- The log window is copied and posted too (issue 485), so its lines are cleaned on their way there with the same rules
  (`LogView` in `crates/caruspex-record/src/report/trace.rs`). Only the names of adapters stay on the screen; a copy
  loses them too (`clean_shown`). The log file and the reply to a command typed by hand hold everything, and the file
  says so in its first line. A log file that reaches 20 MB goes on in a new one and stays as "name.previous.log", the one
  before that is deleted (`log_file.rs`). Of the crash reports the newest 20 stay.
- A crash ends the program, and the history in memory with it. So its file also takes the last 100 lines of the history,
  cleaned, behind "Before it:" (`crash.rs`). The report at the next start puts them into `trace`, before the line
  "Caruspex was started again"; the times after it begin anew.
- A folder outside the home folder is often called like a customer or its owner. Of such a path only the drive and the
  kind of file stay.
- Of a VIN the first ten characters may stay where the user sees them: maker, model and year (`VIN_KEEP`). A shared
  recording (`share.rs`) also loses serial numbers, workshop codes, fingerprints and the numbers of the immobiliser and
  the adapter. `crates/caruspex-record/tests/private.rs` sends made-up cars through every way out.
- `caruspex_cli -v` cleans its log like the window; `--include-vin` shows everything. **Share report** (the QR code and its
  text) never has the whole VIN, the inspection report on paper and as a PDF does. An issue about a KKL test never has it.
- A shortened VIN names no car: the garage neither adds nor changes one for it (`isShortVin` in `app/src/lib/vin.ts`),
  for example when a shared recording is played back.
- On a phone the GitHub app catches the address of a new issue. It knows no issue forms and takes over only `title` and
  `body`, so a test report goes there under the headings of the form (issue 485, `app/src/lib/issue.ts`). The label of
  the form does not come along. The text is copied as well, and the window says so.
- Wherever the way leads to a public issue (this window, a crash, sharing a recording) stands the link to the private
  page for security holes. An anonymous report has no such choice: nobody could ask back.

## Reading a report

A report is JSON with `"format": "caruspex-report"` and a `version`. Version 2 is the one described here; version 1 had
only exchanges in `trace`, without times. New fields may come without a new number, so ignore what you do not know. A
field that says nothing is left out.

| Field | What it says |
|---|---|
| `running` | the job the program was at, and for how long. Empty when it was idle |
| `waits` | what the interface waited for, for example "read all: car for 43 s" |
| `recognised` | whether the car was recognised, and if not, how far that got |
| `vin` | maker, model and year, the rest are asterisks |
| `values`, `units` | how many values the car offers, how many control units answered |
| `rawLog` | "off": the user turned the raw log off, so there are no exchanges |
| `trace` | what happened, oldest first |

Every line of `trace` begins with the seconds since the start of the program:

```text
12.40 = page: connect
13.02 = pressed: Verbinden
13.05 = connect (serial)
13.31 > ATZ -> ELM327 v1.5
14.90 > 01 00 -> SEARCHING... | UNABLE TO CONNECT
15.00 # The car does not answer
15.01 = connect (serial) done, 2.0 s
```

`=` is a step: a page, a button (with its German text from the code, whatever the language), a job of the worker and how
long it took. `= interface error:` is an error in the interface itself, with the file and the column in it; each comes
once, and at most 20 of them. `#` is a message of the program, `~` says that the lines before came again or that some
are left out. The rest are exchanges. A button that shows a name of the user is only "a button with other text".

Start with `running` and `waits`: when something hangs, they say where. "read all gives up on this step" in the history
means that no answer came at all, a step that ends as "failed" without it got one and had nothing to show. Then look at
the last `=` without a "done".

The ring holds 300 lines or 32 KB. The first 60 lines of a connection stay besides, because they explain most of what goes
wrong later. Live values ask the same again and again: up to 16 lines that come three times in a row take the room of one
round.

Of the lines the ring pushes out, the answers of the car stay with their address, and so do the steps (at most 160 lines
or 10 KB). They stand behind "~ 1139 lines left out", with their own times. Left out even there are live values of
service 01 and the identification 22 F1xx. A scan asks many addresses nobody is at, and a long row of those is one line:

```text
5445.57 ~ 23 addresses without an answer, 709 to 71F (257 lines)
```

### From a report to a test

1. Save the report, or simply the whole text of the issue or the mail, as `report.txt`.
2. `caruspex_cli read-report report.txt` prints it, packed or not, the most useful lines first.
3. `caruspex_cli read-report report.txt -o case.jsonl` writes the exchanges as a recording. `caruspex_cli read --replay case.jsonl`
   plays it, and so does the program (Connect, More, Recording).
4. `caruspex_cli pack-from-recording case.jsonl -o case.json` makes a demo car of it: `caruspex_cli read --demo-pack case.json`.
5. For a test, put the shortest recording that shows the problem into `crates/caruspex-cli/tests/data/`.

Answers the report hides (VIN, serial numbers) are missing in the recording, and a round that came again is there once. So a
test shows what the adapter and the car answered, not how long it took. Never put a VIN into a test, not even a shortened one
from an issue: make one up.

## Check the whole car

One press reads the whole car and ends with one ZIP file that answers what otherwise takes hours of questions: which adapter it
really is, how long an answer takes, who stayed silent and after what time, what was refused.

| Part | Where |
|---|---|
| The order of the steps, connecting again, the car that moves | `app/src/state/wholeCheck.ts`, with the jobs of `readAll.ts` |
| Window and button | `app/src/shell/WholeCheckDialog.tsx`, `WholeCheckHost.tsx` |
| Speed, every value once, the raw log around each connection | `app/src-tauri/src/worker/whole_check.rs` |
| The files, cleaning, saving, sending | `app/src-tauri/src/problem/check.rs` |
| The raw log with its limit, what it says in short, the ZIP | `RawLog` in `crates/caruspex-record/src/recording/recorder.rs`, `car_check.rs` |

- In the ZIP: `report.txt` (what happened, then the adapter, times, key bytes, silent addresses and refusals), `report.json` (the
  report as above) and `raw-log.jsonl`, a recording: `caruspex_cli read --replay raw-log.jsonl` plays it. Unlike the exchanges of
  a report it has every request with its real time in milliseconds.
- It only reads, asks for the speed before each step and stops when the car moves. A car that does not say its speed is checked.
- The raw log goes to the disk as it comes and ends at 6 MB with a line that says so. It is written whatever the settings say, and
  every connection made while the check runs is in it, also one that fails.
- `check-raw.jsonl` is not cleaned and never leaves the folder. Cleaning deletes it; the rest goes with the window, at the next
  start and with "Delete all data".
- The window sends the file as `application/zip` and shows the number to name in an issue. Nothing waits in the queue: without
  internet, or when the server refuses it, the window offers to save the file and to open a mail that asks to attach it. No program
  can attach a file in every mail program, and the window says so. While `RECEIVER` is empty that is the only way.
- Cleaning reads the whole log at once: about 50 MB for a moment with a full one, given back right after.

## What it was in the end

After a repair the fault page asks which part it was. The answer is kept with the car in the garage. Sharing it is a second
step of its own and uses the way of the reports: `problem_draft` with the kind `repair`, which leaves out the system,
Bluetooth and the exchanges.

| Part | Where |
|---|---|
| The parts to choose from, which of them the known causes speak of, counting | `crates/caruspex-data/src/repairs.rs` |
| The answers of a car | `app/src/state/repairs.ts` |
| Question, sharing | `app/src/pages/faults/RepairAnswer.tsx` |
| What was shared so far | `data/repairs.csv` |

- The ids of the parts never change: they are what was shared.
- `py -I tools/repairs.py <number of the issue> < issue.txt` reads a shared text and adds its line. The sentence of the owner
  is not taken over.
- Shares are shown from three cars on: of the same brand, else of all cars if the code means the same everywhere.
- A code that came back is not offered for sharing, and "nothing repaired" is not counted.

Sharing goes to the same server, or over GitHub or a mail. The last two are not anonymous, and the window says so.

## Trying it

`CARUSPEX_REPORT_URL=http://127.0.0.1:<port>` sends to a receiver on the own computer; any other address is
ignored. In the browser preview `?receiver` shows the window with sending, `?crash` with a crash.

## The receiver

`RECEIVER` in `send.rs` is the address reports and files go to. A small program on the maintainer's server takes them
(`tools/report-receiver`, on the branch `problem-receiver`). It keeps at most 300 reports and 20 files, for at most 30 days,
and answers "later" beyond that. It writes no IP address down.

Official builds send only to this address, and a test in `send.rs` holds it; a fork that changes it is a different program.

### Fetching what came in

The receiver can pass reports on as mails, but it does not at the moment: its configuration has no line `mail_server`. So
reports and files stay in the spool folder on the server, and nobody is told that one came. Whoever looks after the server:

1. looks into the spool folder every few days, over the usual access to the server. There is no way to read reports over
   the web, and there must not be one;
2. copies what is needed for fixing something to the project's computer and reads it there with `caruspex_cli read-report`,
   see "Reading a report". A file whose number stands in an issue is found by that number;
3. treats it as something from a stranger: a ZIP is unpacked into an empty folder of its own, nothing in it is run;
4. deletes the copy when the fault is fixed, after 180 days at the latest. The privacy page promises that. The server deletes
   its own after 30 days by itself;
5. never puts a report into a public issue unread: a crash can show a vulnerability, and the user may have written anything;
6. deletes a report on the server and its copy when somebody writes and names its number. The privacy page has the rights of
   the person and where to write; that address stands only there.

Before mails are switched on, the privacy page has to name the company behind the mailbox and how long mails are kept there.

### What has to agree with it

A test in `send.rs` (`an_address_needs_the_privacy_texts`) fails when an address is in the program and the privacy page of a
language or Apple's privacy file does not speak of it. When something changes about the server, the time or what is sent,
change these in the same pull request:

- the privacy page in all 18 languages, `docs/wiki/Privacy.md` and `docs/wiki/Reporting-a-problem.md` with their translations;
- the question before "Delete all data" (`DeleteData` in the texts of the interface): the button only reaches the device;
- `PrivacyInfo.xcprivacy`, `docs/ios.md`, `docs/legal-review.md` and the documents in `docs/cra`.

The stores are asked by hand, by the owner, before a version that can send goes there:

- **App Store Connect, App Privacy**: "Diagnostics" with crash data and other diagnostic data, not linked to the user, not
  used for tracking, purpose app functionality. Apple lets optional feedback forms go undeclared under conditions
  ([App privacy details](https://developer.apple.com/app-store/app-privacy-details/)); declaring it is the safe side. The
  same goes for "Email address", which a user may leave for an answer.
- **Play Console, Data safety**: "Crash logs" and "Diagnostics", collected, optional, not shared, encrypted in transit
  ([Data safety](https://support.google.com/googleplay/android-developer/answer/10787469)). "Email address" as above.

### Switching it off

For versions that are out there, the web server answers 410 for the address: the app then drops what waits and stops offering
to send. For the next version, empty `RECEIVER`: "Send anonymously" is gone, saving, mail and GitHub stay.
