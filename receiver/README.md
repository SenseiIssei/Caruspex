# Receiver for problem reports

A small PHP script for ordinary web space. It takes the reports that Caruspex sends with "Send anonymously" and
forwards each one as a plain text mail. How the app side works: [docs/problem-reports.md](../docs/problem-reports.md)
(arrives with the window).

It is not running anywhere yet.

## What it does

- Takes only `POST` with JSON of at most 64 KB and a known set of fields, everything else is dropped.
- Shortens VINs once more, as text and as bytes, in case a version of the app has a bug.
- Keeps no report on the web space and offers no way to read one. The number in the answer is random and only
  for asking about a report by mail.
- Writes no IP address anywhere. To count how often a sender comes it keeps a sum with a random salt, both gone after an hour. The
  web host sees the address like for any website and may keep an access log of its own.
- Limits: 10 reports an hour from one sender, 3 mails a day about the same problem, 200 mails a day altogether.
- If the mail cannot be sent it says so, and the app tries again later.

## Setting it up

Needs PHP 8.0 or newer and nothing else.

1. Create the mailbox and a rule in it that deletes reports after the time named on the privacy page.
2. Copy `config.example.php` to `config.php` and fill in both addresses.
3. Upload `index.php`, `receiver.php`, `config.php` and `.htaccess` into a folder of their own and create the
   empty folder `state` in it. PHP must be able to write there.
4. Try it:

   ```sh
   curl -i https://example.org/reports/ -H "Content-Type: application/json" \
     -d '{"format":"caruspex-report","version":1,"kind":"manual","app":"test"}'
   ```

   A number comes back and a mail arrives. `state/counters.php` and `config.php` opened in a browser must show
   nothing.
5. Only then enter the address in the app, together with everything docs/problem-reports.md asks for.

## Switching it off

Put an empty file named `off` into `state`. The app then gets 410 and stops asking. Keep the domain as long as
versions are in use that know the address: whoever has it gets the reports.

## Tests

`php receiver/tests/run.php`, also part of the CI.
