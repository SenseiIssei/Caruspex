<!-- en: b14d2a6e -->
# Caruspex

**Caruspex liest aus, was dein Auto gespeichert hat, und erklärt es in verständlichen Worten.** Es ist ein kostenloses
Diagnoseprogramm für Autos, Motorräder und Lastwagen: Adapter in die Diagnosebuchse stecken, verbinden, und du siehst die
Fehler, was sie bedeuten, wie dringend sie sind und was als Nächstes zu tun ist. Es läuft unter Windows, Linux, macOS und
Android, spricht 19 Sprachen und funktioniert ohne Konto, ohne Werbung und ohne Internet. Eine iPhone-App ist im Test.

Dieses Wiki beschreibt die Version **{{version}}**.

<img src="../screenshot-overview.png" alt="Startseite von Caruspex mit dem Demo-Auto" width="800">

## Für wen es gedacht ist

- **Autobesitzer**, die wissen wollen, was eine Warnlampe bedeutet, bevor sie in die Werkstatt fahren.
- **Gebrauchtwagenkäufer**, die hinter einen frisch gelöschten Fehlerspeicher schauen wollen.
- **Hobbyschrauber**, die Live-Werte, alle Steuergeräte und die Messwertblöcke älterer Autos aus dem VW-Konzern brauchen.
- **Entwickler**, die einen offenen Diagnosekern in Rust, ein Kommandozeilenwerkzeug oder freie Daten über Autos wollen.

## Wo du anfängst

| Ich möchte ... | Seite |
|---|---|
| es installieren | [Installation](Installation.md) |
| wissen, welchen Adapter ich kaufen soll | [Adapter wählen](Choosing-an-adapter.md) |
| zum ersten Mal mein Auto verbinden | [Erste Verbindung](First-connection.md) |
| mich ohne Auto umschauen | [Demo-Auto](Demo-car.md) |
| einen Fehlercode verstehen | [Fehler und was zu tun ist](Faults-and-what-to-do.md) |
| wissen, ob mein Auto abgedeckt ist | [Fahrzeuge und Abdeckung](Vehicles-and-coverage.md) |
| eine Verbindung reparieren, die nicht klappt | [Fehlersuche](Troubleshooting.md) |
| es in einem Skript verwenden | [Kommandozeile](Command-line.md) |
| es bauen oder ändern | [Bauen und Testen](Building-and-testing.md) |

## Alles in diesem Wiki

{{map}}

## Bitte lies das zuerst

- **Bisher wurden nur wenige echte Autos ausprobiert.** Der größte Teil von Caruspex ist gegen nachgebildete Steuergeräte
  getestet. Die ehrliche Liste steht unter [Getestete Autos](Tested-cars.md), und ein Bericht von deinem Auto hilft sehr.
- **Caruspex liest überwiegend.** Was es an einem Auto ändern kann und was es nie tut, steht unter
  [Sicherheit und Grenzen](Safety-and-limits.md).
- **Bediene es nie während der Fahrt.** Richte es bei geparktem Auto ein.

## Weitere Orte

- [Die neueste Version herunterladen](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Dokumentations-Website](https://senseiissei.github.io/Caruspex/en/index.html) in 18 Sprachen
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), ein Prototyp für Chrome und Edge, der keine Installation braucht
- [Fehlercode-Datenbank](https://senseiissei.github.io/Caruspex/en/dtc/index.html), eine Seite je generischem Code
- Fragen: [in den Discussions fragen](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) oder an [dev@senseiissei.dev](mailto:dev@senseiissei.dev) schreiben
