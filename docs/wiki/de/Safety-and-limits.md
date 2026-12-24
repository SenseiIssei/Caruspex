<!-- en: b4c6cc36 -->
# Sicherheit und Grenzen

Caruspex ist ein freies Hobbyprojekt ohne jede Gewährleistung, wie die [MIT-Lizenz](../../LICENSE) sagt. Du benutzt es auf
eigene Gefahr.

## Regeln für dich

- **Bediene es nie während der Fahrt.** Richte es im Stand ein. Ein Beifahrer darf die Werte beobachten.
- Alles, was das Auto etwas tun lässt, machst du nur bei geparktem und gesichertem Auto und nur an Autos, an denen du
  arbeiten darfst.
- Caruspex ersetzt keine Werkstatt. Bremsen, Airbags und Lenkung gehören in geschulte Hände.
- Lass die Finger vom Hochvoltsystem von Elektroautos.

## Was Caruspex an einem Auto ändern kann

Alles andere liest nur.

| Was | Wo | Grenzen |
|---|---|---|
| Fehlercodes löschen | Fehlerspeicher, Steuergeräte, K-Line-Seiten | fragt vorher nach; ein einzelnes Steuergerät nur, wenn der letzte Suchlauf es gefunden hat |
| Stellglieddiagnose | KKL-Kabel | fragt vorher nach; nur Motor, Klimaanlage und Zentralelektrik; bewegt echte Teile |
| Grundeinstellung der Drosselklappe | KKL-Kabel | fragt vorher nach; nur beim Motor über KWP1281, nur die Blöcke 060 und 098 |

Das Kommandozeilenwerkzeug kann nur löschen, und zwar ohne Rückfrage, weil der Befehl die Entscheidung ist.

Von Hand getippte Befehle und Listen eigener Werte können nur lesen. Manche Werte brauchen die erweiterte
Diagnosesitzung, die Caruspex nur öffnet, um sie zu lesen, siehe [Live-Werte](Live-values.md#values-of-the-maker).

## Was diese Version nicht kann

Sie codiert keine Steuergeräte und schreibt keine Anpassungswerte.

## Was es nie tut

- Steuergeräte flashen oder in ihren Speicher schreiben
- Kilometerstand, Wegfahrsperre, Schlüssel, Airbag- und Unfalldaten, Fahrtenschreiber
- Bremsen oder Lenkung codieren
- die Abgasreinigung abschalten
- den geschützten Zugriff eines Steuergeräts umgehen, Zugangscodes sammeln oder erraten

Das wird sich nicht ändern, und Pull Requests, die es hinzufügen, werden geschlossen. Vieles davon ist in vielen Ländern
verboten.

## Grenzen des Ergebnisses

- Ein Fehlercode benennt ein Symptom, nicht immer die Ursache.
- Bedeutungen können aus einer einzigen Quelle stammen, dann sagt die App das.
- Die meisten Autos und Adapter sind noch nicht an einem echten Auto bestätigt, siehe [Getestete Autos](Tested-cars.md).
- Löschen ist keine Reparatur und kann die Abgasuntersuchung für eine Weile fehlschlagen lassen.
