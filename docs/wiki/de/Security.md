<!-- en: 1dedbbbb -->
# IT-Sicherheit

## Eine Sicherheitslücke melden

Bitte **nicht** in einem öffentlichen Issue. Nutze das
[vertrauliche Formular](https://github.com/SenseiIssei/Caruspex/security/advisories/new) auf GitHub. Nur ich sehe es. Deutsch
und Englisch sind in Ordnung. Was du schreiben solltest und wie es weitergeht, steht in der
[Sicherheitsrichtlinie](../../SECURITY.md).

Schwachstellen in Autos oder Adaptern sind Sache ihrer Hersteller.

## Was dich schützt

- Updates werden nur mit einer gültigen Signatur eines von zwei Schlüsseln installiert.
- Das Programm öffnet keinen Port zum Netzwerk und führt keinen Code aus Dateien oder aus dem Internet aus.
- Eigene Abfragen und getippte Befehle durchlaufen eine Liste, die nur Lesen durchlässt.
- Jede Version lässt sich [prüfen](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Die Abhängigkeiten werden bei jeder Änderung und jede Woche gegen öffentliche Listen bekannter Lücken geprüft.

## Was du tun kannst

- Lade nur von der [Release-Seite](https://github.com/SenseiIssei/Caruspex/releases) herunter.
- Öffne Mitschnitte, Wertelisten und 3D-Modelle nur von Leuten, denen du vertraust.
- Zieh den Adapter ab, wenn du fertig bist. Viele sind für jeden in der Nähe offen.
- Halte Caruspex aktuell. Nur die neueste Version bekommt Korrekturen.

## Der Cyber Resilience Act

Caruspex ist freie Software, wird nicht vermarktet und stammt von einer Privatperson. Nach meinem Verständnis dieses
EU-Gesetzes ist es deshalb kein in Verkehr gebrachtes Produkt, und dessen Pflichten gelten nicht. Viele davon erfülle ich
trotzdem. Es gibt keine CE-Kennzeichnung und kein Versprechen auf Unterstützung. Das ist keine Rechtsberatung.

| Dokument | Was darin steht |
|---|---|
| [Geltungsbereich](../cra/scope.md) | warum das Gesetz heute nicht gilt |
| [Risikobewertung](../cra/risk-assessment.md) | was schiefgehen könnte und was dagegen getan wird |
| [Anforderungen](../cra/requirements.md) | jede Anforderung und wo sie im Code steckt |
| [Unterstützung](../cra/support.md) | was du erwarten kannst und was nicht |
| [Nutzerinformationen](../cra/user-information.md) | die Angaben, die das Gesetz verlangt |
| [Notfallplan](../cra/incident.md) | die Schritte, wenn etwas passiert |
