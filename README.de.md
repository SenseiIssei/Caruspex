# Caruspex

<!-- languages -->
[English](README.md) · **Deutsch** · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

Freie Fahrzeugdiagnose für Windows, Linux, macOS und Android, geschrieben in Rust mit einer Tauri-2-Oberfläche. Ein Kabel oder Dongle, eine Software, in 20 Sprachen.

![Übersicht](docs/de/screenshot-overview.png)

<!-- start -->
## In drei Schritten loslegen

**1. Ein Adapter für die Diagnosebuchse**

| Dein Auto | Was passt |
|---|---|
| Fast jedes Auto: Benziner ab 2001, Diesel ab 2004, in den USA ab 1996 | Ein [ELM327-Adapter](https://senseiissei.github.io/Caruspex/de/elm327-bluetooth.html) über USB, Bluetooth oder WLAN, oder ein [OBDLink](https://senseiissei.github.io/Caruspex/de/obdlink-stn.html) |
| VW, Audi, Seat und Skoda von etwa 1990 bis 2004 | Ein [KKL-Kabel](https://senseiissei.github.io/Caruspex/de/kkl.html) (VAG 409.1), am besten mit FTDI-Chip: Es erreicht alle Steuergeräte |
| BMW und Mini ab der F-Reihe | Ein ELM327-Adapter oder ein [ENET-Kabel](https://senseiissei.github.io/Caruspex/de/enet.html) |

Noch kein Adapter? Das eingebaute Demo-Auto zeigt alles auch ohne. Alle anderen Kabel stehen unter [Adapter und Interfaces](https://senseiissei.github.io/Caruspex/de/interfaces.html).

**2. Herunterladen, kostenlos und ohne Konto**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [alle Dateien](https://github.com/SenseiIssei/Caruspex/releases/latest)

Die Pakete sind noch nicht signiert, darum fragt das System einmal nach. Windows: "Weitere Informationen", dann "Trotzdem ausführen". macOS: nach dem ersten Versuch Systemeinstellungen, Datenschutz & Sicherheit, "Dennoch öffnen". Android: die Datei öffnen und dem Browser einmal erlauben, unbekannte Apps zu installieren. Android fragt, weil die App nicht aus dem Play Store kommt.

**3. Einstecken, Zündung an, "Adapter suchen"**

Caruspex zeigt, was es gefunden hat, ein Klick verbindet. Es liest; Fehler löschen oder ein Teil bewegen tut es nur, nachdem es dich gefragt hat. Die iPhone-App ist über [TestFlight](https://testflight.apple.com/join/R3R5avF2) im Test und noch nicht im App Store. Ausprobiert ist es bisher nur an wenigen echten Autos, ein [Testbericht](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) hilft deshalb allen.
<!-- /start -->

<!-- docs -->
**Dokumentation:** [Installieren, erste Schritte, jeder Adapter und jede Schnittstelle, Datenschutz, häufige Fragen](https://senseiissei.github.io/Caruspex/de/index.html), in allen 18 Sprachen.

**Wiki:** [jede Seite der App, alle Adapter, die Befehlszeile und wie Caruspex gebaut ist](https://github.com/SenseiIssei/Caruspex/wiki/Home-de).

**Ohne Installation:** [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=de) liest und löscht Fehlercodes in Chrome oder Edge (Prototyp), und die [Fehlercode-Datenbank](https://senseiissei.github.io/Caruspex/de/dtc/index.html) erklärt über 3.400 allgemeine Codes, jeden auf einer eigenen Seite.
<!-- /docs -->

<!-- contrib -->
**Mitmachen:** Code, Übersetzungen und Testberichte sind willkommen, siehe [CONTRIBUTING.md](CONTRIBUTING.md) (auf Englisch, mit einem kurzen deutschen Teil). Fragen, Ideen und Erfahrungen mit deinem Auto gehören in die [Discussions](https://github.com/SenseiIssei/Caruspex/discussions), gern auch auf Deutsch.
<!-- /contrib -->

<!-- ask -->
**Frage oder Problem?** Schreib eine Mail an [dev@senseiissei.dev](mailto:dev@senseiissei.dev) oder melde dich auf [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose), beides geht. Auf GitHub kann jeder mitlesen. Schick keine Fahrgestellnummer und keine anderen privaten Daten mit, wenn du das nicht möchtest.
<!-- /ask -->

Der Name kommt vom Haruspex, dem antiken Deuter, der aus den Innereien las. Hier eben aus denen des Autos.

## Was es kann

**Das Auto erkennen**
- Nach dem Verbinden liest Caruspex die Fahrgestellnummer und sagt, welches Auto da hängt: Marke, Modell, Generation, Baujahr
- Katalog mit über 8.800 Modellgenerationen von 583 Marken, von 1980 bis heute, auch die, die es nicht mehr gibt
- Zu jeder Generation: welcher Diagnosestecker, wo er sitzt, welches Protokoll, und ob OBD-II, KKL oder nur die Herstellerdiagnose geht
- VIN-Prüfer für jede Fahrgestellnummer: Hersteller, Land, Modelljahr, Prüfziffer, Modellcode
- Garage: jedes Auto wird an seiner VIN wiedererkannt, mit Verlauf aller Prüfungen und Kilometerstände
- Bauteilprüfungen (Modus 06) im Verlauf: die Garage zeigt, ob ein Wert auf seine Grenze zuläuft, lange vor der Warnlampe
- Suchläufe aller Steuergeräte je Auto gemerkt, mit Vergleich zweier Suchläufe: neue und verschwundene Fehlercodes, andere Software, anderes Steuergerät
![Fahrzeuge](docs/de/screenshot-vehicles.png)

**Gesundheitscheck mit einem Knopf**
- Liest Fehlerspeicher, Bereitschaftstests und Bauteilprüfung, beobachtet dann eine halbe Minute lang Gemisch, Temperatur, Lambdasonden und Ladespannung
- Punktzahl von 0 bis 100, jeder Abzug wird in einfachen Worten erklärt, mit dem nächsten Schritt
- Bereit für die AU? Welcher Test noch offen ist und wie man ihn fährt
- Prüfbericht als PDF zum Ausdrucken oder für die Werkstatt
![Gesundheitscheck](docs/de/screenshot-health.png)

**Fehlerspeicher**
- Gespeicherte, sporadische und dauerhafte Fehlercodes, bei mehreren Steuergeräten mit Absender (Motor, Getriebe)
- Rund 9.400 Normcodes (P, C, B, U) plus Herstellercodes für VAG, Ford, GM, Toyota, Honda, Nissan, Hyundai/Kia, Subaru und weitere; die Bedeutung eines P1-Codes richtet sich nach der erkannten Marke
- Je Code eine Ampel und die Frage, die alle zuerst haben: darf ich weiterfahren?
- Typische Ursachen, was man selbst prüfen kann, grobe Kostenklasse
- Das Auto in Durchsicht zeigt, wo das betroffene Bauteil sitzt
- Löschen mit klarer Warnung und automatischer Gegenprobe, Export als CSV
- Nach einer Reparatur fragt es, was es am Ende war. Die Antwort bleibt beim Auto, und wer will, teilt sie
![Fehlerspeicher](docs/de/screenshot-faults.png)

**Was soll ich jetzt tun?**
- Eine Seite, die alles, was Caruspex gefunden hat, in drei Schritte sortiert: sofort anhalten, bald in die Werkstatt, kann warten
- Zu jedem Punkt ein einfacher Satz, warum, eine grobe Kostenspanne und ein Zettel für die Werkstatt (Code, Steuergerät, Bereich, typische Ursachen)
- OBD kann nicht sehen, ob die Motorkontrollleuchte blinkt oder eine rote Warnleuchte brennt: zwei Kästchen fragen danach, und eine blinkende Leuchte mit Zündaussetzern setzt den Punkt auf "sofort anhalten"
![Was soll ich jetzt tun?](docs/de/screenshot-todo.png)

**Gebrauchtwagen prüfen**
- Für die Besichtigung vor dem Kauf: Stimmt die Fahrzeug-Identnummer im Auto mit den Papieren und dem Katalog überein, passt der Kilometerstand zwischen den Steuergeräten, wurden Fehler kurz vorher gelöscht (Strecke und Zeit seit dem Löschen)?
- Bereitschaftstests, gespeicherte Fehler, der Gesundheitscheck und bei E-Autos der Zustand des Akkus
- Eine Ampel, die Fragen an den Verkäufer und ein PDF für den Kauf
![Gebrauchtwagen prüfen](docs/de/screenshot-used-car.png)

**Röntgenansicht in 3D**
- Das verbundene Auto als drehbares Glasmodell: Motor oder Motoren, Getriebe, Tank oder Hochvoltakku, Auspuff, Kühler, die 12-V-Batterie und die OBD-Buchse, angeordnet nach Karosserie und Antrieb des erkannten Autos
- Jedes beim Durchsuchen gefundene Steuergerät sitzt dort, wo es meistens sitzt, verbunden über seine Datenleitungen (Antriebs- und Komfort-CAN); während Caruspex liest, wandern kleine Pakete zum gefragten Steuergerät
- Fehler lassen ihren Bereich aufleuchten und färben das zuständige Steuergerät rot, Live-Werte sitzen auf dem Bauteil, zu dem sie gehören, und "Auto prüfen" fliegt mit der Kamera zu jedem Befund. Ebenen lassen sich einzeln ausblenden
- Typische Maße für Karosserie und Baujahr, kein Abbild des genauen Modells: Konstruktionsdaten und Schaltpläne der Hersteller sind nicht frei verfügbar
![Röntgenansicht](docs/de/screenshot-xray.png)

![Autos und Motorräder des Katalogs in der Röntgenansicht](docs/xray-cars.png)

**Live-Werte**
- Alle Messwerte nach SAE J1979 bis PID C4, 145 PIDs mit über 300 Einzelwerten, nach Bereichen sortiert und durchsuchbar
- Darunter Kilometerstand, Gang, Öltemperatur, Kraftstoffdurchfluss, Drehmoment, Ladedruck, Abgastemperatur, Partikelfilter, AdBlue, NOx und Hybridakku, soweit das Auto sie liefert
- Mitlaufendes Diagramm, Aufzeichnung als CSV
- Kleinster, mittlerer und größter Wert je Messwert, dazu eigene Warnschwellen mit Meldung auf jeder Seite und Ton auf Wunsch
- Auf Wunsch fragt es alle 30 Sekunden nach vorläufigen Fehlern, solange Werte laufen, und meldet einen neuen Code sofort, oft schon bevor die Motorkontrollleuchte angeht
![Live-Werte](docs/de/screenshot-live.png)

**Messen**
- Bordcomputer: Verbrauch live und im Schnitt, Kosten, CO₂, Strecke und eine sanfte Bewertung des Fahrstils, auch bei Autos ohne eigenen Bordcomputer
- Fahrten vergleichen: zwei gespeicherte Fahrten nach Drehzahl, Tempo oder Last übereinander, zum Beispiel vor und nach einer Reparatur, deutliche Unterschiede zuerst
- Leistung: 0 bis 100, 80 bis 120, Viertelmeile und Bremsweg aus dem Tachosignal (nur auf abgesperrter Strecke)
- Batterie und Lichtmaschine: Ruhespannung, Einbruch beim Anlassen, Ladespannung mit und ohne Last, geführt in vier Schritten

**Prüfen**
- Bereitschaftstests mit Klartext, Freeze Frame, Fahrgestellnummer
- Bereitschaft auch für die aktuelle Fahrt (PID 41): welche Selbsttests auf dieser Fahrt fertig sind, welche noch laufen und welche das Auto diesmal abgeschaltet hat (zu kalt draußen, Tank zu leer), neben dem Stand seit dem Löschen. Für jeden offenen Test, wie man fährt, damit er fertig wird, Kaltstart-Tests zuerst
- Bauteilprüfung aus Modus 06 mit Messwert und Grenzen, Zündaussetzer je Zylinder
- Steuergerätenamen, Kalibrierung und Prüfsummen aus Modus 09 je Steuergerät
- Adapter direkt ansprechen für ELM327-Rohbefehle

**Adaptertest**
- Echter ELM327 oder Nachbau? Fragt die Befehle der einzelnen Versionen ab, misst die Antwortzeit und sagt ehrlich, was daraus folgt
- Erkennt OBDLink und andere STN-Adapter
- Schreibt nichts in den Adapter
![Adaptertest](docs/de/screenshot-adapter.png)

**Jedes Kabel, jeder Weg ins Auto**

Caruspex erkennt selbst, was angesteckt ist und was das Auto spricht.

| Schnittstelle | Beispiele | Wie |
|---|---|---|
| ELM327 über USB, Bluetooth, Bluetooth LE, WLAN | günstige ELM327, Vgate, vLinker, Veepeak | serieller Anschluss, gekoppelt oder direkt per BLE, TCP |
| STN-Chips | OBDLink SX, EX, MX+, CX | wie ELM327, mit schnellerer Taktung |
| SAE J2534 PassThru | Tactrix OpenPort 2.0, Mongoose, VCX Nano, Scanmatik, Godiag, VAS 5054A im J2534-Modus | 64-Bit-Treiber des Herstellers, CAN mit ISO-TP in Caruspex |
| SLCAN / Lawicel | CANable, USBtin, CANUSB | serieller Anschluss, die automatische Suche findet sie |
| candleLight (Windows, macOS) | CANable, CANtact | direkt über USB, ohne Treiber |
| GVRET | Macchina M2 und A0, ESP32RET | serieller Anschluss oder WLAN, letzteres auch am Handy |
| SocketCAN (Linux) | PEAK PCAN-USB, Kvaser, CANable mit candleLight, CAN-Aufsätze für den Raspberry Pi | can0 und Co. |
| KKL-Kabel (VAG 409.1) | Kabel mit FTDI oder CP2102 | K-Line, KWP1281 und KWP2000 |
| ENET-Kabel | BMW und Mini ab F-Baureihe | HSFZ über Ethernet |
| DoIP-Kabel | viele Autos ab etwa 2016 | ISO 13400 über Ethernet |

Über alle laufen dieselben Funktionen: OBD-II und OBD über UDS, alle Steuergeräte über UDS, BMW-Adressierung, Mithören von Rundfunkwerten (Tesla), Aufzeichnen und Abspielen.

candleLight, GVRET und CAN über WLAN liefen bisher nur gegen simulierte Geräte, nicht mit echten.

![Verbinden](docs/de/screenshot-connect.png)

**Alle Steuergeräte über CAN (UDS)**
- Mit einem normalen ELM327 fragt Caruspex jedes Steuergerät einzeln: Motor, Getriebe, ABS, Airbag, Kombi, Klima und mehr, bei den meisten Autos ab etwa 2008
- Fehlerspeicher je Steuergerät mit Fehlerart (Kurzschluss, Unterbrechung, unplausibel ...), Teilenummer, Software- und Hardwarestand
- Adresslisten für VAG, BMW und Mini, Ford, Mazda, GM, Toyota, Nissan, Hyundai/Kia, Renault und PSA, für alle anderen ein Suchlauf über die üblichen Adressen
- BMW und Mini ab der F-Baureihe mit der BMW-eigenen Adressierung über 6F1, dazu ein Suchlauf über alle 160 Diagnoseadressen; Fehlercodes im BMW-Format wie in ISTA (z.B. 480A10)
- Löschen je Steuergerät mit Warnung

![Alle Steuergeräte](docs/de/screenshot-ecus.png)

**VW und Audi über KKL-Kabel (KWP1281 und KWP2000)**
- Drosselklappe anlernen: echte Grundeinstellung im Messwertblock 060 oder 098 (nur über KWP1281; über KWP2000 und TP 2.0 vorerst gesperrt, weil kein sicherer Weg belegt ist)
- Alle Steuergeräte durchsuchen, auch ABS, Airbag, Kombi und Komfort, mit Prüfbericht
- Anpassungskanäle lesen, bewusst nur lesend, und Stellglieddiagnose (schaltet echte Teile, startet erst nach Bestätigung)

**Herstellerwerte und eigene Werte**
- Akku von E-Autos: Akkugesundheit, Ladestand, Zellspannungen mit Spreizung, Temperaturen, für Hyundai Kona und Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf und Tesla Model 3 und Y (per Mithören am CAN-Bus); jeder Wert mit belegter Quelle
- Herstellerwerte für rund 640 weitere Fahrzeuge aus dem Projekt [OBDb](https://github.com/OBDb) (Akku, Reifendruck, Öl, Kilometerstand und mehr), automatisch für das erkannte Auto angeboten; jede Gleichung wird mit dem eigenen Decoder von OBDb gegengeprüft
- Eigene Messwerte im verbreiteten Torque-CSV-Format laden, mit vollständigem Rechner für die Torque-Gleichungen

![Batterie und Lichtmaschine](docs/de/screenshot-battery.png)

**Aufzeichnen und Abspielen**
- Eine Sitzung mit dem Auto in eine Datei aufzeichnen und später ohne Auto abspielen, hilfreich bei der Fehlersuche

**Ohne Auto und ohne Adapter**
- Eingebautes Demo-Auto: es fährt, wärmt sich auf, hat ein paar Fehler gespeichert und spricht wie ein echter ELM327 über CAN
- Fehlercode-Lexikon mit allen Codes, filterbar nach Marke

**Bedienung**
- Neue Oberfläche im Stil von Odysync: ruhig, dunkel, mit weichen Übergängen
- Verbinden Schritt für Schritt, mit automatischer Suche über alle Anschlüsse und, wenn es nicht klappt, einer kurzen Checkliste für diese Art von Verbindung (Treiber, Kopplung, Zündung, Bitrate, Nachbau-Adapter) mit dem, was Caruspex schon herausgefunden hat
- Einsteiger- und Profi-Modus: Einsteiger sehen die Seiten für den Alltag, die Werkstatt-Werkzeuge (KKL, Anpassung, Rohbefehle, Adressen) erscheinen im Profi-Modus
- 20 Sprachen für Oberfläche und alle Fehlertexte: Deutsch, Englisch, Spanisch, Französisch, Portugiesisch, Italienisch, Niederländisch, Polnisch, Tschechisch, Russisch, Ukrainisch, Türkisch, Arabisch (von rechts nach links), Hebräisch, Chinesisch (vereinfacht und traditionell), Japanisch, Koreanisch, Hindi und Indonesisch. Folgt der Systemsprache, umschaltbar in den Einstellungen, Einstellungen wirken sofort
- Aktualisiert sich selbst: beim Start fragt die App nur GitHub nach dem neuesten Release, sonst nichts (keine Daten über dich oder das Auto). Eine neuere Version wird von den GitHub-Releases geladen und nur installiert, wenn ihre Signatur zu einem der beiden eingebauten Schlüssel passt, dann startet Caruspex neu; vorher fragt es, außer "Updates automatisch installieren" ist an. Beides ist in den Einstellungen abschaltbar

## Welche Autos

Jedes Fahrzeug mit OBD-II oder EOBD, in Europa also Benziner ab Baujahr 2001 und Diesel ab 2004, in den USA ab 1996. Dazu ältere VW, Audi, Seat und Skoda ab etwa 1990 über das KKL-Kabel. Welcher Weg bei einem bestimmten Auto geht, steht auf der Seite Fahrzeuge.

| Epoche | Bus | Beispiele |
|---|---|---|
| bis etwa 1995 | herstellereigen | VAG mit KKL über die 2x2-Stecker, sonst nur Werkstattgeräte |
| 1996 bis etwa 2003 | K-Line (ISO 9141-2, KWP2000) | Audi A2, Golf IV, Toyota, Renault |
| ab etwa 2004 | CAN (ISO 15765-4) | Audi A4 B7, Golf V, moderne Japaner |
| USA bis etwa 2005 | J1850 PWM und VPW | Ford, Chevrolet |
| neueste Autos | OBD über UDS (SAE J1979-2) | in den USA ab Modelljahr 2027 Pflicht, bei manchen neueren Autos schon jetzt; wird erkannt und automatisch übersetzt |
| BMW und Mini ab F-Baureihe | ENET (HSFZ über Ethernet) oder D-CAN mit 6F1-Adressierung | alle Steuergeräte |
| viele Autos ab etwa 2016 | DoIP (ISO 13400) mit DoIP-Kabel | OBD über Ethernet, automatisch gefunden |
| Tesla Model 3 und Y | kein OBD: CAN-Rundfunk | Akku, Zellen, Temperaturen, Tempo, Kilometerstand per Mithören (Adapterkabel hinten an der Mittelkonsole, nicht an der Diagnosebuchse) |

Reine Elektroautos müssen kein OBD-II für die Abgasüberwachung anbieten. Manche antworten trotzdem teilweise; bei Autos ganz ohne Antwort, aber mit Verkehr auf dem Bus, verbindet sich Caruspex zum Mithören und liest, was die eingebauten Pakete kennen (bisher Tesla Model 3 und Y).

## Welcher Adapter kann was

- Jeder **ELM327**-kompatible Adapter (USB, klassisches Bluetooth nach dem Koppeln direkt über RFCOMM unter Windows und Linux oder über seinen COM-Port, **Bluetooth LE** wie Vgate iCar Pro BLE, vLinker, OBDLink CX oder Veepeak BLE ohne Koppeln, oder WLAN)
- Ein **ENET-Kabel** für BMW und Mini ab der F-Baureihe (Caruspex findet das Auto im Netzwerk und liest alle Steuergeräte über Ethernet, ohne Adapterchip; Codieren und Flashen bleiben bei E-Sys, ISTA oder den Tuning-Werkzeugen)
- Jedes **KKL-Kabel nach VAG 409.1**. Adapter mit FTDI- oder CP2102-Chip sind auf der K-Line deutlich zuverlässiger als die ganz billigen Klone, für KWP1281 sollte es ein echter FTDI FT232RL sein.
  Auch am Android-Handy mit einem OTG-Adapter, dort nur zum Auslesen (neu in 0.36, noch an keinem Auto erprobt).
- Der Open-Source-**OpenDIAG-Adapter** (ESP32-S3): ELM327 über USB und Bluetooth LE sowie sein J2534-Treiber. Firmware in [opendiag-firmware](https://github.com/maximus64/opendiag-firmware), Platine in [opendiag-hardware](https://github.com/maximus64/opendiag-hardware). Über USB und Bluetooth LE an Autos getestet, über J2534 noch nicht.

Nicht kompatibel sind herstellereigene Interfaces wie Delphi DS150E, Autocom oder VAS 5054A. Die sprechen kein ELM327, sondern ihr eigenes Protokoll.

Was womit geht, ist der Punkt, an dem die meisten Diagnoseprogramme schwammig werden, deshalb hier deutlich:

| Funktion | ELM327 | KKL 409.1 |
|---|---|---|
| Motorfehler lesen und löschen | ja | ja |
| Live-Werte, Freeze Frame, Bereitschaftstests | ja | ja |
| ABS, Airbag, Kombi, Komfort | über CAN, ab etwa 2008 | ja |
| Messwertblöcke der Herstellerdiagnose | **nein** | ja |
| **Drosselklappe anlernen** | **nein** | ja |

Der Grund ist kein Softwareproblem: KWP1281 ist ein Blockprotokoll, bei dem jedes einzelne Byte von der Gegenstelle mit seinem Einerkomplement quittiert wird. Die Firmware eines ELM327 kennt nur ganze Anfragen und Antworten und kann diesen Takt nicht abbilden. Ein KKL-Kabel reicht die K-Leitung roh durch, dort spricht Caruspex das Protokoll selbst, inklusive der 5-Baud-Weckadresse, die Bit für Bit von Hand getaktet wird.

### Zwei VAG-Protokolle, automatisch erkannt

Auf der K-Leitung sprechen VAG-Steuergeräte je nach Baujahr zwei verschiedene Sprachen. Der Audi A2 liegt genau auf der Grenze:

| Protokoll | Typisch für | Grundeinstellung |
|---|---|---|
| KWP1281, Blockprotokoll | 1.4 mit Saugrohreinspritzung | eigener Befehl (Block 0x28) |
| KWP2000, ISO 14230 | 1.6 FSI mit Bosch MED | vorerst gesperrt, kein sicherer Weg belegt |

Welches gefahren wird, verrät das Steuergerät nach der Weckadresse über seine beiden Schlüsselbytes. Caruspex liest sie und richtet sich danach, ohne dass man etwas einstellen muss. Anpassungskanäle und Stellglieddiagnose gibt es bisher nur auf dem KWP1281-Weg; auf dem anderen sagt die Software das offen, statt still zu scheitern.

Getestet ist das gegen nachgebaute Steuergeräte in `crates/caruspex-protocols/tests/common/`, die den byteweisen Takt echt nachspielen.

VW, Audi, Seat und Skoda von etwa 2004 bis 2012 sprechen VW TP 2.0 über CAN. Die App erreicht dort alle Steuergeräte über eine rohe CAN-Schnittstelle (J2534, SLCAN, SocketCAN, PCAN, Kvaser). Das Kommandozeilenprogramm (`caruspex_cli tp20`) kann es auch mit einem ELM327- oder STN-Adapter, nur lesend. Geprüft ist das bisher gegen nachgebaute Steuergeräte, nicht am Auto.

<!-- tested -->
## Geprüft mit

Was mit Caruspex bisher wirklich ausprobiert wurde, ehrlich aufgelistet. Alles andere ist nach den Normen gebaut und gegen nachgebildete Steuergeräte, falsche Gateways und falsche Treiber getestet, aber noch nicht am echten Auto.

| Auto | Schnittstelle | Geht | Noch offen | Version, Bericht |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | Live-Werte, Prüfbereitschaft und Fehler über OBD (das Auto meldet keine Fahrgestellnummer) | geändert in 0.34.1, am Auto noch nicht bestätigt | 0.34.0, [#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • Fahrgestellnummer, Prüfbereitschaft und Fehler über OBD<br>• Fehler gelesen: Motor, ABS, Airbag, Klimaanlage, Kombiinstrument, Wegfahrsperre, Komfortsystem | mit einem eigenen Build des Melders probiert, noch nicht mit einer Veröffentlichung | 0.40.0, [#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | Fahrgestellnummer, Prüfbereitschaft und Fehler über OBD | einzelne Steuergeräte | 0.29.0, [#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | KKL-Kabel, VAG 409.1, FTDI FT232R | • Fehler gelesen: Motor, ABS, Airbag, Kombiinstrument<br>• antwortet: Wegfahrsperre<br>• Messwertblöcke | • nicht gefunden: Klimaanlage<br>• geändert in 0.30.0, am Auto noch nicht bestätigt | 0.29.0, [#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | KKL-Kabel, FTDI FT232R | • Fehler gelesen: Motor, ABS, Airbag, Kombiinstrument<br>• antwortet: Wegfahrsperre<br>• Messwertblöcke | • antwortet nur manchmal: ABS<br>• nicht gefunden: Klimaanlage<br>• geändert in 0.30.0, am Auto noch nicht bestätigt | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d)), [#72](https://github.com/SenseiIssei/Caruspex/issues/72), [#110](https://github.com/SenseiIssei/Caruspex/issues/110), [#133](https://github.com/SenseiIssei/Caruspex/issues/133), mit Protokoll |
| BMW i4 G26 | ENET-Netzwerkkabel | • 28 Steuergeräte mit ihren Fehlern<br>• Hochvoltbatterie und Kilometerstand | OBD-Werte über dieses Kabel | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5)), [#117](https://github.com/SenseiIssei/Caruspex/issues/117), [#119](https://github.com/SenseiIssei/Caruspex/issues/119), mit Protokoll |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | Live-Werte, Prüfbereitschaft und Fehler über OBD (das Auto meldet keine Fahrgestellnummer) | einzelne Steuergeräte | 0.34.0, [#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | Live-Werte, Prüfbereitschaft und Fehler über OBD (das Auto meldet keine Fahrgestellnummer) |  | 0.34.0, [#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| Ford F-150, 2017, 2.7 EcoBoost | OBDLink MX+, Bluetooth | • Fahrgestellnummer, Prüfbereitschaft und Fehler über OBD<br>• 15 Steuergeräte mit ihren Fehlern |  | 0.41.0, [#713](https://github.com/SenseiIssei/Caruspex/issues/713) |
| Opel Combo E, 2020 | OpenDIAG, USB and Bluetooth LE | • Fahrgestellnummer, Prüfbereitschaft und Fehler über OBD<br>• Fehler gelesen: Motor, ABS | antwortet nur manchmal: ABS | 0.41.0, [#690](https://github.com/SenseiIssei/Caruspex/issues/690), [#692](https://github.com/SenseiIssei/Caruspex/issues/692) |
| Opel Zafira B, 2012 | OpenDIAG, USB and Bluetooth LE | Fahrgestellnummer, Prüfbereitschaft und Fehler über OBD | einzelne Steuergeräte | 0.41.0, [#687](https://github.com/SenseiIssei/Caruspex/issues/687), [#689](https://github.com/SenseiIssei/Caruspex/issues/689) |
| VW Golf IV, 2001, 1.6 (AZD) | KKL-Kabel, VAG 409.1, CH340 | • Fehler gelesen: Motor, ABS, Airbag, Klimaanlage, Kombiinstrument, Komfortsystem<br>• Fehler gelöscht: Motor, ABS, Airbag, Klimaanlage, Komfortsystem | • antwortet nur manchmal: Airbag, Klimaanlage<br>• mit einem eigenen Build des Melders probiert, noch nicht mit einer Veröffentlichung | 0.39.0, [#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| keins, Adaptertest ohne Auto | OBDLink mit dem Chip STN2232 | Chip, Firmware und Befehle erkannt |  |  |
|  | alle anderen Adapter und Schnittstellen |  | noch nicht am echten Auto getestet |  |

Caruspex am eigenen Auto ausprobiert? Bitte einen [Testbericht](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) schicken: Jeder Bericht kommt in diese Liste, nach Marke und Schnittstelle.
<!-- /tested -->

<!-- help -->
## Wobei man helfen kann

Caruspex ist ein Hobbyprojekt, an dem ich in meiner Freizeit arbeite. Manches kann ich allein nicht leisten, und jedes davon hilft allen, die Caruspex nutzen:

- **Am eigenen Auto ausprobieren.** Außer mit dem Demo-Auto ist fast alles bisher nur gegen nachgebildete Steuergeräte geprüft. Ein kurzer [Testbericht](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) mit Auto, Adapter und dem, was geklappt hat oder nicht, hilft am meisten. Besonders gesucht:
  - Autos mit K-Line, etwa aus dem VW-Konzern bis ungefähr 2005 oder BMW der E-Reihe, mit KKL- oder OBDLink-Kabel;
  - Diesel aus dem VW-Konzern: ob das Motorsteuergerät die erweiterte Diagnosesitzung für die Rußwerte zulässt, im Stand und während der Fahrt;
  - neuere Autos mit DoIP (VW MEB, Volvo, Mercedes mit MBUX): die Liste der Steuergeräte, die ein Suchlauf findet;
  - Elektroautos, vor allem Tesla Model S und X, BYD, Xpeng und NIO.
- **Einen Mitschnitt teilen.** In der App eine Sitzung aufnehmen und **Mitschnitt teilen** wählen: Das entfernt persönliche Daten und zeigt vorher, was bleibt; nichts verlässt den Rechner ohne eigenes Zutun. Mitschnitte zeigen genau, wie ein Auto antwortet, und so kann ich es unterstützen, ohne es hier zu haben.
- **Freie Quellen nennen.** Herstellerspezifische Fehlercodes (etwa von BMW, Opel, Renault, PSA und Volvo), die genaue Lage der OBD-Buchse und Werte für weitere Autos kommen nur aus Quellen hinein, die frei genutzt werden dürfen (CC0, CC BY, CC BY-SA, MIT oder gemeinfrei). Wer eine kennt, eröffnet bitte ein Issue mit dem Link. Auch der Hinweis, wo die Buchse im eigenen Auto sitzt, hilft.
- **Eine Übersetzung verbessern.** Caruspex spricht 20 Sprachen, und die meisten hat noch niemand mit dieser Muttersprache gegengelesen. Klingt etwas in einer Sprache seltsam, zeigt [translations/TRANSLATING.md](translations/TRANSLATING.md), wie es sich verbessern lässt.
- **Code.** Pull Requests sind willkommen, siehe [CONTRIBUTING.md](CONTRIBUTING.md).
- **Einen Kaffee ausgeben.** Caruspex ist kostenlos und bleibt es. Wer sich damit einen Gang in die Werkstatt gespart hat, kann es auf [GitHub Sponsors](https://github.com/sponsors/SenseiIssei), [PayPal](https://paypal.me/DevMercySF) oder [Ko-fi](https://ko-fi.com/senseiissei) unterstützen.

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## Herunterladen

Fertige Pakete liegen auf der [Release-Seite](https://github.com/SenseiIssei/Caruspex/releases):

| System | Datei | Hinweis |
|---|---|---|
| Windows 10 und 11, 64 Bit | `Caruspex-<version>-windows-x64-setup.exe` | Installiert ohne Administratorrechte und kann `caruspex_cli` in den Suchpfad legen. Eine installierte 0.8 wird an Ort und Stelle aktualisiert, die WebView2-Laufzeit kommt nur dazu, wenn sie fehlt |
| Windows 10 und 11, 64 Bit | `Caruspex-<version>-windows-x64.zip` | Zum Entpacken ohne Installation. Braucht die WebView2-Laufzeit, die Windows 10 und 11 schon mitbringen |
| macOS ab 13, Apple Silicon | `Caruspex-<version>-macos.dmg` | App in den Programme-Ordner ziehen |
| Linux, x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` und starten |
| Debian und Ubuntu, 64 Bit | `Caruspex-<version>-linux-amd64.deb` | Installieren mit `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |
| Android 8 und neuer (ARM, 64-bit) | `Caruspex-<version>-android-arm64.apk` | Die Datei öffnen und dem Browser einmal erlauben, unbekannte Apps zu installieren. Android fragt, weil die App nicht aus dem Play Store kommt. |
| Nur das Konsolenwerkzeug | `caruspex_cli-<version>-windows-x64.zip`, `caruspex_cli-<version>-linux-x86_64.tar.gz`, `caruspex_cli-<version>-macos.tar.gz` | Für Skripte und Server, ohne Oberfläche |

Die Pakete sind noch nicht signiert, darum fragt das System einmal nach. Windows: "Weitere Informationen", dann "Trotzdem ausführen". macOS: nach dem ersten Versuch Systemeinstellungen, Datenschutz & Sicherheit, "Dennoch öffnen".

## Was gebaut wird

Aus derselben Quelle entstehen auf jedem System zwei Programme:

| Ergebnis | Was es ist |
|---|---|
| `target/release/caruspex` bzw. `caruspex.exe` | die Anwendung mit der Tauri-Oberfläche (`tauri build` schreibt auch Installer und Bündel nach `target/release/bundle/`) |
| `target/release/caruspex_cli` bzw. `caruspex_cli.exe` | Konsolenwerkzeug auf demselben Kern, skriptbar |

Das Konsolenwerkzeug spricht Englisch. Verbunden wird mit `--demo` (das eingebaute Demo-Auto), `--tcp HOST[:PORT]`, `--port NAME [--baud N]`, `--enet HOST|auto`, `--can SPEC` oder `--replay DATEI`:

| Befehl | Was er tut |
|---|---|
| `read` | Fehlerlampe, Bereitschaft (seit dem Löschen und auf dieser Fahrt) und Fehlercodes, mit der Bedeutung für die Marke, wenn die VIN sie verrät |
| `vin` | VIN, was sie sagt (Hersteller, Land, Modelljahr, Prüfziffer), und das passende Auto aus dem Katalog |
| `freeze` | Alle Freeze Frames, einer je gespeichertem Fehler |
| `lifetime` | Strecke, Kraftstoff und Motorlaufzeit, seit das Auto neu war, wie sie neue Autos in der EU seit 2021 herausgeben müssen. Unbestätigt: Der Aufbau der Antwort wurde nur an einem Auto geprüft |
| `health` | Gesundheitscheck: Fehler, Bereitschaft, Modus 06 und eine Messreihe (`--seconds N`, sonst 15) |
| `probe` | Adaptertest: was der ELM327 wirklich ist, welche Befehle er kennt, Antwortzeiten |
| `uds` | UDS über CAN: Kennung und Fehlerspeicher jedes Steuergeräts (`--ids A,B,...` für eigene Adressen) |
| `custom` | Hersteller- und eigene Werte aus einem eingebauten Paket (`--pack NAME`) oder einer Torque-CSV (`--csv DATEI`), einmal |
| `log` | Live-Werte als CSV, Zeile für Zeile in eine Datei oder an die Standardausgabe (`--pids 0C,0D`, `--every MS`, `--seconds N`), mit gleich wenig Speicher nach einer Minute wie nach einem Tag |
| `pids` | Die Live-Werte, die das Auto anbietet (Modus 01), als CSV oder mit `--json` als JSON. In der CSV steht keine FIN |
| `live`, `info`, `clear`, `ecus`, `ports`, `kklcheck` | Live-Werte, VIN und erster Freeze Frame, Löschen, alles je Steuergerät, serielle Ports, Selbsttest des KKL-Kabels |
| `enet`, `interfaces` | Sucht BMW, Mini und DoIP-Autos im Netzwerk; listet die CAN-Schnittstellen dieses Rechners (J2534-Treiber, SocketCAN) |
| `mcp` | MCP-Server: KI-Programme wie Claude Desktop, Claude Code, VS Code oder Cursor lesen das Auto über Caruspex, siehe [docs/mcp.md](docs/mcp.md) |
| `version`, `help` | Version des Programms, die vollständige Liste der Befehle und Optionen |

Mit `--json` geben `read`, `clear`, `live`, `vin`, `health`, `probe`, `freeze`, `info`, `ecus`, `uds` und `custom` JSON für Skripte aus, `--record DATEI` zeichnet die ganze Sitzung mit dem Adapter für `--replay` auf, `--fast-timing` schaltet den Adapter auf aggressive adaptive Taktung, `--no-can` hält einen Toyota 4Runner von 2003 oder 2004 von CAN fern (schon ein Versuch kann seine Stabilitätskontrolle verstellen), `-v` schreibt jeden Adapterbefehl mit (zusammen mit `--json` nach stderr). `caruspex_cli help` zeigt alles.

```bash
target/release/caruspex_cli health --demo --json > health.json
```

## Pakete und Releases

`bash tools/package.sh` schreibt die Pakete des eigenen Systems nach `dist/`: unter Windows Installer und zwei Zips (der Installer braucht [Inno Setup 6](https://jrsoftware.org/isinfo.php)), unter macOS das dmg und das Archiv des Konsolenwerkzeugs, unter Linux das AppImage, das `.deb` und das Archiv des Konsolenwerkzeugs. `bash tools/smoke_test.sh` installiert oder öffnet sie danach wie ein Nutzer, startet beide Programme und entfernt sie wieder. Die CI macht beides bei jedem Lauf.

Ein Release entsteht aus einem Tag. `bash tools/release.sh <version>` bereitet es auf einem eigenen Zweig vor, ohne etwas zu pushen: Es setzt die Version in `Cargo.toml` und `app/package.json`, legt `changelog/<version>.md` an (Deutsch und Englisch), lässt Prüfungen, Tests, Pakete und Rauchtest laufen und erneuert die Bildschirmfotos der README (`tools/screenshots.sh de` und `tools/screenshots.sh en`). Nach dem Merge des Pull Requests `v<version>` taggen und den Tag pushen. Die CI baut alle drei Systeme und veröffentlicht das Release mit den Paketen und der Änderungsliste.

Die CI (`.github/workflows/build.yml`) prüft zuerst unter Linux Formatierung, erzeugte Tabellen, Übersetzungen, Oberflächen-Build und clippy und testet, paketiert und rauchtestet dann Windows, Linux und macOS. Ein zweiter Ablauf (`.github/workflows/data-check.yml`) sucht einmal im Monat nach neuen VIN-Codes, Fahrzeugen und DBC-Dateien an der Quelle und eröffnet ein Issue mit dem Neuen.

## Selbst bauen

Vorausgesetzt: die stabile Rust-Toolchain (Edition 2024, Rust 1.94 oder neuer), Node 26 mit npm und Python 3 für die Generatoren und die Übersetzungsprüfung. Unter Linux kommen die Systempakete dazu, die Oberfläche und Adapteranbindung brauchen (Namen für Debian und Ubuntu):

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

Windows braucht die C++-Werkzeuge von Visual Studio (Arbeitsauslastung "Desktopentwicklung mit C++" der [Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)) und die WebView2-Laufzeit (Teil von Windows 10 und 11), macOS die Kommandozeilenwerkzeuge von Xcode (`xcode-select --install`).

Die Abhängigkeiten der Oberfläche einmal holen, dann das Konsolenwerkzeug und die Anwendung bauen:

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app` startet die Anwendung mit Live-Neuladen zum Entwickeln. Die Oberfläche allein, ohne das Tauri-Fenster, läuft in einem normalen Browser mit dem eingebauten Demo-Auto:

```bash
npm --prefix app run dev
```

`http://localhost:5287/?demo` verbindet gleich mit dem Demo-Auto. Mit `?lang=de` wählt man die Sprache, mit `?theme=light` das helle Erscheinungsbild, zum Beispiel `?demo&lang=de&theme=light`. Ohne die Tauri-Hülle gibt es keinen Adapterzugriff, die Browser-Fassung kennt also nur das Demo-Auto.

### Serielle Rechte unter Linux

Damit der Adapter ohne `sudo` erreichbar ist:

```bash
sudo usermod -aG dialout $USER
```

Danach einmal ab- und wieder anmelden.

## Tests

```bash
cargo test --workspace
```

Rund 2.000 Tests laufen in wenigen Minuten, alle ohne Auto. Sie decken Antwort-Parser, Fehlercode-Dekodierung, Messwert-Umrechnung, Fahrzeugprofile und VIN-Decoder ab, die EOBD- und UDS-Dienste gegen das Demo-Auto, vollständige KWP1281- und KWP2000-Sitzungen gegen nachgebaute Steuergeräte, ENET (HSFZ) und DoIP gegen nachgebaute Gateways, SLCAN und den J2534-Weg gegen einen nachgebauten Treiber, Aufzeichnen und Abspielen sowie die Auswertung (Gesundheitscheck, Batterietest, Bordcomputer, Leistungsmessung). Die Tests des Konsolenwerkzeugs starten das gebaute `caruspex_cli` und vergleichen die Ausgabe mit den Vergleichsdateien in `crates/caruspex-cli/tests/golden/`. Die enthalten, was die frühere C++-Fassung für dieselben Befehle ausgegeben hat, jeder Unterschied zum alten Werkzeug fällt also auf.

Was die CI außer den Tests prüft:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

Die ersten beiden sind Formatierung und Lints. `tools/i18n_rust.py --strict` schlägt fehl, wenn ein Text des Kerns in den Übersetzungsdateien fehlt oder eine Übersetzung in einer der 20 Sprachen; der Oberflächen-Build prüft seine eigenen Texte genauso, wenn `I18N_STRICT=1` gesetzt ist. Die erzeugten Tabellen erneuern `python tools/gen_dtc.py`, `gen_vehicles.py`, `gen_ecus.py` und `gen_pids.py`; die CI schlägt fehl, wenn sie vom Eingecheckten abweichen.

## Ohne Auto ausprobieren

Am einfachsten über das eingebaute Demo-Auto: auf der Seite Verbinden "Demo-Auto" wählen, oder gleich so starten:

```bash
target/release/caruspex --demo
```

`caruspex --help` listet alle Optionen der Anwendung: `--tcp`, `--port`, `--bluetooth`, `--enet`, `--can`, `--replay`, `--report`, `--language`, `--theme`, `--page`, `--shot` und `--size`.

Der Python-Simulator spielt wahlweise den Audi A2 auf der K-Line oder ein CAN-Auto mit Motor und Getriebe:

```bash
python tools/mock_elm327.py --can
```

```bash
target/release/caruspex --tcp 127.0.0.1:35000
```

Das Konsolenwerkzeug läuft ebenso gegen den Simulator:

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

Für Bildschirmfotos und Dokumentation: `--page faults --shot bild.png --size 1440x920` öffnet eine Seite, macht nach ein paar Sekunden ein Bild des Fensters und beendet sich (`tools/screenshots.sh` macht den ganzen Satz).

## Aufbau

```
crates/caruspex-i18n/       Sprachen: Deutsch und Englisch im Code, die anderen 17 aus translations/
crates/caruspex-vehicles/   VIN-Decoder und Fahrzeugkatalog (Marken, Modelle, Generationen, Stecker, Busse)
crates/caruspex-data/       Fehlercodes, Messwerte, Steuergeräteadressen, Zuordnung Code zu Bauteil
crates/caruspex-link/       Wege zum Adapter (seriell, TCP, Bluetooth LE), ELM327-Treiber, Adaptertest
crates/caruspex-protocols/  EOBD, UDS, KWP2000 und KWP1281 (K-Line, Byte für Byte)
crates/caruspex-net/        BMW ENET (HSFZ), DoIP, SLCAN, GVRET, candleLight, SocketCAN, J2534 PassThru
crates/caruspex-record/     Aufzeichnen und Abspielen, eigene Werte (Torque-CSV, PID-Pakete), JSON-Schreiber
crates/caruspex-analysis/   Gesundheitscheck, Fahrzyklus-Hilfe, Bordcomputer, Leistung, Batterietest
crates/caruspex-demo/       Das eingebaute Demo-Auto: ein ELM327 mit simulierten Steuergeräten
crates/caruspex-local/      Die lokale Pipe oder der Socket, über den die App ihre Verbindung an caruspex_cli mcp verleiht
crates/caruspex-mcp/        Der MCP-Server für KI-Programme (caruspex_cli mcp)
crates/caruspex-cli/        Das Konsolenwerkzeug, mit seinen Vergleichsdatei-Tests
app/src/                    Die Oberfläche: React 19 und TypeScript (Seiten, Rahmen, Zustand, Bericht, i18n)
app/src-tauri/              Die Tauri-Anwendung: Fenster, Befehle, Updater, Kommandozeilenoptionen
translations/               Gemeinsame Übersetzungsdateien für Kern und Oberfläche, 20 Sprachen
data/                       Fahrzeugkatalog als CSV, von Hand gepflegt, dazu Quellen für Steuergeräte und PIDs
tools/                      Generatoren, Übersetzungsprüfung, Paket-, Release- und Bildschirmfoto-Skripte, Simulator
docs/                       Bildschirmfotos der README
packaging/                  Installer-Skript für Windows, Desktop-Datei für Linux, Info.plist für macOS
changelog/                  Änderungslisten je Version, Deutsch und Englisch
```

Der Kern kennt die Oberfläche nicht: Anwendung und Konsolenwerkzeug laufen auf genau demselben Code, betriebssystemabhängig sind nur die Anschlüsse in `caruspex-link` und `caruspex-net`.

Die Fehlercode-Datenbank wird erzeugt, nicht abgetippt. Viele EOBD-Codes folgen festen Familien, etwa pro Zylinder oder pro Lambdasonde. `tools/gen_dtc.py` rechnet die aus, nimmt die gepflegten Listen aus `tools/dtc/` dazu und schreibt `crates/caruspex-data/src/generated/*.rs`. Nach Änderungen an den Daten einmal laufen lassen:

```bash
python tools/gen_dtc.py
```

Genauso der Fahrzeugkatalog: die CSV-Dateien in `data/vehicles/` bearbeiten, dann

```bash
python tools/gen_vehicles.py
```

Für Steuergeräteadressen und PID-Pakete gibt es `tools/gen_ecus.py` und `tools/gen_pids.py`. Übersetzt wird nach [translations/TRANSLATING.md](translations/TRANSLATING.md); nach einem neuen Text im Code zeigt `python tools/i18n_rust.py`, was noch fehlt. Alle 20 Sprachen für Kern und Oberfläche liegen in denselben Dateien.

## Löschen: was dabei passiert

Modus 04 löscht Fehlerspeicher, Freeze Frame und die Bereitschaftstests. Direkt danach fällt eine Abgasuntersuchung durch, bis das Auto wieder ein paar vollständige Fahrzyklen gelaufen ist. Ein Code, dessen Ursache noch da ist, steht nach kurzer Fahrt wieder drin. Löschen ersetzt keine Reparatur.

<!-- people -->
## Mitwirkende

Code, Daten und Übersetzungen von:

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

Meldungen von echten Autos und Rechnern, die zu einer Korrektur geführt haben: [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## Sicherheit und Haftung

Caruspex ist ein freies Hobbyprojekt und kommt ohne jede Gewährleistung, so wie es die [MIT-Lizenz](LICENSE) sagt. Die Nutzung geschieht auf eigene Gefahr.

- Nie während der Fahrt bedienen. Eingerichtet wird im Stand; die Live-Werte kann ein Beifahrer im Blick behalten.
- Fehler löschen, Stellglieddiagnose und Grundeinstellungen lassen das Auto etwas tun. Caruspex fragt vor jedem davon nach; nur im Stand mit gesichertem Auto und nur an Fahrzeugen, an denen man arbeiten darf.
- Caruspex ersetzt keine Werkstatt. Ein Fehlercode nennt ein Symptom, nicht immer die Ursache. Bremsen, Airbags, Lenkung und alles, was für die Sicherheit zählt, gehören in fachkundige Hände.
- Löschen ist keine Reparatur. Gelöschte Fehler und zurückgesetzte Bereitschaftstests können eine Abgasuntersuchung oder Hauptuntersuchung scheitern lassen.
- Caruspex ändert weder Kilometerstand noch Wegfahrsperre, Schlüssel, Abgasreinigung oder Tachograph, und das Projekt nimmt keine Beiträge an, die das tun. Manipulationen an Kilometerzählern, Abgasreinigung oder Tachographen sind in vielen Ländern verboten.

## Marken

Namen von Fahrzeugherstellern, Modellen, Adaptern, Programmen und Normen (zum Beispiel Volkswagen, Audi, BMW, Mercedes-Benz, Tesla, OBDLink, ELM327, VCDS oder ISTA) sind Marken ihrer jeweiligen Inhaber. Sie stehen hier nur, um zu sagen, mit welchen Autos, Adaptern und Schnittstellen Caruspex arbeitet. Caruspex ist ein unabhängiges Projekt und mit keinem Fahrzeughersteller, Adapterhersteller oder Softwareanbieter verbunden, von keinem empfohlen und von keinem unterstützt. Die App und dieses Repository verwenden keine Logos dieser Firmen.

## Lizenz und Quellen

Der Code steht unter der MIT-Lizenz, siehe [LICENSE](LICENSE). Die Bibliotheken in den Programmen und ihre Lizenzen stehen in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); die App zeigt sie in den Einstellungen. In die Programme eingebaute Daten:

- Herstellerwerte für rund 640 Fahrzeuge, umgewandelt aus [OBDb](https://github.com/OBDb), wie OBDb unter CC BY-SA 4.0: getrennt vom Code in [data/obdb](data/obdb) mit der Lizenz und der Liste der Quellen ([ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)).
- CAN-Signale aus [opendbc](https://github.com/commaai/opendbc) (comma.ai) und [model3dbc](https://github.com/joshwardell/model3dbc), MIT-Lizenz ([data/opendbc](data/opendbc), [data/tesla](data/tesla)).
- Akkuwerte für Hyundai Ioniq und Kona, Kia e-Niro, Nissan Leaf und Renault Zoe nach OBDb (CC BY-SA 4.0, wie diese Pakete), dem [Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) und [evDash](https://github.com/nickn17/evDash) (beide MIT): [data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md)).
- Motorkennbuchstaben aus Wikipedia-Artikeln, CC BY-SA 4.0 ([data/engines](data/engines), mit Artikel und Version in jeder Zeile).
- Herstellerkennungen der FIN, geprüft an [NHTSA vPIC](https://vpic.nhtsa.dot.gov) (gemeinfrei) und [Wikidata](https://www.wikidata.org) (CC0); die Kennungen, die nur die [WMI-Liste auf Wikibooks](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) hat, stehen unter CC BY-SA 4.0 und liegen getrennt in [data/wmi](data/wmi). Modelle aus der FIN nach Zählungen in den offenen Fahrzeugregistern von Neuseeland (NZTA Waka Kotahi), Finnland (Traficom), der Ukraine (Innenministerium) und Spanien (DGT), CC BY; Rahmennummern von Autos für Japan zusätzlich aus den Listen des japanischen Verkehrsministeriums [MLIT](https://www.mlit.go.jp/jidosha/), bearbeitet, Public Data License 1.0.
- Fahrzeugmaße aus [Wikidata](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl), CC0.
- Chinesische, japanische und koreanische Namen der Marken und Modelle aus [Wikidata](https://www.wikidata.org), CC0; traditionelle und vereinfachte Schriftzeichen aus der [Unihan-Datenbank](https://www.unicode.org/reports/tr38/), Unicode License V3.
- Schriften unter der SIL Open Font License 1.1: JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)).
<!-- /legal -->
