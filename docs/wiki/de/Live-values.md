<!-- en: 185c0e02 -->
# Live-Werte

## Die Seite

**Live-Werte** (Profimodus) zeigt, was die Sensoren gerade messen. Caruspex fragt das Auto, welche Werte es hat, du siehst
also nur, was dein Auto anbietet.

<img src="../screenshot-live.png" alt="Live-Werte mit Diagramm" width="800">

- Hake Werte an, um sie in ein Diagramm zu zeichnen, den Rest kannst du durchsuchen oder filtern.
- Jeder Wert hat sein Minimum, seinen Durchschnitt und sein Maximum.
- **Eigene Warngrenzen**: Wenn ein Wert eine überschreitet, erscheint auf jeder Seite eine Meldung, auf Wunsch mit Ton.
- **Aufzeichnung speichern** speichert die Werte, **Werteliste speichern** speichert, welche Werte das Auto anbietet.
- Je weniger Werte gleichzeitig, desto schneller kommen sie. Autos an der K-Leitung sind von Haus aus langsam.

## Werte des Herstellers

Neben den Standardwerten gibt es Pakete für einzelne Marken und Modelle, zum Beispiel für Öltemperatur, Reifendruck oder
Batteriezellen. Die meisten stammen aus dem freien Projekt OBDb und werden von selbst angeboten, wenn dein Auto erkannt ist.

Manche Motoren geben einige Werte nur in ihrer *erweiterten Diagnosesitzung* heraus. Im Profimodus öffnet Caruspex sie nur,
um diese Werte zu lesen, kennzeichnet sie mit **Sitzung 03** und kehrt danach zurück. Das lässt sich in den Einstellungen
abschalten.

Du kannst auch eine Liste im CSV-Format der App Torque laden. Caruspex sendet daraus nur Zeilen, die **lesen**, und nur an
die üblichen Diagnoseadressen. Andere Zeilen lässt es weg und sagt warum.

## Anzeigetafeln

Deine eigenen Instrumente, bis zu sechs Anzeigetafeln je Auto. Jeder Wert kann eine Zahl, ein Rundinstrument, ein Balken
oder eine Linie seines Verlaufs sein. Vom Auto wird nur abgefragt, was auf dem Bildschirm ist.

## Fahrmodus

Große Werte, die du mit einem Blick erfasst. Der Fahrmodus kann alle 30 Sekunden auf neue Fehler achten und Warnungen mit der Stimme
des Geräts vorlesen. Die Windschutzscheiben-Anzeige spiegelt das Bild, für ein Handy, das nachts auf dem Armaturenbrett
liegt.

> Richte alles im Stand ein. Ein Beifahrer darf es bedienen, der Fahrer nie.

## Weitere Messseiten

| Seite | Was sie macht |
|---|---|
| Bordcomputer | Strecke, Verbrauch, Kosten und Fahrstil; die Fahrt wird in der Garage aufbewahrt |
| Leistung | Zeiten für 0 bis 100 km/h, 80 bis 120 km/h, 0 bis 60 mph, die Viertelmeile und das Bremsen, nur auf abgesperrten Strecken |
| Fahrten vergleichen | legt zwei aufgezeichnete Fahrten übereinander, zum Beispiel vor und nach einer Reparatur |
| Statistik | Minimum, Durchschnitt und Maximum der laufenden Messung |

Ein Verbrauch, den das Auto nicht selbst meldet, wird aus der Luftmasse berechnet und ist nur eine Schätzung.
