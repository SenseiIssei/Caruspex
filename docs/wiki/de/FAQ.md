<!-- en: 269796c5 -->
# Häufige Fragen

### Kostet Caruspex etwas?

Nein. Es ist freie Software unter der MIT-Lizenz, ohne Werbung, Konten oder bezahlte Extras.

### Welchen Adapter soll ich kaufen?

Für die meisten ein USB-ELM327 mit FTDI- oder CH340-Chip oder ein OBDLink. Für ein iPhone muss es Bluetooth LE, WLAN
oder der OBDLink MX+ sein. Siehe [Adapter wählen](Choosing-an-adapter.md).

### Geht es mit meinem Auto?

Mit fast jedem Auto, das OBD-II hat. Wie du mehr herausfindest, steht unter
[Fahrzeuge und Abdeckung](Vehicles-and-coverage.md).

### Wurde es an meinem Auto getestet?

Wahrscheinlich noch nicht. Die ehrliche Liste steht unter [Getestete Autos](Tested-cars.md).

### Kann Caruspex mein Auto beschädigen?

Lesen verändert nichts. Die wenigen Dinge, die etwas verändern, fragen vorher nach, siehe
[Sicherheit und Grenzen](Safety-and-limits.md).

### Kann es codieren, flashen, den Kilometerstand ändern oder Schlüssel anlernen?

Codieren kann diese Version nicht. Flashen, Kilometerstand und Schlüssel: nie, siehe [Was es nie
tut](Safety-and-limits.md#what-it-never-does).

### Gibt es eine App für das iPhone?

Sie ist im Test und noch nicht im App Store. Siehe [Handys und Tablets](Phones-and-tablets.md#iphone-and-ipad).

### Brauche ich das Internet?

Nein. Fehlertexte, Katalog und Rückrufe sind eingebaut. Nur die Update-Suche nutzt das Internet, und erst, nachdem du Ja
gesagt hast. Ein Problembericht geht nur raus, wenn du ihn sendest. Den Durchschnittspreis für Sprit holt Caruspex nur, wenn du im Bordcomputer ein Land wählst.

### Schickt Caruspex meine Daten irgendwohin?

Nicht von selbst, siehe [Datenschutz](Privacy.md).

### Kann eine KI mein Auto auslesen?

Ja, wenn du es selbst einrichtest. Was sie kann und wer die Antworten bekommt, steht auf [KI-Programme](AI-programs.md).

### Warum meldet mein Adapter Version 2.1 und versagt trotzdem?

Viele billige Adapter geben eine neuere Version vor, als sie sind. Die Seite **Adapter** zeigt, was deiner wirklich kann.

### Warum ist der Fehler nach dem Löschen wiedergekommen?

Weil seine Ursache noch da ist. Löschen ist keine Reparatur, siehe
[Fehler und was zu tun ist](Faults-and-what-to-do.md#clearing-faults).

### Kann ich den Adapter stecken lassen?

Besser nicht. Viele Adapter ziehen ständig Strom und können die 12-V-Batterie leeren, und einen offenen Bluetooth- oder
WLAN-Adapter können andere in der Nähe benutzen.

### Gibt es eine Version für den Browser?

[Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html) ist ein Prototyp für Chrome und Edge, der Fehlercodes
liest und löscht.

### Darf ich Caruspex in meiner Werkstatt oder in meinem eigenen Programm benutzen?

Ja, die MIT-Lizenz erlaubt es. Manche Daten haben eine eigene Lizenz, siehe
[Datenquellen und Lizenzen](Data-sources-and-licences.md).

### Wie kann ich helfen?

Mit einem [Testbericht](Tested-cars.md#add-your-car), einer besseren [Übersetzung](Translations.md), einer
[Fehlermeldung](Reporting-a-problem.md) oder [Code](Building-and-testing.md).
