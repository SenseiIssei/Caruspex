# Problem reports

"Report a problem" makes a report that says nothing about the person. This page is for whoever changes it or
switches the sending on.

## How it works

| Part | Where |
|---|---|
| What a report holds, and the only place that cleans it | `crates/caruspex-record/src/report.rs` |
| The last exchanges with the car, in a small ring in memory | `Trace` there, filled in `app/src-tauri/src/problem.rs` |
| Making, sending and listing reports | `app/src-tauri/src/problem.rs` |
| What waits for the internet, and the numbers of sent reports | `app/src-tauri/src/problem/queue.rs` |
| The request itself | `app/src-tauri/src/problem/send.rs`, on iOS `url_session.rs` |
| The system, its version and the Bluetooth permission | `app/src-tauri/src/problem/device.rs` |
| When to ask, and when to stay quiet | `app/src/state/problem.ts` |
| The window | `app/src/shell/ProblemDialog.tsx` |

Rules that must stay true:

- What the window shows is what is sent, byte for byte. `problem_send` takes only the text of the last draft.
- A report is cleaned before it is stored anywhere, not only before it is sent.
- Nothing is sent without a yes: one press for each report, or the switch in the settings, which is off at first.
- No question while driving, once per problem and run, never for the demo car or a replay.
- At most 10 reports wait, 64 KB each, for at most 30 days. Turning the switch off drops the ones it had put there.
- About the device a report says the system with its version and whether Bluetooth is allowed (`problem/device.rs`), and
  no name, model or number.
- About the last search a report says numbers only (`found`: "0 of 17 control units; 3 codes"), and of a K-line cable
  the chip, never the name of the port.
- Every event that ends a search says why nothing answered (`error` or `note`), and the report takes that text
  (issue 356).
- The question what the user was doing is optional: an example and three sentences to tap make it easy. A press waits
  for a sentence only when the report says nothing by itself (`saysNothing` in `problem.ts`): no error, no adapter, no
  search, no exchanges. Such a report is not sent by itself either. What is written there comes out of the cleaned report, on GitHub and in a mail too.
- Only HTTPS to the address in the program, no redirects, no identification of the device or installation.
- The answer of the server is foreign input: only a number in the fixed format is taken from it.
- A server that is full or away is no lost report: it stays in the queue, and the window says "later" and not
  "no internet".
- A mail shows the address of the sender, and the window says so next to the button. Windows takes about 2000
  characters for a new mail; a longer report is copied and pasted by the user.
- Wherever the way leads to a public issue (this window, a crash, sharing a recording) stands the link to the private
  page for security holes. An anonymous report has no such choice: nobody could ask back.

## Trying it

`CARUSPEX_REPORT_URL=http://127.0.0.1:<port>` sends to a receiver on the own computer; any other address is
ignored. In the browser preview `?receiver` shows the window with sending, `?crash` with a crash.

## Switching it on

`RECEIVER` in `send.rs` is empty, so the button "Send anonymously" and the switch do not appear. Before an address goes in there, in the same pull request:

1. Privacy page in all 18 languages: replace the paragraph that says that reports cannot be sent yet. Name who
   runs the server, where it stands, the company that hosts it, the company behind the mailbox the reports end up in
   and how long reports are kept there. Say that the server sees the IP address during the transfer, keeps it in
   memory for a few minutes to stop floods, and does not store it. Correct "Apart from that Caruspex does not
   connect to the internet" and the same promise in the iPhone section.
2. `PrivacyInfo.xcprivacy`: add `NSPrivacyCollectedDataTypeOtherDiagnosticData` and
   `NSPrivacyCollectedDataTypeCrashData`, not linked, no tracking, purpose app functionality. A test in `send.rs` fails otherwise.
3. App Store Connect, App Privacy: "Diagnostics" (crash data, other diagnostic data), not linked to the user, not
   used for tracking. Apple lets optional feedback forms go undeclared, but not what is collected on an ongoing
   basis after one yes, and the switch does exactly that
   ([App privacy details](https://developer.apple.com/app-store/app-privacy-details/)).
   A mail address given for an answer is optional feedback; declaring "Email address" as well is the safe side.
4. Play Console, Data safety: "Crash logs" and "Diagnostics", collected, optional, not shared, encrypted in
   transit ([Data safety](https://support.google.com/googleplay/android-developer/answer/10787469)).
5. `docs/ios.md`, `docs/legal-review.md` and the documents about the Cyber Resilience Act, if they are there.
6. The question before "Delete all data" (`DeleteData` in the texts of the interface): say that reports sent before
   stay with the project until their time is up. The button only reaches what is on the device.
