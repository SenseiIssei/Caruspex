# Caruspex

Caruspex ist ein freies Diagnoseprogramm für Autos und Motorräder. Es läuft unter Windows, Linux und macOS, spricht 18 Sprachen und arbeitet mit den Adaptern, die man wirklich hat: dem billigen ELM327-Stecker, einem OBDLink, einem KKL-Kabel für ältere Autos aus dem VW-Konzern, einem ENET-Kabel für BMW und professionellen CAN-Interfaces.

![Die Übersicht mit Live-Anzeigen](screenshot-overview.png)

{{start}}

## Was es kann

- Liest und löscht Fehlercodes, erklärt sie in einfachen Worten und sagt, ob man weiterfahren darf.
- Zeigt Live-Werte: Temperaturen, Geschwindigkeit, Gemisch, Ladedruck, Batteriespannung und vieles mehr, als Zahl und als Kurve.
- Fragt alle Steuergeräte des Autos ab, nicht nur den Motor, soweit Auto und Adapter es zulassen.
- Prüft einen Gebrauchtwagen vor dem Kauf: Passt die VIN, stimmen die Kilometerstände überein, wurden kurz vorher Fehler gelöscht?
- Zeigt das Auto als Glasmodell, in dem Fehler und Werte dort aufleuchten, wo sie hingehören.
- Sagt, was als Nächstes zu tun ist: sofort anhalten, bald in die Werkstatt oder es kann warten.

## Wo anfangen

1. [Caruspex installieren](install.md).
2. Den [ersten Schritten](first-steps.md) folgen: erst das Demo-Auto ausprobieren, dann das eigene verbinden.
3. Den eigenen Adapter unter [Adapter und Schnittstellen](interfaces.md) nachschlagen.
4. Unter [Datenschutz](privacy.md) lesen, was Caruspex speichert und sendet. Kurz gesagt: Nichts verlässt den Rechner, außer man teilt es selbst.

> Caruspex liest überwiegend. Geschrieben wird nur nach Rückfrage: Fehlercodes löschen und, über das VAG-KKL-Kabel, der Stellglieddiagnose-Test und die Grundeinstellung der Drosselklappe (nur über KWP1281). Es codiert keine Steuergeräte, verändert nie den Kilometerstand und fasst die Wegfahrsperre nicht an.

## Ohne Installation

- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=de) liest und löscht Fehlercodes direkt im Browser, über einen ELM327-Adapter per USB oder Bluetooth LE. Es läuft in Chrome und Edge. Es ist ein Prototyp und wurde bisher nur gegen den Emulator von Caruspex getestet.
- Die [Fehlercode-Datenbank](https://senseiissei.github.io/Caruspex/de/dtc/index.html) erklärt über 3.400 allgemeine Codes, jeden auf einer eigenen Seite: Bedeutung, Dringlichkeit, häufige Ursachen und was man selbst nachsehen kann.

## Ehrlicher Stand

Caruspex ist nach den Normen gebaut und gegen nachgebildete Steuergeräte, falsche Gateways und falsche Treiber getestet. An echter Hardware bisher geprüft: ein OBDLink mit dem Chip STN2232, ohne Auto, und ein KKL-Kabel an einem Audi A6 C5 (2001), an dem Motor, ABS und Airbag geantwortet haben. Wer Caruspex am eigenen Auto ausprobiert, hilft mit einem [Testbericht](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): Jeder Bericht macht die Liste der geprüften Autos länger.
