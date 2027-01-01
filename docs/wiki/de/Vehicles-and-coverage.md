<!-- en: 5168727b -->
# Fahrzeuge und Abdeckung

## Die kurze Antwort

- **Motordaten und Fehler** gehen bei jedem Auto mit OBD-II oder EOBD: in den USA ab 1996, in Europa Benziner ab 2001 und
  Diesel ab 2004. Für andere Länder siehe [Japan, China und Korea](#japan-china-and-korea).
- **Alle Steuergeräte** hängen von Marke und Baujahr ab, siehe
  [Steuergeräte](Control-units.md#which-way-reaches-what).
- **Ältere Autos** aus dem VW-Konzern ab etwa 1990 gehen mit einem KKL-Kabel.
- **Motorräder** ab Euro 5 gehen mit einem Adapterkabel für ihren Stecker, **Lastwagen und Busse** über SAE J1939.
- Autos ohne Diagnosebuchse stehen auch im Katalog, und Caruspex sagt, dass es nichts zu verbinden gibt.

Die Seite **Fahrzeuge** im Profimodus sagt dir für jedes Modell, welche Buchse es hat, wo sie sitzt und welcher Weg geht.
Außerdem prüft sie eine Fahrgestellnummer.

<img src="../screenshot-vehicles.png" alt="Fahrzeugkatalog" width="800">

## Japan, China und Korea

| Gebaut für | Genormte Diagnose für Motordaten und Fehler |
|---|---|
| Japan | Neue Modelle seit Oktober 2008, ältere noch gebaute Modelle und Importe seit September 2010. Dort heißt es J-OBD II und nutzt dieselbe Buchse und dieselben Protokolle. |
| China | Pflicht seit 2008, für alle verkauften Benziner seit Mitte 2009. |
| Korea | Benziner schrittweise ab 2005 und alle ab 2007, so hat es das Umweltministerium 2004 geplant. |

- **Ältere Autos** können dieselbe Buchse haben und trotzdem nicht antworten. Ausprobieren schadet nicht: Lesen ändert nichts am Auto.
- **Autos für den japanischen Markt** haben eine Rahmennummer wie `NHP10-1234567` statt einer Fahrgestellnummer mit 17 Zeichen. Die
  Prüfung auf der Seite **Fahrzeuge** kennt viele davon und nennt Marke und Modell. Das Modelljahr steht nicht in der Nummer.
- **Elektroautos** müssen keine genormten Werte liefern. Was bei ihnen geht, steht unter
  [Batterie und E-Autos](Battery-and-electric-cars.md).
- **Die amtliche Prüfung** benutzt eigene Geräte, in Japan seit Oktober 2024 auch über diese Buchse. Caruspex ersetzt sie nicht. Der
  [Gesundheitscheck](Health-check.md) zeigt vorher, ob Fehler gespeichert sind. Zieh deinen Adapter vor der Prüfung ab.
- Bisher hat niemand einen Test mit einem Auto gemeldet, das für eines dieser Länder gebaut ist. Dein
  [Testbericht](Tested-cars.md#add-your-car) wäre der erste.

## In Zahlen

| Was | Wie viele |
|---|---:|
| Marken | {{brands}} |
| Modellgenerationen | {{generations}} |
| Generationen mit der genauen Stelle der Buchse | {{sockets}} |
| Namentlich bekannte Steuergeräte | {{units}} |
| Markenfamilien dieser Steuergeräte | {{unit-families}} |

Die Zahlen sind aus dem aktuellen Quellcode gezählt, sie können der neuesten Version also ein wenig voraus sein.

## Im Katalog zu stehen heißt nicht, getestet zu sein

| Stufe | Was sie bedeutet |
|---|---|
| Im Katalog | Caruspex kennt das Modell, seine Buchse und sein Protokoll. |
| Daten vorhanden | Es gibt Steuergeräteadressen, Herstellercodes oder Herstellerwerte dafür, aus freien Quellen. |
| Getestet | Jemand hat Caruspex an diesem Auto ausprobiert und davon berichtet, siehe [Getestete Autos](Tested-cars.md). |

Viele Daten stammen aus den USA. Ein Hersteller kann einen Code bei einem Auto für einen anderen Markt anders verwenden.

## Die Abdeckungsliste lesen

[docs/coverage.md](../coverage.md) ist eine englische Liste für die Pflege, die `tools/coverage.py` selbst schreibt. Sie
zeigt, für welchen Anteil der Generationen etwas vorhanden ist: Modell aus der Fahrgestellnummer, Abmessungen,
Motorkennbuchstaben, Herstellerwerte, Steuergeräte, Herstellercodes und Buchse. Die *gewichteten* Spalten zählen jede
Generation so oft, wie sie auf der Straße ist, ein häufiges Auto zählt also mehr als ein seltenes. Darunter steht eine Liste
der Lücken, die nützlichsten zuerst.

## Etwas fehlt oder ist falsch?

Sag es mir mit einem [Bericht](Reporting-a-problem.md), oder ergänze es selbst:
[Daten und Adapter hinzufügen](Adding-data-and-adapters.md).
