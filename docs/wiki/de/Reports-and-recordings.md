<!-- en: 16e719f9 -->
# Berichte und Mitschnitte

## Prüfbericht

Der Bericht bringt Fahrzeug, Gesundheitscheck, Fehler, Bereitschaft, Freeze Frame und Bauteilprüfungen zu Papier, für dich
oder die Werkstatt.

- In der App: aus der Garage, während das Auto verbunden ist, oder am Ende einer Prüfung. Am Computer ist es ein PDF, am
  Handy eine HTML-Seite, die jeder Browser anzeigen und drucken kann.
- Aus dem Terminal: `caruspex_cli report --port COM5 report.pdf`
- Ein QR-Code kann eine Kurzfassung an ein anderes Handy übergeben.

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
| die letzten Stellen der Fahrgestellnummer, Anschluss und Adresse des Adapters, die Uhrzeit | Anfragen und Antworten, Adaptertyp, Protokoll, Datum |

Ein Mitschnitt lässt sich auf der Seite **Verbinden** oder mit `--replay <file>` abspielen, in der App und in der
Kommandozeile.

## Werte als CSV

**Live-Werte** speichert CSV-Dateien, ebenso `caruspex_cli log`. **Fahrten vergleichen** liest beide.
