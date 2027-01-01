<!-- en: 1b4bbed6 -->
# Datenschutz

Caruspex arbeitet auf deinem Gerät. Es gibt kein Konto, keine Cloud und kein Tracking.

## Was auf deinem Gerät gespeichert wird

| Was | Wann |
|---|---|
| Einstellungen | immer |
| Garage: Fahrgestellnummer, Prüfungen, Kilometerstand, Suchläufe, Fahrten, deine Notizen | nach dem Verbinden eines Autos |
| Kalibrierdaten: Messwerte der Geber, die du gewählt hast, ohne Datum, Ort und Fahrgestellnummer | nur wenn du es für ein Auto einschaltest |
| Mitschnitte, CSV-Dateien, Berichte | nur wenn du sie speicherst |
| Protokolldatei | nur wenn du sie einschaltest |
| Absturz- und Problemberichte | nur nach einem Absturz oder wenn du einen erstellst |

**Ablageort öffnen** in den Einstellungen zeigt den Ordner, **Alle Daten löschen** leert ihn.

## Was über das Internet geht

- **Die Update-Suche**, erst nachdem du Ja gesagt hast. Sie fragt GitHub nach der neuesten Version. Wie bei jeder Website
  sieht GitHub dabei deine IP-Adresse. Nichts über dich oder das Auto wird gesendet.
- Ab Version 0.42 gibt es eine weitere Anfrage, und nur, wenn man im Bordcomputer ein Land für den Spritpreis wählt. Dann lädt Caruspex höchstens einmal am Tag eine kleine Datei mit den Durchschnittspreisen aller Länder von seiner Website, die bei GitHub läuft. Das gewählte Land wird nicht mitgeschickt. GitHub sieht die IP-Adresse und die Version von Caruspex.
- **Ein Problembericht oder die Datei einer kompletten Prüfung**, nur wenn du auf **Anonym senden** oder **Datei senden**
  drückst. Sie gehen an meinen Server in Deutschland und werden dort spätestens nach 30 Tagen gelöscht, eine Kopie zum
  Beheben des Fehlers spätestens nach 180 Tagen. Der Server sieht deine IP-Adresse und speichert sie nicht.
- **Sonst nichts von selbst.** Knöpfe wie *Auf GitHub melden* öffnen nur deinen Browser.
- **Was war es am Ende?** bleibt auf deinem Gerät. Wenn du auf **Teilen** drückst, siehst du erst den Text. Dann schickst du
  ihn anonym an meinen Server oder öffnest GitHub oder dein Mailprogramm; diese beiden Wege sind nicht anonym. Eine
  Fahrgestellnummer steht nicht darin.
- **[KI-Programme](AI-programs.md)**, nur wenn du eines einrichtest: Caruspex gibt seine Antworten an dieses Programm, und die
  meisten schicken sie an den Hersteller der KI weiter. Die Fahrgestellnummer darin ist gekürzt.
- Adapter mit WLAN und Netzwerkkabel bleiben in deinem lokalen Netzwerk.
- Ab Version 0.42 fragt auch die iPhone-Version aus TestFlight, bevor sie nach Updates sucht. Für TestFlight gelten Apples Regeln.

## Bevor du etwas weitergibst

| Datei | Enthält |
|---|---|
| Testbericht | keine Fahrgestellnummer und kein Kennzeichen |
| Problembericht | die Fahrgestellnummer ohne ihre letzten sieben Stellen, keine Seriennummern, keine Adressen, dazu die Seiten und Knöpfe, die du benutzt hast |
| Geteilter Mitschnitt | die Fahrgestellnummer ohne ihre letzten Stellen, keine Uhrzeit |
| Prüfbericht, Sicherung der Garage, Protokolldatei | **die vollständige Fahrgestellnummer** |

Die vollständige Datenschutzseite steht auf der [Website](https://senseiissei.github.io/Caruspex/en/privacy.html).
