<!-- en: beef3d2d -->
# Berichte und Mitschnitte

## Prüfbericht

Der Bericht bringt Fahrzeug, Gesundheitscheck, Fehler, Bereitschaft, Freeze Frame und Bauteilprüfungen zu Papier, für dich
oder die Werkstatt.

- In der App: aus der Garage, während das Auto verbunden ist, oder am Ende einer Prüfung. Am Computer ist es ein PDF, am
  Handy eine HTML-Seite, die jeder Browser anzeigen und drucken kann.
- Aus dem Terminal: `caruspex_cli report --port COM5 report.pdf`
- Ein QR-Code kann eine Kurzfassung an ein anderes Handy übergeben. Von der Fahrgestellnummer zeigt sie nur Hersteller, Modell und Baujahr.

Der Bericht enthält die Fahrgestellnummer, weil eine Werkstatt sie braucht. Schau ihn dir an, bevor du ihn weitergibst.

## Testbericht

**Alles auslesen** auf der Startseite endet mit **Testbericht erstellen**. Er ist für das Projekt gedacht und lässt
Fahrgestellnummer und Kennzeichen weg. Du siehst zuerst den Text und entscheidest, ob du ihn kopierst, speicherst, per Mail
schickst oder veröffentlichst.

## Mitschnitte

Ein Mitschnitt enthält jeden Befehl und jede Antwort einer Sitzung. Er hilft, einen Fehler in Caruspex ohne dein Auto zu
finden.

1. Öffne unten das Protokoll und drück auf **Aufzeichnen**.
2. Mach, was aufgezeichnet werden soll, dann **Aufzeichnung beenden**.
3. **Mitschnitt teilen** erstellt eine Kopie für andere und zeigt, was darin bleibt.

| Aus der Kopie entfernt | Bleibt darin |
|---|---|
| die letzten Stellen der Fahrgestellnummer, Anschluss und Adresse des Adapters, die Uhrzeit, Seriennummern und Werkstattcodes | Anfragen und Antworten, Adaptertyp, Protokoll, Datum |

Ein Mitschnitt lässt sich auf der Seite **Verbinden** oder mit `--replay <file>` abspielen, in der App und in der
Kommandozeile.

## Das Protokoll

Das Protokoll zeigt, was Caruspex und das Auto miteinander reden. Fahrgestellnummer, Seriennummern und Adressen sind dort
verborgen, ein Bildschirmfoto verrät sie also nicht. **Kopieren** nimmt den ganzen Text mit, zum Beispiel für eine Frage auf
GitHub, und lässt auch den Namen des Adapters weg. Von der Fahrgestellnummer bleiben höchstens Hersteller, Modell und Baujahr.

Eine Protokolldatei, die du in den [Einstellungen](Settings.md) einschalten kannst, enthält alles. Stell sie nicht ins Netz.

## Werte als CSV

**Live-Werte** speichert CSV-Dateien, ebenso `caruspex_cli log`. **Fahrten vergleichen** liest beide.
