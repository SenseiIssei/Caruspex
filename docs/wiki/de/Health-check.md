<!-- en: e7c0706c -->
# Gesundheitscheck

Ein Knopf, eine kurze Messung und eine Punktzahl von 0 bis 100. Jeder verlorene Punkt wird erklärt.

<img src="../screenshot-health.png" alt="Ergebnis eines Gesundheitschecks" width="800">

## So geht es

1. Verbinde und starte den Motor. Ein warmer Motor liefert das beste Ergebnis.
2. Öffne **Gesundheitscheck**, wähle 15, 30 oder 90 Sekunden und starte.
3. Lies die Befunde von oben nach unten: Die schlimmsten stehen zuerst.

## Was geprüft wird

Fehlercodes und Motorkontrollleuchte, Bereitschaft, Gemisch, Lambdasonden, Verbrennungsaussetzer, Kühlung und andere
Temperaturen, die 12-V-Versorgung, die Selbsttests des Autos (Modus 06) und wie weit das Auto seit dem Löschen des Speichers
oder mit leuchtender Lampe gefahren ist. Lastwagen haben eigene Prüfungen.

Was das Auto nicht beantwortet hat, wird getrennt aufgeführt. Das Ergebnis behauptet nie, mehr zu wissen, als das Auto
gesagt hat.

## Wie die Punktzahl entsteht

Sie beginnt bei 100. Jeder Hinweis kostet 3 Punkte, jede Warnung 12, jeder ernste Befund 30. Mit einer Warnung liegt die
Punktzahl nie über 84, mit einem ernsten Befund nie über 49, damit sich ein großes Problem nicht hinter vielen guten
Ergebnissen verstecken kann. Beantwortet das Auto keine der Prüfungen, gibt es keine Punktzahl.

## Die einzelnen Prüfungen

Zwei Seiten im Profimodus zeigen die Einzelheiten:

- **Prüfen und AU**: die Bereitschaftstests seit dem Löschen und auf dieser Fahrt, wie man die offenen abschließt, und der
  Freeze Frame. Die Hauptuntersuchung verlangt vollständige Bereitschaftstests.
- **Bauteilprüfung**: die Ergebnisse der Selbsttests des Autos mit Messwert und Grenzen, nicht nur bestanden oder nicht. Sie
  werden in der [Garage](Garage-and-backup.md) aufbewahrt, und ab dem dritten Ergebnis zeigt Caruspex, ob ein Wert auf
  seine Grenze zuläuft.

**Prüfen und AU** hat auch ein Feld für getippte Adapterbefehle wie `ATI` oder `0100`. Erlaubt ist nur, was liest oder den
Adapter einstellt.
