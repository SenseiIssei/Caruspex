# Datenschutz

Caruspex arbeitet auf dem eigenen Rechner. Es gibt kein Konto, keine Cloud und kein Tracking.

## Was gespeichert wird

Alles bleibt auf dem eigenen Rechner:

| Was | Wann | Wo |
|---|---|---|
| Einstellungen | immer | im Einstellungsordner des Systems (der Knopf **Ablageort öffnen** in den Einstellungen zeigt ihn) |
| Garage: VIN, Auto, Prüfungen, Kilometerstände, die letzten zehn Suchläufe aller Steuergeräte (Teilenummern, Software-Stände, Fehlercodes), die letzten zwanzig Ergebnisse der Bauteilprüfungen (Modus 06), der letzte funktionierende Weg zum Auto, woran sich Autos ohne VIN unterscheiden lassen (Seriennummer und Software der Steuergeräte), Adapter, die du einem Auto zugeordnet hast | nach dem Verbinden mit einem Auto | neben den Einstellungen im Datenordner von Caruspex |
| Was Caruspex ins Auto geschrieben hat (bisher nur beim Demo-Auto): Zeit, VIN, Teilenummer des Steuergeräts, alter und neuer Wert, Fehlercodes davor und danach | nur wenn du etwas schreiben lässt | im Ordner `writes` neben der Garage |
| Aufnahmen und CSV-Dateien | nur, wenn man sie startet | wo man sie speichert |
| Die letzten Minuten der Live-Werte, höchstens zehn | während man Live-Werte misst | nur im Arbeitsspeicher, bis zum nächsten Auto oder bis Caruspex geschlossen wird |
| Kalenderdatei mit den Serviceterminen: Name des Autos, Services mit ihren Notizen, ohne VIN | nur, wenn man sie speichert | wo man sie speichert |
| Protokolldatei | nur, wenn man sie in den Einstellungen einschaltet | am gewählten Pfad |
| Absturzberichte | nur, wenn Caruspex abstürzt | im Ordner `crash-reports` neben der Garage |
| Problemberichte | nur, wenn eine Meldung auf Internet warten muss, dazu die Nummern der gesendeten Meldungen | im Ordner `problem-reports` neben der Garage |
| Eigene Live-Werte | nur, wenn du eine Liste importierst | `custom_pids.csv`, `kept_values.json`, neben den Einstellungen |
| Testberichte des ersten KKL-Tests | nur, wenn man einen speichert | im Ordner `test-reports` im Einstellungsordner; FIN und Wegfahrsperrennummer werden gekürzt, außer man setzt das Häkchen |
| Kalibrierdaten eines Sensors | nur wenn man in der Garage eine Kurve anlegt | der Ordner `calibration` neben `garage.json`, ohne Datum, Ort und Fahrgestellnummer |

Jede dieser Dateien lässt sich jederzeit löschen. Auf dem Handy kann die Sicherung des Systems (Google, iCloud) eine Kopie enthalten.

## Was gesendet wird

Caruspex fragt bei jeder Installation, auch nach dem Update von einer älteren Version, einmal, ob es nach Updates suchen soll. Erst nach einem Ja fragt es bei GitHub nach, ob es eine neuere Version gibt, beim Start und danach alle sechs Stunden, solange es läuft. Dabei wird nichts über einen selbst oder das Auto mitgeschickt. Ohne ein Ja geht keine Anfrage an GitHub. Das lässt sich jederzeit in den Einstellungen unter **Fenster und Sprache** ändern. Sonst geht Caruspex nur ins Internet, wenn man einen Problembericht oder die Datei einer kompletten Prüfung sendet (siehe unten). Das Gespräch mit einem WLAN-Adapter, einem ENET-Kabel oder einem DoIP-Auto bleibt im lokalen Netz.

Ab Version 0.42 gibt es eine weitere Anfrage, und nur, wenn man im Bordcomputer ein Land für den Spritpreis wählt. Dann lädt Caruspex höchstens einmal am Tag eine kleine Datei mit den Durchschnittspreisen aller Länder von seiner Website, die bei GitHub läuft. Das gewählte Land wird nicht mitgeschickt. GitHub sieht die IP-Adresse und die Version von Caruspex.

Nach Updates suchen nur die auf GitHub veröffentlichten Release-Builds; eine selbst gebaute Kopie tut das nie. Sucht Caruspex nach einem Update oder lädt eines herunter, sieht GitHub wie bei jedem Download die IP-Adresse des Computers und die Version von Caruspex; Caruspex selbst sendet und speichert darüber hinaus nichts, und niemand sonst, auch nicht das Projekt, bekommt das zu sehen. Dafür gilt die Datenschutzerklärung von GitHub. Updates kommen nur aus den Releases des Caruspex-Repositorys. Knöpfe wie **Auf GitHub melden** öffnen nur den Browser; was man dort absendet, entscheidet man selbst. Aus F-Droid installiert, fragt Caruspex nicht und sucht nie nach Updates: Die bringt F-Droid.

## iPhone und iPad

Caruspex fragt nach Bluetooth, um einen Bluetooth-LE-Adapter zu erreichen, und nach dem lokalen Netzwerk, um einen WLAN-Adapter zu erreichen. Nach dem Standort fragt es nie. Ab Version 0.42 fragt die Version aus TestFlight einmal, ob sie wie oben beschrieben bei GitHub nach neuen Versionen suchen darf. Sonst geht die App nur ins Internet, wenn man einen Problembericht oder die Datei einer kompletten Prüfung sendet, neue Versionen kommen über Apple. Wer eine Testversion über TestFlight installiert: Apple gibt Absturzberichte, Nutzungszahlen und das Feedback, das du sendest, an das Projekt weiter. Dafür gilt die Datenschutzrichtlinie von Apple.

## Android

Bis Android 11 lässt das System eine App Bluetooth-LE-Adapter nur mit der Standortberechtigung finden. Caruspex fragt nur deshalb danach und liest den Standort nie. Ab Android 12 fragt es stattdessen nach der Bluetooth-Berechtigung, die als nie für den Standort genutzt gekennzeichnet ist. Lehnt ein Adapter mit klassischem Bluetooth die Verbindung ab, sieht Caruspex nach, ob die App Torque installiert ist, weil sie den Adapter belegen kann. Das dient nur einem Hinweis auf dem Bildschirm.

## Problemberichte nur auf Wunsch

Klappt etwas nicht oder stürzt Caruspex ab, macht **Problem melden** einen Bericht auf dem eigenen Rechner: Version, System, Sprache, die offene Seite, der Fehler, die Art des Adapters und ob er verbunden ist, wie viele Steuergeräte und Codes gefunden wurden, das Protokoll, Marke, Modell und Baujahr des Autos und die letzten Anfragen ans Auto mit den Antworten. Dazu kommt mit Zeitangaben, welche Seiten geöffnet und welche Knöpfe gedrückt wurden und was das Programm gerade tat, aber nie, was man eingetippt hat. Herausgenommen werden die letzten sieben Stellen der VIN, Seriennummern, die Wegfahrsperrennummer, Adressen, der Name des Adapters, die Notizen aus der Garage und der Heimordner. **Was wird gesendet?** zeigt genau diesen Text. Man kann ihn kopieren, speichern oder auf GitHub melden, dort ist er öffentlich. Auf Android, dem iPhone und dem Mac steht auch darin, ob Caruspex Bluetooth nutzen darf. Bei einem Gerät mit Bluetooth LE stehen auch die technischen Nummern seiner Dienste darin, ohne seinen Namen und seine Adresse. Per E-Mail kann man ihn ebenfalls schicken, dann sieht das Projekt die eigene Mailadresse. Auf GitHub steht der Name des eigenen Kontos dabei.

**Auto komplett prüfen** liest alles einmal und schreibt jede Anfrage an Adapter und Auto mit Antwort und Zeit mit, auch wenn das Log ausgeschaltet ist. Daraus macht Caruspex eine Datei: dieses Log und einen Bericht wie oben, mit den Fehlercodes. Herausgenommen wird dasselbe. Das Fenster zeigt, was darin steht, und sie geht nirgendwohin, außer man drückt auf **Datei senden** oder speichert sie und gibt sie selbst weiter. Das ungereinigte Log wird gelöscht, sobald die Datei fertig ist, und die Datei beim Schließen des Fensters. Auf dem eigenen Gerät bleibt nur, was man gespeichert hat.

**Anonym senden** und **Datei senden** schicken den Bericht oder die Datei an den Server des Projekts, und zwar nur, wenn man darauf drückt. Den Server betreibt der Entwickler von Caruspex (SenseiIssei, dev@senseiissei.dev), er steht bei der IONOS SE in Deutschland. Berichte und Dateien liegen dort höchstens 30 Tage und werden dann gelöscht. Um einen Fehler zu beheben, kann eine Kopie auf den Rechner des Projekts kommen, auch die wird spätestens nach 180 Tagen gelöscht. Die Übertragung ist verschlüsselt. Dabei sieht der Server die IP-Adresse, hält sie zum Schutz vor einer Flut von Anfragen ein paar Minuten im Arbeitsspeicher und schreibt sie nirgends auf. Klappt das Senden gerade nicht, wartet ein Bericht höchstens 30 Tage auf dem eigenen Gerät und geht raus, sobald es wieder geht. Bis dahin lässt er sich in den Einstellungen unter **Meine Meldungen** löschen. Eine Datei wartet nicht. Die eigene Mailadresse steht nur im Bericht, wenn man sie selbst einträgt, weil man eine Antwort möchte. Dann ist der Bericht nicht mehr anonym.

Nach einer Reparatur fragt Caruspex, was es war. Die Antwort bleibt auf deinem Gerät. Drückst du auf **Teilen**, zeigt das Fenster den Text, bevor etwas rausgeht: den Fehlercode, die Art des Autos, das Teil und den Satz, den du geschrieben hast. Du kannst ihn anonym an den oben genannten Server senden oder GitHub im Browser oder eine Mail öffnen, von selbst wird nichts gesendet.

## Verantwortlich und deine Rechte

Verantwortlich für die Daten, die beim Projekt ankommen, ist:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex ist ein Hobbyprojekt einer Privatperson, kein Unternehmen.

**Rechtsgrundlage:** Berichte und Dateien verarbeite ich mit deiner Einwilligung (Art. 6 Abs. 1 Buchst. a DSGVO), die du mit dem Druck auf den Knopf gibst. Dass der Server die IP-Adresse kurz im Arbeitsspeicher hält, beruht auf dem berechtigten Interesse, ihn vor einer Flut von Anfragen zu schützen (Art. 6 Abs. 1 Buchst. f DSGVO). Du musst nichts senden, Caruspex funktioniert auch ohne.

**Deine Rechte:** Du kannst Auskunft über deine Daten verlangen, sie berichtigen, löschen oder einschränken lassen, sie in einem gängigen Format bekommen und der Verarbeitung widersprechen. Deine Einwilligung kannst du jederzeit für die Zukunft widerrufen. Schreib dafür an die Adresse oben und nenne die Nummer deines Berichts. Ohne die Nummer lässt sich ein anonymer Bericht niemandem zuordnen.

**Beschwerde:** Du kannst dich bei einer Datenschutz-Aufsichtsbehörde beschweren, zum Beispiel bei der an deinem Wohnort.

## KI-Programme (MCP-Server)

Ab Version 0.33 kann das Kommandozeilenprogramm `caruspex_cli` als MCP-Server für KI-Programme wie Claude Desktop arbeiten. Er läuft nur, wenn man ihn dort selbst einträgt. Caruspex sendet auch dabei nichts ins Internet, gibt seine Antworten aber an das KI-Programm, und die meisten dieser Programme reichen sie an den Anbieter der KI weiter.

In den Antworten stehen Fehlercodes, Messwerte, Marke, Modell und Baujahr des Autos, Teilenummern und eine gekürzte VIN. Die vollständige VIN und Seriennummern stehen nur darin, wenn man den Server mit `--full-ids` startet. Die Garage wird nie gelesen. Was der Anbieter der KI mit den Antworten macht, steht in seiner eigenen Datenschutzerklärung.

Die App kann diesem Server ihre Verbindung leihen, aber nur, wenn man in den Einstellungen **KI liest mit** einschaltet, und nur, bis man Caruspex schließt. Dann gehen dieselben Antworten an die KI, die VIN ist dabei immer gekürzt, auch mit `--full-ids`. Ein Zeichen in der Titelleiste zeigt, dass es an ist und was gerade gelesen wird. Die letzten 20 Abfragen stehen nur im Arbeitsspeicher.

## Mitschnitte ohne persönliche Daten teilen

Mitschnitte echter Autos helfen, Caruspex für mehr Autos besser zu machen. **Mitschnitt teilen** bereitet eine Kopie vor und zeigt genau, was bleibt und was rausgeht:

- **Entfernt**: die letzten Stellen der VIN (überall in der Datei), der Name des Anschlusses und die Bluetooth- oder Netzwerkadresse des Adapters, die Uhrzeit, Seriennummern und Werkstattcodes, die Nummern von Wegfahrsperre und Adapter.
- **Nie in einer Aufnahme**: Standort und Nutzerdaten.
- **Bleibt**: die Anfragen und Antworten, die Art des Adapters, das Protokoll und das Datum. Legt ein Hersteller eine Seriennummer an einer eigenen Stelle ab, kann sie noch in einer Antwort stehen.

Die Datei bleibt auf dem Rechner, bis man sie selbst speichert und an ein GitHub-Issue hängt. Hochgeladen wird nichts von selbst.

## Das Testprogramm

Das [Formular für Testberichte](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) fragt nach Auto, Baujahr, Motor und Adapter. Es fragt nur nach einer gekürzten VIN; nie die ganze VIN, das Kennzeichen oder den eigenen Namen dort eintragen.

## Caruspex Web

Caruspex Web läuft ganz im Browser. Die Seite lädt nur ihre eigenen Dateien von GitHub Pages; GitHub sieht dabei wie bei jeder Website die IP-Adresse. Der Adapter spricht nur mit dem offenen Tab, die Fehlercodes werden nirgendwohin geschickt, und über den Besuch hinaus wird nichts gespeichert: kein Konto, keine Cookies, keine Zählung. Die Sicherheitsrichtlinie der Seite sperrt Verbindungen zu jeder anderen Adresse. Gelöscht werden Fehlercodes nur nach Rückfrage.
