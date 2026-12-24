<!-- en: f85ff12c -->
# Glossar

Die App hat auch ein Glossar, unter **Wissen**.

## Fehler

| Wort | Bedeutung |
|---|---|
| DTC | *Diagnostic trouble code*, auf Deutsch Diagnosefehlercode: ein Fehlercode wie P0301. Der erste Buchstabe ist der Bereich: P Antrieb, C Fahrwerk, B Karosserie, U Netzwerk. |
| Vorläufiger Fehler | Einmal gesehen und noch nicht bestätigt. Die Lampe ist noch aus. |
| Dauerhafter Fehler | Lässt sich nicht von Hand löschen. Das Auto entfernt ihn, wenn sein eigener Test wieder bestanden ist. |
| MIL | *Malfunction indicator lamp*: die Motorkontrollleuchte. |
| Freeze Frame | Die Werte in dem Moment, in dem ein Fehler auftrat. |
| Bereitschaftstests | Selbsttests der abgasrelevanten Teile. Nach dem Löschen beginnen sie von vorn und brauchen einige Fahrten. |
| Fahrzyklus | Eine Fahrt, in der das Auto seine Selbsttests abschließen kann. |
| Modus 06 | Die Ergebnisse der Bauteilprüfungen des Autos, mit Grenzen. |
| Verbrennungsaussetzer | Das Gemisch in einem Zylinder hat nicht gezündet. Eine blinkende Motorkontrollleuchte warnt davor, weil er den Katalysator zerstören kann. |

## Werte

| Wort | Bedeutung |
|---|---|
| PID | *Parameter ID*: die Nummer eines Live-Werts, zum Beispiel 0C für die Drehzahl. |
| STFT, LTFT | Kurz- und langfristiger *fuel trim*, die Gemischkorrektur: wie stark der Motor das Gemisch nachregelt, in Prozent. |
| Lambda | Das Verhältnis von Luft zu Kraftstoff. 1 ist ideal für einen Benziner. |
| SOC | *State of charge*: der Ladestand eines Akkus. |
| SOH | *State of health*, Gesundheitszustand: was von der ursprünglichen Kapazität des Akkus übrig ist, so wie das Auto es schätzt. |

## Auto und Netzwerk

| Wort | Bedeutung |
|---|---|
| ECU | *Electronic control unit*: ein Steuergerät, einer der vielen kleinen Computer im Auto. |
| VIN | *Vehicle identification number*: die Fahrgestellnummer mit 17 Zeichen. |
| OBD-II, EOBD | Der Diagnosestandard, den jedes neuere Auto erfüllen muss, und seine europäische Fassung. |
| CAN | Das Netzwerk, das die Steuergeräte verbindet. |
| CAN FD | Ein schnelleres CAN mit längeren Nachrichten. |
| K-Leitung | Ein langsamer einzelner Draht für die Diagnose in älteren Autos. |
| Gateway | Das Steuergerät zwischen der Diagnosebuchse und den anderen Netzen. |
| UDS | *Unified Diagnostic Services*: die Sprache moderner Steuergeräte. |
| KWP1281, KWP2000 | Ältere Diagnosesprachen, vor allem im VW-Konzern. |
| J1939 | Der Netzwerkstandard von Lastwagen und Bussen. |
| DoIP | Diagnose über ein Netzwerkkabel. |

## Adapter

| Wort | Bedeutung |
|---|---|
| ELM327 | Der Chip, oder eine seiner vielen Kopien, in den meisten billigen Adaptern. |
| STN | Der Chip in OBDLink-Adaptern, der mehr versteht als ein ELM327. |
| KKL-Kabel | Ein USB-Kabel mit direkter Leitung zur K-Leitung, auch VAG 409.1 genannt. |
| ENET-Kabel | Ein Netzwerkkabel für BMW und Mini. |
| J2534, PassThru | Ein Standard für die Treiber professioneller Interfaces unter Windows. |
| Bluetooth LE | *Low Energy*: das neuere Bluetooth ohne Koppeln und das einzige, das ein iPhone jeder App öffnet. |

## Werkstatt

| Wort | Bedeutung |
|---|---|
| Grundeinstellung | Das Steuergerät lernt die Endanschläge eines Teils, zum Beispiel der Drosselklappe. |
| Anpassung | Ein gespeicherter Korrekturwert in einem Steuergerät. Diese Version von Caruspex liest ihn nur. |
| Stellglieddiagnose | Das Steuergerät bewegt seine Teile nacheinander, damit du sie hören oder sehen kannst. |
| Codieren, Flashen | Die Konfiguration oder das Programm eines Steuergeräts ändern. Codieren kann diese Version nicht, flashen wird Caruspex nie. |
