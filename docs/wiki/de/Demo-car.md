<!-- en: 26a48e48 -->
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
| `random-drive-car` | CAN, ein Auto, dessen Fahrstrecke und Physik zufällig sind und als Formeln geschrieben sind |
| `tank-sim-random-van` | J1850 PWM, ein Transporter mit zufälligem Tank und Tankvorgängen und realistischem Rauschen; Kraftstoffstand nur über 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, derselbe Transporter mit geringem Rauschen |

### Ein Paket ohne die Seite starten

| Kommandozeile | App | Was es bewirkt |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | lädt ein eingebautes Paket oder eine Datei |
| `--demo-variant <name>` | | wendet eine benannte Variante des Pakets an (wiederholbar) |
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
- **Notizen (`note`)**: Jedes Objekt in einem Paket kann eine Zeichenkette `"note"` haben, einen Kommentar für Leute, die das Paket lesen. Sie wird nicht gespeichert, ändert nichts, während das Paket läuft, wird in der App nicht angezeigt und nicht übersetzt. Andere unbekannte Felder werden weiterhin gemeldet.
- Nach Konvention heißen Zwischensignale, die nicht zu dem gehören, was das Auto meldet, `tmp_<Teil>_...`, wobei `<Teil>` den Teil des Pakets nennt, zu dem sie gehören, etwa `tmp_trip_`, `tmp_tank_` oder `tmp_noise_`, und die Signale jedes Teils stehen in der Datei zusammen. Ein Zwischensignal, das nur eine Formel liest, wird beim Laden des Pakets in diese Formel eingesetzt.
- In `random-drive-car` sind `starts` (bisherige Motorstarts) und `litres_used` (seit Beginn des Durchlaufs verbrauchter Kraftstoff) zum Ansehen beim Testen da; nichts im Paket liest sie.
- **Grenzen**: Eine Datei hat höchstens 1 MB. Unbekannte Felder, Werte, die im Kreis aufeinander verweisen, und Ketten von mehr
  als 16 Werten werden abgelehnt. Jeder Fehler wird mit seiner Stelle genannt, zum Beispiel `signals.fuel.then[1].clamp`.
