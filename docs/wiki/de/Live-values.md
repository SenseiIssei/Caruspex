<!-- en: e05103cc -->
# Live-Werte

## Die Seite

**Live-Werte** (Profimodus) zeigt, was die Sensoren gerade messen. Caruspex fragt das Auto, welche Werte es hat, du siehst
also nur, was dein Auto anbietet.

<img src="../screenshot-live.png" alt="Live-Werte mit Diagramm" width="800">

- Hake Werte an, um sie in ein Diagramm zu zeichnen, den Rest kannst du durchsuchen oder filtern.
- Jeder Wert hat sein Minimum, seinen Durchschnitt und sein Maximum.
- **Eigene Warngrenzen**: Wenn ein Wert eine überschreitet, erscheint auf jeder Seite eine Meldung, auf Wunsch mit Ton.
- **Letzte Minuten speichern** hebt bis zu zehn Minuten im Nachhinein auf, auch wenn keine Aufzeichnung lief.
- **Aufzeichnung speichern** speichert die Werte, **Werteliste speichern** speichert, welche Werte das Auto anbietet.
- Je weniger Werte gleichzeitig, desto schneller kommen sie. Autos an der K-Leitung sind von Haus aus langsam.

## Alle Werte

**Alle Werte** zeigt alles, was dein Auto liefert, mit Name, Zahl und Einheit, im Vollbild. Der Knopf ist auf der Startseite, auch
im Einsteigermodus. Du musst vorher nichts auswählen.

- Gefragt wird nur nach den Werten, die gerade zu sehen sind. Wenn du scrollst, wandert das mit.
- Ein Wert, den das Auto dreimal hintereinander nicht liefert, verschwindet. Die letzte Zeile sagt, wie viele ausgeblendet sind,
  und **Noch einmal fragen** holt sie zurück.

Manche älteren Autos sagen, dass sie keine Werte haben, und senden doch ein paar. Caruspex fragt dann von selbst nach den
üblichen. An einem echten Auto ist dieser Weg noch nicht ausprobiert.

## Werte des Herstellers

Neben den Standardwerten gibt es Pakete für einzelne Marken und Modelle, zum Beispiel für Öltemperatur, Reifendruck oder
Batteriezellen. Die meisten stammen aus dem freien Projekt OBDb und werden von selbst angeboten, wenn dein Auto erkannt ist.

Manche Motoren geben einige Werte nur in ihrer *erweiterten Diagnosesitzung* heraus. Im Profimodus öffnet Caruspex sie nur,
um diese Werte zu lesen, kennzeichnet sie mit **Sitzung 03** und kehrt danach zurück. Das lässt sich in den Einstellungen
abschalten.

Du kannst auch eine Liste im CSV-Format der App Torque laden. Caruspex sendet daraus nur Zeilen, die **lesen**, und nur an
die üblichen Diagnoseadressen. Andere Zeilen lässt es weg und sagt warum.

So eine Liste kann Formeln mit Bedingungen, Texten, Summen und Mittelwerten mitbringen, siehe
[Equations](../equations.md) (Englisch). Eine Tabelle mit Punkten gleicht einen Geber aus, der ungleichmäßig anzeigt, zum
Beispiel den im Tank. Bei einem Wert, der über die Zeit summiert oder glättet, wählst du, ob er bei der nächsten Messung dieses
Autos dort weitermacht.

Der Knopf neben so einem Wert stellt ihn für dieses Auto ein: ganz ausschalten, bei jeder Messung mitlesen oder als
Standardwert verwenden. Gibt dein Auto den Tankfüllstand nicht auf dem üblichen Weg her, füllt dann dein eigener Wert die
Kachel, die Tafeln und den Bordcomputer. Ein Wert, der aus anderen berechnet wird, liest diese von selbst mit.

Eine Formel kann auch benutzen, was die Garage über das Auto weiß, zum Beispiel `car{TankCapacity}` für die Größe des Tanks. Alle
Namen stehen in [Equations](../equations.md) (Englisch).

## Wenn ein Geber falsch anzeigt

Bei manchen Autos steht die Tankanzeige auf halb voll, obwohl der Tank es nicht ist. Weißt du, welche Anzeige zu welcher Menge
gehört, rückt eine Tabelle mit Punkten das gerade. Caruspex kann solche Punkte beim Fahren und Tanken sammeln. Das ist aus, bis du
es für das Auto einschaltest, in der Garage unter [Kalibrierung](Garage-and-backup.md#calibration).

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
| Bordcomputer | Strecke, Verbrauch, Kosten und Fahrstil; die Fahrt wird in der Garage aufbewahrt. Kraftstoff und Hubraum sind für jedes Auto gespeichert |
| Leistung | Zeiten für 0 bis 100 km/h, 80 bis 120 km/h, 0 bis 60 mph, die Viertelmeile und das Bremsen, nur auf abgesperrten Strecken |
| Fahrten vergleichen | zeigt eine gespeicherte Fahrt mit ihren kleinsten und größten Werten oder legt zwei übereinander, zum Beispiel vor und nach einer Reparatur. In einer einzelnen Fahrt kannst du einem Moment mit **Stelle markieren** einen Namen geben, zu ihm zurückspringen und die Werte darum herum als Datei speichern |
| Statistik | Minimum, Durchschnitt und Maximum der laufenden Messung |

Ein Verbrauch, den das Auto nicht selbst meldet, wird aus der Luftmasse berechnet und ist nur eine Schätzung.
