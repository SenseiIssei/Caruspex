<!-- en: ad612b92 -->
# Garage und Sicherung

Jedes Auto, das Caruspex gesehen hat, bekommt einen Eintrag in der **Garage**, erkannt an seiner Fahrgestellnummer. Alles
bleibt auf deinem Gerät.

## Was ein Auto hat

| Reiter | Was darin steht |
|---|---|
| Verlauf | jede Prüfung mit Punktzahl, Fehlern und Kilometerstand; eine Warnung, wenn der Kilometerstand gesunken ist |
| Service | was wann fällig ist, nach Strecke oder Zeit |
| Fahrten | die Fahrten des Bordcomputers |
| Tankbuch | Tankfüllungen; zwei volle ergeben den echten Verbrauch |
| Suchläufe | die letzten Suchläufe aller Steuergeräte und was sich dazwischen geändert hat |
| Bauteilprüfungen | wie nah die Selbsttests des Autos mit der Zeit an ihre Grenzen kommen |
| Hinweis | was du dir merken möchtest |

Ältere Autos, deren Steuergerät keine Fahrgestellnummer hat, lassen sich nicht wiedererkennen.

## Sicherung

1. **Garage sichern** speichert alles in eine JSON-Datei.
2. **Sicherung laden** fügt die Autos aus so einer Datei hinzu. Es wird nichts gelöscht.

So nimmst du deine Garage auch auf einen anderen Computer mit. Die Datei enthält vollständige Fahrgestellnummern und deine
Notizen, stell sie also nicht öffentlich ins Netz.

**Entfernen** löscht ein Auto mit seinem Verlauf. Das lässt sich nicht rückgängig machen.

## Wo die Dateien liegen

**Ablageort öffnen** in den Einstellungen öffnet den Ordner. Die Garage ist eine einzige Datei, `garage.json`. Wenn sie sich
nicht öffnen lässt, etwa weil ein Sicherungsprogramm sie festhält, sagt Caruspex das und versucht es erneut. Ist sie
beschädigt, bleibt die alte Datei erhalten.
