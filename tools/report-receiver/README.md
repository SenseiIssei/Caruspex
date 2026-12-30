# Receiver for problem reports

A small program for a server. It takes the anonymous reports of the window "Report a problem", keeps them on the
disk until they are mailed, and hands them to the mail server of the receiving domain. It is not part of the app and
in none of its packages. The app does not send anything as long as `RECEIVER` in
`app/src-tauri/src/problem/send.rs` is empty.

About 1 MB of private memory (measured on Windows, idle; 1.7 MB after 200 reports) and no CPU time while nothing
comes. The CI prints the numbers for the Linux container.

## What it does with a report

- Takes only `POST` with JSON of up to 64 KB, reads only the known fields and drops everything else.
- Shortens VINs once more, as text and as bytes, in case a version of the app has a bug.
- Gives the report a random number, writes it to the spool and only then answers with success. The number says
  nothing about the sender.
- Sends each new problem as one mail. The same problem again within 24 hours is only counted, and the count comes as
  one mail afterwards. A report with words of the user or a mail address is always sent on its own.
- Writes at most 30 mails an hour and 200 a day, and keeps at most 300 for at most 30 days. Beyond that it answers
  503, and the app keeps the report and tries again later.
- Never looks at the address of the sender. The mail is plain text; its subject has only the fingerprint of the
  problem, and nothing from the report gets into the headers, not even the address a user may leave.

## The file of a whole car check

"Check the whole car" makes one ZIP with a report, the same as JSON and the raw log. The app has taken VINs, serial
numbers and names out of it. The receiver takes it with `Content-Type: application/zip`:

- up to 2 MB, written to the disk piece by piece, so it needs no more memory than a report;
- only a ZIP with exactly these three files and nothing before, between or after. It is not unpacked here, so nothing
  in it is cleaned a second time. The mail says so, and that the file is from a stranger;
- as the attachment of a mail with its number in the subject. The user gives this number in a public issue, and the
  file itself stays in the mailbox;
- at most 20 on the disk (40 MB) and 40 a day.

The mail server of the receiving domain has to take mails of about 3 MB.

## No password on the server

The program connects to the mail server of the receiving domain on port 25, as any mail server does, and hands the
mail over. That needs no login, so there is nothing on this server with which somebody could read a mailbox. It sends
only over TLS with a valid certificate. If port 25 is closed or the mail server is away, the reports wait in the spool.
Without the line `mail_server` they always stay there and are read on the server.

## Setting it up

1. Build the image from the top folder of the repository:
   `docker build -f tools/report-receiver/Dockerfile -t caruspex-report-receiver .`
2. Copy `config.example` to `receiver.conf` next to the compose file and fill it in. In a container, `listen` is
   `0.0.0.0:8787`; the compose file publishes it on 127.0.0.1 only.
3. Make the folder for the reports: `mkdir spool && chown 65534:65534 spool && chmod 700 spool`
4. Give the sender a subdomain of its own with an A record for the server, because some mail servers refuse a sender
   whose domain has no address, and an SPF record: `v=spf1 ip4:<address of the server> -all`. The address of the
   server should also have a reverse entry (PTR).
5. Take over `compose.example.yaml` and `nginx.example.conf`. The path is not in the access log, and the limit per
   address is only kept in the memory of nginx. If nginx runs in a container too, put both into one network, leave
   out `ports` and use `proxy_pass http://report-receiver:8787;`.
6. Send a test, once from the server and once through the web address:
   `curl -H "Content-Type: application/json" -d '{"format":"caruspex-report","version":1,"kind":"test","app":"0"}' http://127.0.0.1:8787/`
   and for a file, with one the app saved:
   `curl -H "Content-Type: application/zip" --data-binary @caruspex-check.zip http://127.0.0.1:8787/`

Updating one that already runs: build the image again, take over `client_max_body_size` and `proxy_read_timeout` from
`nginx.example.conf`, restart both. The spool and the config stay as they are.

## Keeping it and ending it

The crates are in the `Cargo.lock` of the repository, so the weekly audit covers them. The image has nothing in it but
the program: after a finding, build it again and restart it. `python tools/sbom.py --receiver FILE` writes its list of
components.

To end it, let nginx answer 410 for the path (see the example). The app then drops what waits and stops offering to
send. After that the container and the spool can go.
