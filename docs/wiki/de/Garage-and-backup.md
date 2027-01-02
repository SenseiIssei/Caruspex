<!-- en: 8b2803c0 -->
# Garage und Sicherung

Jedes Auto, das Caruspex gesehen hat, bekommt einen Eintrag in der **Garage**, meistens erkannt an seiner Fahrgestellnummer.
Alles bleibt auf deinem Gerät.

## Was ein Auto hat

| Reiter | Was darin steht |
|---|---|
| Verlauf | jede Prüfung mit Punktzahl, Fehlern und Kilometerstand; eine Warnung, wenn der Kilometerstand gesunken ist |
| Service | was wann fällig ist, nach Strecke oder Zeit; **Für den Kalender** speichert die Termine als Datei für Handy oder Computer |
| Fahrten | die Fahrten des Bordcomputers |
| Tankbuch | Tankfüllungen; zwei volle ergeben den echten Verbrauch |
| Suchläufe | die letzten Suchläufe aller Steuergeräte und was sich dazwischen geändert hat |
| Bauteilprüfungen | wie nah die Selbsttests des Autos mit der Zeit an ihre Grenzen kommen |
| Hinweis | was du dir merken möchtest, die Größe des Tanks sowie Kraftstoff und Hubraum für den Bordcomputer |
| Kalibrierung | Kurven dieses Autos und die dafür gesammelten Messdaten |

## Autos ohne Fahrgestellnummer

Viele ältere Autos melden keine Fahrgestellnummer. Caruspex erkennt sie an anderen Dingen, zum Beispiel an der Seriennummer des
Motorsteuergeräts. Ist es sich nicht sicher, fragt es nach.

- **Auto ohne VIN anlegen** legt so ein Auto von Hand an.
- **Dieser Adapter bleibt fest in diesem Fahrzeug** bindet einen Adapter an ein Auto. Das hilft, wenn das Auto gar nichts meldet.
- War es das falsche Auto, bringt **Nicht dieses Fahrzeug: als neues Auto speichern** das in Ordnung.
- Wähle auf der Startseite das Modell. Fehlertexte und zusätzliche Werte richten sich dann danach, auch beim nächsten Mal.

## Sicherung

1. **Garage sichern** speichert alles in eine JSON-Datei.
2. **Sicherung laden** fügt die Autos aus so einer Datei hinzu. Es wird nichts gelöscht, und ein Auto, das in beiden steht,
   wird zusammengeführt. Bei einem Auto, das schon in der Garage steht, werden seine einzelnen Einstellungen aus der Sicherung wiederhergestellt: Name, Beschreibung, Notiz, Karosserie, Modell, eigenes 3D-Modell, Tankgröße und ihre Herkunft, Kraftstoff, Hubraum und Quelle des Tankstands. Anzeigetafeln, die Auswahl der Werte und Nachschlagetabellen werden Eintrag für Eintrag zusammengeführt: Einträge, die nur in der Sicherung sind, kommen hinzu, Einträge, die nur beim Auto sind, bleiben, und ein Eintrag, der in beiden ist, kommt aus der Sicherung. Aufzeichnungen wie Tankbuch und Fahrten werden zusammengeführt. Weicht eine wiederhergestellte Einstellung oder ein Eintrag ab, zeigt Caruspex die Änderungen und fragt, bevor es sie ersetzt. Abbrechen lädt nichts. Hat die Sicherung für eine Einstellung keinen gültigen Eintrag, behält das Auto seinen bisherigen Wert, und Caruspex sagt es dir.

So nimmst du deine Garage auch auf einen anderen Computer mit. Die Datei enthält vollständige Fahrgestellnummern und deine
Notizen, stell sie also nicht öffentlich ins Netz.

**Entfernen** löscht ein Auto mit seinem Verlauf. Das lässt sich nicht rückgängig machen.

## Wo die Dateien liegen

**Ablageort öffnen** in den Einstellungen öffnet den Ordner. Die Garage ist eine einzige Datei, `garage.json`. Wenn sie sich
nicht öffnen lässt, etwa weil ein Sicherungsprogramm sie festhält, sagt Caruspex das und versucht es erneut. Ist sie
beschädigt, wird sie nicht überschrieben, und die letzten drei Kopien bleiben erhalten.

## Kalibrierung

Manche Sensoren messen etwas, das mit dem Wert zusammenhängt, den man sehen möchte, und eine Kurve rechnet das eine in das andere um: die Stellung eines Tankgeber-Schwimmers in den Kraftstoff im Tank, die Batteriespannung in die Restladung oder die Spannung eines Temperatursensors in die Temperatur. `INTERP(expr:'name')` in einer Gleichung liest so eine Kurve aus einer benannten Tabelle des Autos, deren Punkte sonst von Hand in `garage.json` eingetragen werden müssen.

Der Reiter **Kalibrierung** eines Autos sammelt die Messdaten, aus denen sich so eine Kurve bestimmen lässt. Jedes Auto kann mehrere Kurven haben, gespeichert in `calibration/<car>/<curve>/` neben `garage.json`.

- **Kurven.** Lege eine Kurve aus einer Vorlage an (Tankstand, Batterieladung, Temperatur oder Druck, eigener Sensor) und ändere ihre Einstellungen: den Namen der Tabelle, den Sensor der x-Achse mit Anfrage, Paket und Header, die Ausgabe-Einheit, ob die Kurve steigt oder fällt, einen optionalen Fluss-Sensor, dessen Werte über die Zeit aufsummiert werden (Kraftstoffrate oder Batteriestrom), eine optionale Kapazität wie die Tankgröße und welche Aufzeichnungsarten die Kurve nutzt. Die Tankstand-Vorlage übernimmt die Tankstandsquelle und die Tankgröße des Autos. Die Sensoren einer Kurve, die schon Messdaten hat, lassen sich nicht ändern, damit keine Daten verschiedener Sensoren vermischt werden; lege stattdessen eine weitere Kurve an.
- **Datensammlung.** Das Sammeln beim Fahren und das Behalten der Rohwerte sind aus, bis du sie für eine Kurve einschaltest. Fahrten werden nur aufgezeichnet, als Rohwerte, für eine spätere oder externe Auswertung. Die Statuszeile sagt, ob gerade Daten gesammelt werden, und der Reiter zeigt, wie viel vom 8-MiB-Speicher des Autos belegt ist. Ist der Speicher voll, pausiert die Sammlung, und der Reiter bietet an, die Messdaten einer Kurve zu löschen.
- **Von Hand aufzeichnen.** Geführte gemessene Schritte: Starte eine Sitzung, warte, bis der Wert ruhig ist, übernimm den Startwert, gib eine gemessene Menge dazu, etwa die Liter an der Zapfsäule, und zeichne den nächsten ruhigen Wert auf, so oft wie nötig. Referenzpunkte: Warte, bis der Wert ruhig ist, und gib den bekannten wahren Wert ein. Beides geht auch, wenn das Sammeln beim Fahren aus ist. Dafür muss das gewählte Auto verbunden sein.
- **Gesammelte Daten.** Die Messdaten stehen nach Art geordnet da: relative Messungen (eine Änderung zwischen zwei Sensorwerten) und absolute Messungen (ein bekannter Wert bei einem Sensorwert). Jede lässt sich ausschließen, wieder einbeziehen oder löschen. Messungen, die ältere Versionen geschrieben haben, bleiben unverändert in der Datei, und der Reiter sagt, dass Messungen aus älteren Versionen nicht mehr verwendet werden. Die Daten einer Kurve lassen sich als JSON oder JSONL exportieren, was reicht, um selbst eine Kurve zu bestimmen und als Tabelle einzutragen.

Beim Fahren zeichnet der Sammler den Sensorwert auf, bevor eine Kurve angewendet wird, und schreibt Rohwerte der Fahrt, die für eine spätere oder externe Auswertung aufgezeichnet werden. Gespeicherte Messdaten enthalten kein Datum, keine Position und keine Fahrgestellnummer. Demo- und Wiedergabeverbindungen lesen oder schreiben nie die Kalibrierdaten eines Autos. **Alle Daten löschen** entfernt auch die Kalibrierdaten.

Die Sammlung läuft im Hintergrund der App, sobald das Auto verbunden ist, unabhängig davon, welche Seite geöffnet ist. Auf Android startet Caruspex bei aktiver Sammlung zusätzlich einen Vordergrunddienst mit einer lautlosen dauerhaften Benachrichtigung, damit beim Wechsel in eine andere App oder bei ausgeschaltetem Bildschirm weitergesammelt wird; der Dienst endet beim Trennen oder wenn die Sammlung ausgeschaltet wird. Android 13 und neuer fragen einmal nach der Benachrichtigungsberechtigung, damit die dauerhafte Benachrichtigung angezeigt werden kann. Ein gestarteter Fahrtcomputer hält den Dienst ebenso, und der Dienst läuft, solange die Sammlung oder der Fahrtcomputer ihn braucht. Die Einstellung **Im Hintergrund weiterlaufen** steuert den Dienst und ist standardmäßig eingeschaltet.

## Reserve unter leer

Die Tankanzeige steht auf leer, bevor der Tank leer ist. Caruspex merkt sich, wie viel danach höchstens noch kam. Beide Werte stehen im Notiz-Reiter des Autos, und eine Sicherung enthält sie. Nach einer Änderung der Tankanzeige bei leer oder der Quelle des Tankstands bitte prüfen, ob die Reserve noch stimmt.

Das ist keine Garantie. Das Auto kann früher stehen bleiben, und eine trocken laufende Kraftstoffpumpe geht kaputt. Rechtzeitig tanken.

## Grenzen der Tankanzeige

Oben oder unten im Tank steigt manche Tankanzeige nicht mehr oder ist nicht zuverlässig, und der angezeigte Tankstand sagt das nicht. Der Abschnitt für die Reserve im Notiz-Reiter des Autos hat zwei weitere optionale Werte:

- **Die Anzeige bleibt stehen bei … %**: Ab diesem Stand zeigt die optionale Kachel **Tankstand mit Unter-Leer** **> N %**, wobei N dieser Wert ist.
- **Zuverlässig ab … %**: Unter diesem Stand ist diese Kachel gelb und zeigt den Tankstand mit **?**.

Gib den Tankstand in Prozent so ein, wie du ihn siehst. Diese Werte funktionieren mit und ohne Kalibrierkurve. Bleibt ein Feld leer, zeigt die Kachel diesen Zustand nicht. Unter leer ist die Kachel rot. Die normale Kachel für den Tankstand bleibt, wie sie ist, und eine Sicherung enthält beide Werte.
