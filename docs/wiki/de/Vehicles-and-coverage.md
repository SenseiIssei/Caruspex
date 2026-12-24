<!-- en: 13f59ccb -->
# Fahrzeuge und Abdeckung

## Die kurze Antwort

- **Motordaten und Fehler** gehen bei jedem Auto mit OBD-II oder EOBD: in den USA ab 1996, in Europa Benziner ab 2001 und
  Diesel ab 2004.
- **Alle Steuergeräte** hängen von Marke und Baujahr ab, siehe
  [Steuergeräte](Control-units.md#which-way-reaches-what).
- **Ältere Autos** aus dem VW-Konzern ab etwa 1990 gehen mit einem KKL-Kabel.
- **Motorräder** ab Euro 5 gehen mit einem Adapterkabel für ihren Stecker, **Lastwagen und Busse** über SAE J1939.
- Autos ohne Diagnosebuchse stehen auch im Katalog, und Caruspex sagt, dass es nichts zu verbinden gibt.

Die Seite **Fahrzeuge** im Profimodus sagt dir für jedes Modell, welche Buchse es hat, wo sie sitzt und welcher Weg geht.
Außerdem prüft sie eine Fahrgestellnummer.

<img src="../screenshot-vehicles.png" alt="Fahrzeugkatalog" width="800">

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

[docs/coverage.md](../coverage.md) ist eine deutsche Liste für die Pflege, die `tools/coverage.py` selbst schreibt. Sie
zeigt, für welchen Anteil der Generationen etwas vorhanden ist: Modell aus der Fahrgestellnummer, Abmessungen,
Motorkennbuchstaben, Herstellerwerte, Steuergeräte, Herstellercodes und Buchse. Die *gewichteten* Spalten zählen jede
Generation so oft, wie sie auf der Straße ist, ein häufiges Auto zählt also mehr als ein seltenes. Darunter steht eine Liste
der Lücken, die nützlichsten zuerst.

## Etwas fehlt oder ist falsch?

Sag es mir mit einem [Bericht](Reporting-a-problem.md), oder ergänze es selbst:
[Daten und Adapter hinzufügen](Adding-data-and-adapters.md).
