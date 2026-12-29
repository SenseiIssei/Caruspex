<!-- en: 3aa3fe46 -->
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
   wird zusammengeführt.

So nimmst du deine Garage auch auf einen anderen Computer mit. Die Datei enthält vollständige Fahrgestellnummern und deine
Notizen, stell sie also nicht öffentlich ins Netz.

**Entfernen** löscht ein Auto mit seinem Verlauf. Das lässt sich nicht rückgängig machen.

## Wo die Dateien liegen

**Ablageort öffnen** in den Einstellungen öffnet den Ordner. Die Garage ist eine einzige Datei, `garage.json`. Wenn sie sich
nicht öffnen lässt, etwa weil ein Sicherungsprogramm sie festhält, sagt Caruspex das und versucht es erneut. Ist sie
beschädigt, wird sie nicht überschrieben, und die letzten drei Kopien bleiben erhalten.
