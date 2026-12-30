<!-- en: b21ffc04 -->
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

- **Kurven.** Lege eine Kurve aus einer Vorlage an (Tankstand, Batterieladung, Temperatur oder Druck, eigener Sensor) und ändere ihre Einstellungen: den Namen der Tabelle, den Sensor der x-Achse mit Anfrage, Paket und Header, die Ausgabe-Einheit, ob die Kurve steigt oder fällt, einen optionalen Vertrauensbereich für Sensoren mit Totzonen, einen optionalen Fluss-Sensor, dessen Werte über die Zeit aufsummiert werden (Kraftstoffrate oder Batteriestrom), eine optionale Kapazität wie die Tankgröße und welche Aufzeichnungsarten die Kurve nutzt. Die Tankstand-Vorlage übernimmt die Tankstandsquelle und die Tankgröße des Autos. Die Sensoren einer Kurve, die schon Messdaten hat, lassen sich nicht ändern, damit keine Daten verschiedener Sensoren vermischt werden; lege stattdessen eine weitere Kurve an.
- **Datensammlung.** Das Sammeln beim Fahren und das Behalten der Rohwerte sind aus, bis du sie für eine Kurve einschaltest. Die Statuszeile sagt, ob gerade Daten gesammelt werden, und der Reiter zeigt, wie viel vom 8-MiB-Speicher des Autos belegt ist. Ist der Speicher voll, pausiert die Sammlung, und der Reiter bietet an, die Messdaten einer Kurve zu löschen.
- **Von Hand aufzeichnen.** Geführte gemessene Schritte: Starte eine Sitzung, warte, bis der Wert ruhig ist, übernimm den Startwert, gib eine gemessene Menge dazu, etwa die Liter an der Zapfsäule, und zeichne den nächsten ruhigen Wert auf, so oft wie nötig. Referenzpunkte: Warte, bis der Wert ruhig ist, und gib den bekannten wahren Wert ein. Beides geht auch, wenn das Sammeln beim Fahren aus ist. Dafür muss das gewählte Auto verbunden sein.
- **Gesammelte Daten.** Die Messdaten stehen nach Art geordnet da: Fahrten, beruhigte Stopps, gemessene Schritte und Referenzpunkte. Jede lässt sich ausschließen, wieder einbeziehen oder löschen. Die Daten einer Kurve lassen sich als JSON oder JSONL exportieren, was reicht, um selbst eine Kurve zu bestimmen und als Tabelle einzutragen.
- **Kurve berechnen.** Die Karte **Kurve berechnen und verwenden** zeigt die verwendete Tabelle und den berechneten Vorschlag als Kurvenbild, und für Kurven, deren Eingabe und Ausgabe dieselbe Einheit haben, auch ein Abweichungsbild (korrigierter Wert minus Sensorwert). Seine y-Achse reicht von -35 % bis +10 %, und ein Wert unter 0 bedeutet, dass die Anzeige mehr anzeigt als der korrigierte Wert. Teile des Bereichs ohne Daten sind gestrichelt gezeichnet. Die Karte zeigt die Zuverlässigkeit des Vorschlags als Zahl von 100 (gut, mittel oder vorläufig), wie viel vom Bereich Daten hat, und die geschätzte Kapazität, wenn es eine gibt. Wähle eine Berechnungsmethode unter denen, die die gesammelten Daten erlauben, oder lass sie auf automatisch, und drücke **Jetzt berechnen**. **Kurve am Ende jeder Fahrt berechnen** ist aus, bis du es einschaltest; dann berechnet das Ende jeder Fahrt im Hintergrund einen neuen Vorschlag. Ein Vorschlag ändert die verwendete Tabelle nie von selbst.
- **Kurve verwenden.** **Diese Kurve verwenden** fragt einmal nach, sagt, dass die Funktion experimentell ist, und schreibt den Vorschlag in die Tabelle der Kurve in der Garage. Eine Tabelle, die vorher da war, etwa eine von Hand eingetragene, bleibt als Kopie erhalten. **Verwerfen** verwirft den Vorschlag und lässt die verwendete Tabelle unverändert. **Zur vorigen Tabelle zurück** stellt die aufbewahrte Kopie wieder her, oder **Zum rohen Sensorwert zurück** entfernt die Tabelle, wenn es vorher keine gab. Wurde die Tabelle von Hand geändert, nachdem die Kurve verwendet wurde, wird vor dem Verwenden eines anderen Vorschlags, dem Zurückgehen und dem Löschen der Kurve nachgefragt; machst du weiter, bleibt die geänderte Tabelle unter einem Namen wie `fuel_level_saved_1` in der Garage erhalten. Löschst du eine verwendete Kurve, wird die Tabelle von vor der Kurve wiederhergestellt. Schlägt das Speichern fehl, ändert sich nichts.
- **Der Tankfüllstand 012F.** Solange eine Kraftstoffkurve verwendet wird, wird der Tankfüllstand 012F vom Sensor dieser Kurve gelesen und durch die verwendete Tabelle geschickt, sodass 012F den Anteil des vollen Tanks zeigt. Der Sensor ist der in der Kurve gespeicherte, etwa ein Herstellerwert, oder 012F selbst. Die für das Auto gespeicherten Werte werden nicht geändert. **Diese Kurve verwenden** wird abgelehnt, und nichts wird geschrieben, wenn ein Wert als Standardwert für den Tankfüllstand verwendet wird und einen anderen Wert liest als der Sensor der Kurve; die Meldung nennt diesen Wert. Wird ein solcher Wert später eingestellt, während die Kurve verwendet wird, zeigt 012F diesen Wert statt der Kurve, und die Karte **Kurve berechnen und verwenden** sagt, dass die verwendete Kraftstoffkurve nicht für 012F verwendet wird und warum. Die Karte sagt das auch, wenn der Sensor der Kurve nicht als Quelle für 012F gelesen werden kann, für das Auto ausgeschaltet ist oder nicht gelesen wird, wenn die Tabelle der Kurve nicht mehr in der Garage steht oder wenn eine andere verwendete Kraftstoffkurve die ist, der 012F folgt. **Zur vorigen Tabelle zurück** (oder **Zum rohen Sensorwert zurück**) stellt die aufbewahrte Kopie wieder her oder entfernt die Tabelle, wenn es vorher keine gab, und verwendet die Kurve nicht mehr für 012F. 012F wird dann wieder wie vorher gelesen: von dem Wert, der als sein Standardwert verwendet wird, von der für das Auto gefundenen Tankfüllstandsquelle oder vom eigenen 012F des Autos. Eine Kurve, die keine Kraftstoffkurve ist, etwa eine Batteriekurve, ändert 012F nicht.
- **Berechnung ohne App.** Das Kommandozeilenwerkzeug kann eine Kurve aus einer exportierten Datei ohne die App bestimmen: `caruspex_cli calibrate export.json`. Es gibt die bestimmte Tabelle und die Qualitätszahl von 100 aus. `--method` wählt die Methode, `--trusted-min` und `--trusted-max` ersetzen den Vertrauensbereich, `--json` gibt das Ergebnis als JSON aus, `--chart file.svg` schreibt die Kurven- und Abweichungsbilder, und `--animate file.html` schreibt eine Animation, wie sich die Kurve mit weiteren Messdaten ändert. `--reference curve.json` legt eine bekannte Kurve über die Bilder, nur auf dem letzten Bild der Animation, außer `--reference-all-frames` ist angegeben.

Beim Fahren zeichnet der Sammler den Sensorwert auf, bevor eine Kurve angewendet wird, und speichert kurze Abschnitte der Fahrt und, getrennt davon, Stopps, an denen sich der Wert beruhigt hat. Gespeicherte Messdaten enthalten kein Datum, keine Position und keine Fahrgestellnummer. Demo- und Wiedergabeverbindungen lesen oder schreiben nie die Kalibrierdaten eines Autos. **Alle Daten löschen** entfernt auch die Kalibrierdaten.

Die Sammlung läuft im Hintergrund der App, sobald das Auto verbunden ist, unabhängig davon, welche Seite geöffnet ist. Auf Android startet Caruspex bei aktiver Sammlung zusätzlich einen Vordergrunddienst mit einer lautlosen dauerhaften Benachrichtigung, damit beim Wechsel in eine andere App oder bei ausgeschaltetem Bildschirm weitergesammelt wird; der Dienst endet beim Trennen oder wenn die Sammlung ausgeschaltet wird. Android 13 und neuer fragen einmal nach der Benachrichtigungsberechtigung, damit die dauerhafte Benachrichtigung angezeigt werden kann. Ein gestarteter Fahrtcomputer hält den Dienst ebenso, und der Dienst läuft, solange die Sammlung oder der Fahrtcomputer ihn braucht. Die Einstellung **Im Hintergrund weiterlaufen** steuert den Dienst und ist standardmäßig eingeschaltet.
