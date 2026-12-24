# Caruspex Web und die offene Fehlercode-Datenbank

> **In English:** my working notes about Caruspex Web and the open fault code database, in German. The parts
> of the repository are listed in [crates/README.md](../crates/README.md).

Stand 09.12.2026, Zweig `web-dtc`. Ziel: Leute, die nach einem Fehlercode suchen ("P0420 was tun"), landen auf einer guten Seite in ihrer Sprache und können den Fehler gleich im Browser selbst auslesen, ohne etwas zu installieren. Beides führt zur App und zum Projekt.

Ehrlich bleibt es: Caruspex ist noch an keinem echten Auto geprüft. Die Web-App ist mit dem ELM327-Emulator von Caruspex getestet, das steht auf der Seite.

## Was jetzt steht

| Teil | Wo | Stand |
|---|---|---|
| `dtc` Befehl | `crates/caruspex-dtc` | fertig: `dtc P0420`, `--lang`, `--json`, `--export DIR` |
| JSON-Datenbank | `dtc --export` schreibt `<sprache>.json` | 9415 allgemeine Codes je Sprache, 18 Sprachen |
| Seite je Code | `docs/site/dtc_build.py` | fertig, lokal gebaut, 18 Sprachen, Sitemap |
| Caruspex Web | `crates/caruspex-web` (Kern), `docs/site/web` (Seite) | Prototyp: verbinden, Fehler lesen, löschen; USB, Bluetooth LE |
| Testserver | `cargo run -p caruspex-web --example emu_server` | liefert die Seite und das Demo-Auto unter `/emu` |

Seit dem 9.12.2026 live unter https://senseiissei.github.io/Caruspex/ (PR #84), die Sitemap ist in der Google Search Console eingereicht (PR #87).

## 1. Die offene Fehlercode-Datenbank

### Inhalt

Nur die allgemeinen Codes nach SAE J2012 / ISO 15031-6, die bei jeder Marke dasselbe bedeuten, mit den eigenen Texten des Projekts (Bausteine in 18 Sprachen, siehe PLAN.md Phase 2). Herstellercodes (P1xxx, P30 bis P33 und die 1er- und 2er-Bereiche von B, C und U) bleiben draußen, auch wenn eine Tabelle sie führt: Ihre Bedeutung hängt an der Marke, und ein Teil stammt aus Quellen, die für die App reichen, aber nicht für eine öffentliche Datenbank (docs/legal-review.md). `generic_codes()` in `crates/caruspex-dtc` filtert das, ein Test prüft es.

Je Code: Text, Dringlichkeit (5 Stufen), Bereich, "Darf ich weiterfahren?", häufige Ursachen, was man selbst nachsehen kann, Kostenklasse, und ob die Bedeutung nur aus einer Quelle kommt (6009 von 9415).

### Format

`dtc --export DIR` schreibt je Sprache eine Datei (`de.json`, `en.json`, ...):

```json
{"format":1,"lang":"de","license":"MIT","source":"https://github.com/SenseiIssei/Caruspex",
 "severity":["Hinweis","Gering","Mittel","Hoch","Kritisch"],
 "cost":["","Reparatur ... unter 200 Euro", "...", "..."],
 "oneSource":"Bedeutung aus einer Quelle",
 "labels":{"Common causes":"Häufige Ursachen", ...},
 "strings":["Abgas: Lambdasonden und Katalysator", ...],
 "codes":[["P0420","Katalysator Bank 1 - Wirkungsgrad zu gering",2,5,17,[40,41,42,43],[80,81,82],3,0], ...]}
```

Eine Zeile je Code: `[code, text, dringlichkeit, bereich, rat, [ursachen], [prüfen], kosten, flags]`, Zahlen zeigen in `strings`, Flag 1 heißt "aus einer Quelle". Texte, die sich wiederholen, stehen so nur einmal drin: rund 1 MB je Sprache, gepackt 0,1 MB, alle 18 zusammen 19,5 MB. Der Export dauert 2,2 s.

### Befehl `dtc`

```
dtc P0420                 Text, Bereich, Dringlichkeit, Rat, Ursachen, Prüfen, Kosten
dtc --lang fr P0420 P0171 in einer anderen Sprache (sonst LANG, sonst Englisch)
dtc --json P0420          als JSON
dtc --export DIR          die Datenbank
```

Eigenes kleines Crate ohne weitere Abhängigkeiten als `caruspex-data` und `caruspex-i18n`. Release-Datei 4,2 MB (Windows), davon sind die meisten Bytes die gepackten Sprachkataloge.

### Seiten je Code (SEO)

`py -I docs/site/build.py` und danach `py -I docs/site/dtc_build.py` bauen in denselben Ordner:

- `<sprache>/dtc/<code>.html`: Titel mit den Wörtern, mit denen Leute suchen (`P0420 code: <Bedeutung>`, `Fehlercode P0420: <Bedeutung>`, je Sprache `code_title` in `dtc/strings.json`), Beschreibung aus Bedeutung, Dringlichkeit und dem Anfang des Rats (höchstens etwa 155 Zeichen), `canonical`, `hreflang` für alle 18 Sprachen und `x-default`, ein kleines JSON-LD (`DefinedTerm`). Inhalt: Bedeutung, Dringlichkeit, Bereich, Weiterfahren, Ursachen, Selbst nachsehen, Kosten, Hinweis "allgemeine Bedeutung, am eigenen Auto kann es anders sein", Links "Im Browser auslesen" und "Caruspex herunterladen", bis zu sechs verwandte Codes aus demselben Bereich (die nächsten in Code-Reihenfolge), vorheriger und nächster Code. Kein JavaScript.
- `<sprache>/dtc/index.html` mit Suchfeld und allen Blöcken, `<sprache>/dtc/P04.html` je Block mit allen Codes darin (für Leute und Suchmaschinen).
- Unten auf jeder Seite dezent: "Hat dir das eine Werkstattrechnung gespart?" mit Link zu Ko-fi.
- `sitemap.xml` (Index), `sitemap-docs.xml` mit den Doku-Seiten aller Sprachen und `sitemap-<sprache>.xml.gz` mit allen Fehlercode-Seiten der Sprache, jeweils mit hreflang-Verweisen auf die anderen Sprachen.
- `dtc-data/<sprache>.json` zum Herunterladen, `dtc-data/<sprache>/<block>.json` und `strings.json` als kleine Stücke für die Web-App.

Die Rahmentexte (56 je Sprache) stehen in `docs/site/dtc/strings.json`, dazu kommen die Wörter, die der Kernkatalog schon übersetzt ("Häufige Ursachen", "Dringlichkeit", "gespeichert" ...), und Menüwörter aus `content/<sprache>/_site.json`. Wie die übrigen Übersetzungen nicht von Muttersprachlern gegengelesen.

### Wie viele Seiten

| Umfang | Seiten | Größe | Bauzeit (Windows, lokal) |
|---|---|---|---|
| alle 9415 Codes, 18 Sprachen | 170 568 | 901 MB | 8 min 49 s |
| nur Codes aus zwei Quellen (Vorgabe), 18 Sprachen | 62 226 | 329 MB | 3 min 36 s |

Dazu kommen die Datenstücke und Downloads (42 MB), Doku und Bilder; mit der Vorgabe ist der ganze Auftritt rund 390 MB groß. GitHub Pages erlaubt 1 GB je Auftritt. Alle Codes passten knapp, aber 170 000 fast gleich gebaute Seiten wirken auf Suchmaschinen eher dünn, und jeder Lauf schöbe fast 1 GB hoch. Darum ist die Vorgabe `--codes confirmed`: eine Seite nur für die Codes, deren Bedeutung zwei unabhängige Quellen bestätigen. Die übrigen 6009 Codes zeigt Caruspex Web trotzdem an (die Datenstücke haben alle Codes), nur ohne eigene Seite. `--codes all` baut alles, falls Jakob das will.

**Entscheidung für Jakob:** Vorgabe so lassen (bestätigte Codes) oder alle Codes als Seite?

## 2. Caruspex Web

### Aufbau

```
Browser (nur Chrome und Edge)
  docs/site/web/index.html, app.js, web.css     Seite, Port, Anzeige (kein Framework)
     |  Befehl, Zeitlimit           ^ Antwort bis '>'
     v                              |
  caruspex_web.wasm (crates/caruspex-web)     ELM327-Sitzung und Antwortleser, sans-IO
     |
  Web Serial (USB-ELM327)  oder  Web Bluetooth (BLE-Adapter)
```

- **Kern nach WASM:** `crates/caruspex-web` ist eine kleine Sitzung ohne Ein- und Ausgabe: `next()` sagt, welcher Befehl als Nächstes geht und wie lange höchstens gewartet wird, die Seite schickt ihn und gibt die Antwort mit `feed()` zurück. Drei Abläufe: Verbinden (ATZ, ATE0, ATL0, ATS1, ATH1, ATSP0, 0100 mit automatischer Protokollsuche, ATDPN, ATRV), Fehler lesen (03, 07, 0A, 0101 für die Motorkontrollleuchte) und Löschen (04 nach Rückfrage, dann zurücklesen). Andere Befehle gibt es im Kern nicht. Der Antwortleser versteht CAN mit 11 und 29 Bit (ISO-TP einzeln, erster und folgende Rahmen), ISO 9141-2, ISO 14230 und SAE J1850, mit und ohne Leerzeichen. C-Schnittstelle (`cx_begin`, `cx_next`, `cx_feed`, `cx_result`), keine Abhängigkeiten, kein wasm-bindgen.
- **Warum nicht `caruspex-link` und `caruspex-protocols` direkt:** `caruspex-link` zieht `socket2` mit, das sich für `wasm32-unknown-unknown` nicht bauen lässt, und der ELM-Treiber wartet blockierend mit Threads und `Instant`, was im Browser nicht geht. Statt das geteilte Crate jetzt umzubauen, hat `caruspex-web` einen eigenen kleinen Leser (rund 250 Zeilen), und ein Test fährt den App-Kern (`Elm327` und `Obd2::read_faults`) und `caruspex-web` gegen dasselbe Demo-Auto und vergleicht Code und Steuergerät. Später lohnt es, die reinen Zeilenumwandlungen aus `caruspex-link` in ein Crate ohne Ein- und Ausgabe zu ziehen, das beide nutzen (das passt zu 26.4 im großen Plan, siehe unten).
- **Web Serial für USB-ELM327:** `navigator.serial.requestPort()`, dann ATZ nacheinander mit 38400, 115200, 9600, 230400 und 500000 Baud, bis ein ELM327 antwortet. Lesen als Strom, gewartet wird auf das Prompt `>`.
- **Web Bluetooth für BLE-Adapter:** dieselben GATT-Profile wie die App (`ble_profile.rs`: FFF0, 18F0, FFE0, E781 für OBDLink CX, Nordic UART), Senden in Stücken zu 20 Bytes. Läuft auch in Chrome unter Android.
- **Nur Chrome und Edge** (und andere Chromium-Browser): Firefox und Safari haben weder Web Serial noch Web Bluetooth. Die Seite sagt das statt still zu scheitern. Beides geht nur über HTTPS, was GitHub Pages liefert.
- **Statisch auf GitHub Pages** unter dem vorhandenen Doku-Auftritt: `https://senseiissei.github.io/Caruspex/web/`. Kein Server, keine Anmeldung.

### Was im Browser geht und was nicht

| Geht | Geht nicht |
|---|---|
| ELM327 und Nachbauten über USB (Web Serial) | J2534 (braucht eine Windows-DLL) |
| BLE-Adapter wie vLinker, OBDLink CX (Web Bluetooth) | SocketCAN, SLCAN mit eigenem ISO-TP, PCAN, Kvaser |
| Fehler lesen (gespeichert, sporadisch, dauerhaft) | klassisches Bluetooth (SPP), das Chrome nicht anbietet |
| Motorkontrollleuchte und Zahl der Fehler je Steuergerät | WLAN-Adapter (TCP), Browser öffnen keine rohen Sockets |
| Fehler löschen nach Rückfrage | KKL- und K+DCAN-Kabel (Bitzeiten der 5-Baud-Reizung) |
| Bedeutung, Dringlichkeit, Rat in 18 Sprachen | ENET, DoIP |
| | alle Steuergeräte (UDS), Live-Werte, Bericht: das bleibt der App |

Ausbau später, wenn der Prototyp ankommt: VIN (09 02), Live-Werte mit wenigen PIDs, Bereitschaft (0101 komplett). Alles davon ist reines Lesen und passt in denselben Kern.

### Größe und Speicher

Gemessen am 09.12.2026 unter Windows 11 in einem Chromium-Browser, Seite vom lokalen `emu_server`, mit dem Demo-Auto (`performance.memory`, Resource Timing):

| Was | Größe |
|---|---|
| `caruspex_web.wasm` (opt-level z, fat LTO, panic abort, Stack 64 KB, ohne wasm-opt) | 45,2 KB, gzip 19,5 KB; mit dem Demo-Auto 47,5 KB, gzip 20,3 KB |
| `app.js` (17 KB), `web.css` (2 KB), `index.html` (2 KB), dazu `style.css` und Logo der Doku | zusammen 67 KB ungepackt |
| Texte einer Sprache (`i18n/en.json`) | 3,4 KB |
| beim Lesen von P0171, P0420 und P0300 geladen | `strings.json` 32 KB und drei Blöcke `P01`, `P03`, `P04` je rund 24 KB |
| alles zusammen bis zur Anzeige der Fehler | rund 200 KB ungepackt, kein einziger fremder Server |
| WASM-Speicher (lineares Memory) nach Verbinden, Lesen, Löschen | 192 KB (mit dem Standard-Stack von 1 MB waren es 1,15 MB) |
| JS-Heap der Seite nach Verbinden, Lesen, Löschen | 1,6 bis 1,9 MB benutzt, 3,0 MB belegt |
| Verbinden und Lesen am Demo-Auto (simulierte Adapterzeiten) | 300 bis 322 ms |

Die Seite hat keinen Takt und keine Schleife im Leerlauf: Sie arbeitet nur, wenn jemand klickt, und wartet sonst auf das Prompt des Adapters. Das Protokoll auf der Seite hält die letzten 200 Zeilen, die Fehlercode-Stücke einer Sprache bleiben im Speicher, bis die Sprache wechselt.

Profil `[profile.wasm]` im Arbeitsbereich: erbt `release`, dazu `opt-level = "z"`, `lto = "fat"`, `panic = "abort"`; gebaut mit `cargo rustc -p caruspex-web --lib --crate-type cdylib --target wasm32-unknown-unknown --profile wasm -- -C link-arg=-zstack-size=65536` (der Stack von 64 KB reicht, die Sitzung braucht wenige hundert Bytes). Die Seite lädt keine Bibliothek, keine Schrift und nichts von fremden Servern; die CSP im Kopf der Seite erlaubt nur `'self'`.

### Datenschutz

Nichts verlässt den Browser. Die Seite lädt nur ihre eigenen Dateien von GitHub Pages (das sieht, wie jede Website, die IP-Adresse beim Abruf, siehe docs/site Datenschutz), alles andere passiert im Browser: Der Adapter spricht nur mit dem Tab, die Fehlercodes werden nirgends hingeschickt, es gibt keine Zählung, keine Cookies, kein Speichern über den Besuch hinaus. Die Content-Security-Policy (`connect-src 'self'`) verhindert technisch, dass die Seite woanders hin funkt. Der Datenschutztext der Doku bekommt dafür einen Absatz, bevor Pages eingeschaltet wird.

### Getestet

- `cargo test -p caruspex-web`: 13 Tests (drei davon für das Demo-Auto der Seite, siehe Abschnitt 3). Gegen das Demo-Auto aus `caruspex-demo` (CAN 11 Bit): verbinden, P0171 und P0420 gespeichert, P0300 sporadisch, Kontrollleuchte an mit 2 Fehlern, löschen, danach bleiben nur die dauerhaften Codes (wie es Mode 0A soll); Vergleich mit dem App-Kern am selben Auto; nur die festen Befehle; Zündung aus gegen keinen Adapter; K-Line mit zwei Rahmen, CAN 29 Bit mit Mehrfachrahmen, CAN ohne Leerzeichen mit zwei Steuergeräten, Busfehler ist nicht "keine Fehler"; Umrechnung gleich wie in `caruspex-data`.
- `cargo test -p caruspex-dtc`: nur allgemeine Codes im Export, JSON richtig maskiert.
- Ende zu Ende im Browser (Chromium) auf Deutsch, Englisch und Arabisch: `emu_server` liefert die gebaute Seite und das Demo-Auto, die Seite läuft mit `?emu=1` über denselben Kern und dieselbe Anzeige wie mit USB. Verbinden zeigt "ELM327 v1.5, ISO 15765-4 CAN (11 bit, 500 kbaud), Batteriespannung 14.1V", gelesen werden P0171, P0420 (gespeichert) und P0300 (sporadisch) mit Text, Dringlichkeit, Rat und Link zur Code-Seite, Kontrollleuchte an; Löschen fragt nach, danach Kontrollleuchte aus, nur P0171 und P0420 als dauerhaft. Netzverkehr: nur Dateien der eigenen Seite. Arabisch läuft von rechts nach links.
- Nicht getestet: echter Adapter über Web Serial oder Web Bluetooth, echtes Auto. Der Weg über `EmuLink` ersetzt nur den Port, nicht die Stromverarbeitung von Web Serial.

## 3. Überschneidung mit dem großen Plan (PLAN.md, 26.4)

Der große Plan hat unter 26.4 "Im Browser ausprobieren: die Demo ohne Installation auf der Doku-Seite" mit einem Crate `caruspex-wasm`, das die Regeln der App (Gesundheitscheck, Gebrauchtwagen, Fehlercodes, Katalog) in den Browser bringen und die von Hand portierten Regeln in `app/src/api/mock` ersetzen soll. Das ist noch nicht begonnen.

Caruspex Web ist etwas anderes, berührt sich aber:

- 26.4 ist eine Vorführung der App mit dem Demo-Auto, Caruspex Web liest ein echtes Auto über einen echten Adapter.
- Gemeinsam ist der Weg nach WASM. `caruspex-web` zeigt, dass ein Kern ohne Abhängigkeiten bei rund 50 KB bleibt, und die Datenbank kommt in Stücken als JSON statt im WASM; damit ist das Größenproblem aus `docs/performance.md` (2,79 MB Sprachkataloge im WASM) für die Fehlercodes gelöst.
- Keine gemeinsamen Dateien: dieser Zweig ändert nur neue Dateien, dazu `Cargo.toml` (zwei Mitglieder, ein Profil) und `.github/workflows/pages.yml`.

**Entschieden am 9.12.2026:** 26.4 setzt auf `caruspex-web` auf. Erster Schritt: das Demo-Auto im Kern (`crates/caruspex-web/src/demo.rs`). Der Knopf "Demo-Auto ausprobieren" verbindet ohne Adapter und ohne Server, die Seite fragt das Demo-Auto über `cx_demo` und läuft durch denselben Kern und dieselbe Anzeige wie mit einem echten Adapter. Weil kein Web Serial und kein Web Bluetooth nötig ist, geht die Demo auch in Firefox und Safari. `caruspex-demo` selbst lässt sich nicht für den Browser bauen (Threads, `Instant`), deshalb stehen die Antworten im Kern, und ein Test vergleicht sie Byte für Byte mit `caruspex-demo`; ein zweiter Test fährt Verbinden, Lesen, Löschen, Lesen über beide und vergleicht die Ergebnisse.

Gemessen im Browser (Chromium, lokal gebaut): Verbinden und Lesen am Demo-Auto 1,6 s (40 ms Pause je Befehl, damit das Protokoll mitlesbar bleibt), WASM-Speicher weiter 192 KB, JS-Heap 1,2 MB benutzt, kein Netzverkehr außer den eigenen Dateien.

Weiter für 26.4: Gesundheitscheck, Gebrauchtwagenprüfung und Ratgeber in denselben Weg bringen, wofür die Zeilenumwandlungen aus `app/src-tauri` und `caruspex-link` in ein Crate ohne Ein- und Ausgabe gehören.

## 4. Stand und was noch offen ist

Erledigt am 9.12.2026: Push und PR (#84), Pages mit `PAGES_ENABLED`, Seiten nur für die bestätigten Codes, Sitemap in der Search Console (Bestätigungsdatei über `docs/site/build.py`, PR #87), Absatz zu Caruspex Web in der Datenschutzseite und Links von der Doku-Startseite und aus den READMEs, alles in 18 Sprachen.

Offen:

1. Test mit echtem Adapter (USB und BLE) und einem Auto, bevor das Wort "Prototyp" von der Seite geht.
2. PLAN.md 26.4 weiter auf `caruspex-web`: nach dem Demo-Auto die Regeln der App (siehe Abschnitt 3).
