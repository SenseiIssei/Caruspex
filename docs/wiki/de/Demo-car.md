<!-- en: cf380211 -->
# Demo-Auto

Das Demo-Auto ist in Caruspex eingebaut. Es ist ein nachgebildeter Adapter mit einem nachgebildeten Auto dahinter, sodass
sich jede Seite ohne Auto, Adapter oder Internet ausprobieren lässt.

## So startest du es

- In der App: **Verbinden**, dann **Demo-Auto**.
- Aus dem Terminal: `caruspex --demo` oder mit dem Kommandozeilenwerkzeug `caruspex_cli read --demo`.

## Was es nachbildet

- Einen modernen Benziner an CAN, der startet, im Leerlauf warm wird und dann eine Fahrt wiederholt: beschleunigen, rollen,
  bremsen, stehen.
- Ein Motor- und ein Getriebesteuergerät mit gespeicherten und vorläufigen Fehlern, Freeze Frame, Bereitschaft und
  Bauteilprüfungen.
- ABS, Airbag, Kombiinstrument und Klimaanlage, die nur über UDS antworten, wie in einem echten Auto.
- Löschen: Die Fehler verschwinden und die Bereitschaftstests fangen bei null an, genau wie in Wirklichkeit.
- Einen Lastwagen mit fünf Steuergeräten an SAE J1939.
- Für die KKL- und BMW-Seiten gibt es nachgebildete Autos in der Anschlussliste: einen Audi A2, einen BMW E46 und einen BMW
  E60.

Das Auto ist erfunden. Seine Fehler und Werte sagen nichts über irgendein echtes Modell.

## Für Entwickler

| Schalter | Was er macht |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` oder `obdlink-ex` | der Demo-Adapter antwortet wie ein OBDLink mit seinen Zusatznetzen |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | zieht nach dieser Zeit das Kabel, um zu sehen, wie eine verlorene Verbindung aussieht |

Eine echte Sitzung lässt sich auf dieselbe Weise abspielen, siehe [Mitschnitte](Reports-and-recordings.md#recordings).

## Die Uhr des Demo-Autos

Mit `--demo-clock` gestartet, lässt die App das Demo-Auto oder einen Mitschnitt auf einer Uhr laufen, die du steuern
kannst. Ohne die Option arbeitet die App wie bisher. Eine so gestartete Instanz bietet keine echten Adapter und keine
Netzwerkverbindungen an.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Das Fahrzeug oder der Mitschnitt wird mit `--demo-vehicle`, `--demo`, `--demo-pack` oder `--replay` gewählt, oder in
einer Startkonfigurationsdatei mit `--demo-config`. Nur dieses eine wird auf der Seite **Verbinden** angeboten. Es bleibt
beim Trennen im Speicher, sodass ein erneutes Verbinden denselben Lauf zur aktuellen Zeit fortsetzt.

Die Titelleiste zeigt die Laufzeit. Sie öffnet das Fenster zur Zeitsteuerung, das die Uhr anhält, solange es offen ist.
Das Fenster zeigt die Voreinstellung und die Zeiteinstellungen und bietet:

- das Tempo: ein Zahlenfeld, die Schaltflächen 0.25, 0.5, 1, 2 und 10 und **So schnell wie möglich**;
- **Anhalten** und **Fortsetzen**;
- Vorspulen um eine Zahl von Sekunden oder bis zu einer Laufzeit, wobei jedes Ereignis auf dem Weg ausgeführt wird;
- Springen um eine Zahl von Sekunden, das vorgeht, ohne die Ereignisse dazwischen auszuführen, und die Simulation verfälscht.

| Option | Was sie tut |
|---|---|
| `--demo-rate <r>` oder `--demo-rate max` | das Anfangstempo, oder so schnell wie möglich |
| `--demo-preset <name>` | eine von `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | wie der Simulator seine Antworten mit Zeitstempeln versieht |
| `--demo-app-processing real\|encoded\|zero` | gemessene, feste oder keine Zeit für die Verarbeitung in der App |
| `--demo-idle paced\|skip` | Leerlaufzeit abwarten oder direkt zum nächsten Ereignis gehen |
| `--demo-start-date <date>` | das Kalenderdatum der Laufzeit 0 |
| `--demo-script <file>` | Befehle des Testrahmens zu bestimmten Laufzeiten ausführen |
| `--demo-record-costs <file>` | die gemessenen Verarbeitungszeiten bei echter Verarbeitung in eine Datei schreiben |
| `--demo-log-scheduling` | das Planungsprotokoll des Simulators schreiben |
| `--demo-debug-clock-events` | nur zur Fehlersuche an der Uhr der App: jedes Uhrereignis senden. Sehr ausführlich und erzeugt viele Daten; standardmäßig aus |
| `--replay-pacing realtime\|fast` | die anfängliche Wiedergabe eines Mitschnitts |

Das Kommandozeilenwerkzeug führt dieselben Skripte des Testrahmens mit `caruspex_cli log --demo-clock --demo-script <file>` aus und zeichnet Kosten mit `--demo-record-costs <file>` auf. Es hat kein Fenster und lehnt Skriptbefehle ab, die das Bedienfeld für die Zeit steuern. Schlägt ein Skriptbefehl fehl, bricht das Kommandozeilenwerkzeug mit einem Fehler ab.

Normalerweise sendet die App keine `demo_clock`-Ereignisse. Die Oberfläche liest den aktuellen Zustand der Uhr
fünfmal pro Sekunde. Verwende `--demo-debug-clock-events` oder `"debug_clock_events": true` in der
Startkonfigurationsdatei von `--demo-config` nur, um herauszufinden, warum sich die Uhr falsch verhält. Dieser
Modus zur Fehlersuche erzeugt sehr viele Meldungen und viele Daten. Er ist standardmäßig aus. Das
Kommandozeilenprogramm akzeptiert dasselbe Konfigurationsfeld, schreibt aber keine Uhrereignisse.

Beim Abspielen eines Mitschnitts zeigt dasselbe Fenster die Nummer des Durchgangs. Wiedergabe in Echtzeit läuft mit
Tempo 1, schnelle Wiedergabe so schnell wie möglich, und jedes andere Tempo lässt sich wählen. Der Mitschnitt stellt die
Uhr nicht: seine Antworten werden auf der Laufzeit eingeplant, und wenn ein Durchgang endet, beginnt der nächste.

## Fahrzeugpakete

Statt des eingebauten Autos kann die Demo ein Fahrzeugpaket laden. Das ist eine JSON-Datei, die ein Auto beschreibt: Protokoll,
Steuergeräte, Werte, Fahrgestellnummer und Fehler. Gedacht ist das für Leute, die Caruspex testen oder darauf aufbauen.

Wähle auf der Seite **Verbinden** das Demo-Auto und dann in der Liste darunter das Paket. Das Feld **Startwert** nimmt eine Zahl
oder `random`. Derselbe Startwert wiederholt einen Durchlauf.

| Eingebautes Paket | Was es ist |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, keine Fahrgestellnummer, Tankstand nur über die eigene Abfrage des Herstellers |
| `j1850-vpw` | J1850 VPW mit Fahrgestellnummer und Tankstand |
| `iso9141-no-vin` | ISO 9141-2, keine Fahrgestellnummer, nur wenige Werte |
| `can29-two-units` | CAN mit 29 Bit, zwei Steuergeräte beantworten dieselbe Anfrage |
| `kwp-fast` | KWP2000 mit schneller Initialisierung |
| `multi-ecu-legacy` | J1850 VPW, die Antworten von zwei Steuergeräten stoßen zusammen |
| `refuel-and-disconnect` | zu festen Zeiten wird getankt und die Verbindung bricht ab |
| `intermittent-faults` | Fehler und Funkstille, die zufällig kommen |
| `wrong-fuel-sender` | CAN, ein Tankgeber, der bei wirklich 50 % einen Stand von 75 % meldet, mit Schwappen, und der Verbrauch unter 015E |

### Ein Paket ohne die Seite starten

| Kommandozeile | App | Was es bewirkt |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | lädt ein eingebautes Paket oder eine Datei |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | setzt den Startwert |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | behebt kleine Fehler im Paket und listet sie auf |

### Ein Paket aus deinem eigenen Mitschnitt

`caruspex_cli pack-from-recording <recording> -o <pack.json>` macht aus einem [Mitschnitt](Reports-and-recordings.md#recordings)
ein Paket, das wie das aufgezeichnete Auto antwortet.

- Fahrgestellnummer, Seriennummern, Werkstattcodes und Adressen werden durch erfundene ersetzt. Mit `--include-vin` bleiben sie.
- Die Zusammenfassung zeigt jeden ersetzten Wert neben dem Original. Behalte sie für dich.
- Eine vorhandene Datei wird nur mit `--force` ersetzt. Der Mitschnitt selbst wird nie verändert.

### Ein Paket schreiben

- **Werte** können fest sein, der eingebauten Fahrt folgen oder eine Rampe, eine Kurve, Stufen, eine Folge oder Rauschen sein. Eine
  `sequence` geht bei jedem Lesen weiter; mit `repeat` false bleibt sie bei ihrem letzten Wert.
- **Ereignisse** kommen zu einer festen Zeit (`at_s`), nach einer Zahl von Anfragen (`at_request`) oder zufällig
  (`chance_per_request`, `rate_per_minute`, begrenzt durch `cooldown_s`, `max_times`, `after_s` und `before_s`). Sie trennen die
  Verbindung, bringen ein Steuergerät zum Schweigen oder ändern seine Fehler.
- **Kollisionen**: Mit `collision` kommt eine Antwort als `data_error`, `garbled` oder `duplicate` an.
- **Nach einem Abbruch** durch ein Ereignis geht derselbe Durchlauf weiter, wenn du dich neu verbindest. Trennst du selbst oder
  wählst ein anderes Paket oder einen anderen Startwert, beginnt er von vorn.
- **Einen Durchlauf wiederholen**: Ereignisse, die nach der Zeit gehen, können auf einem langsameren Computer eine andere Anfrage
  treffen.
- **Grenzen**: Eine Datei hat höchstens 1 MB. Unbekannte Felder, Werte, die im Kreis aufeinander verweisen, und Ketten von mehr
  als 16 Werten werden abgelehnt. Jeder Fehler wird mit seiner Stelle genannt, zum Beispiel `signals.fuel.then[1].clamp`.
