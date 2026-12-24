<!-- en: 78ec6ef8 -->
# Demo-Auto

Das Demo-Auto ist in Caruspex eingebaut. Es ist ein nachgebildeter Adapter mit einem nachgebildeten Auto dahinter, sodass
sich jede Seite ohne Auto, Adapter oder Internet ausprobieren lässt.

## So startest du es

- In der App: **Verbinden**, dann **Demo-Auto**.
- Aus dem Terminal: `caruspex --demo` oder mit dem Kommandozeilenwerkzeug `caruspex_cli read --demo`.

## Was es nachbildet

- Einen modernen Benziner an CAN, der startet, im Leerlauf warm wird und dann eine Fahrt wiederholt: beschleunigen, rollen,
  bremsen, stehen.
- Ein Motor- und ein Getriebesteuergerät mit gespeicherten und vorläufigen Fehlern, Freeze Frame, Bereitschaft und
  Bauteilprüfungen.
- ABS, Airbag, Kombiinstrument und Klimaanlage, die nur über UDS antworten, wie in einem echten Auto.
- Löschen: Die Fehler verschwinden und die Bereitschaftstests fangen bei null an, genau wie in Wirklichkeit.
- Einen Lastwagen mit fünf Steuergeräten an SAE J1939.
- Für die KKL- und BMW-Seiten gibt es nachgebildete Autos in der Anschlussliste: einen Audi A2, einen BMW E46 und einen BMW
  E60.

Das Auto ist erfunden. Seine Fehler und Werte sagen nichts über irgendein echtes Modell.

## Für Entwickler

| Schalter | Was er macht |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` oder `obdlink-ex` | der Demo-Adapter antwortet wie ein OBDLink mit seinen Zusatznetzen |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | zieht nach dieser Zeit das Kabel, um zu sehen, wie eine verlorene Verbindung aussieht |

Eine echte Sitzung lässt sich auf dieselbe Weise abspielen, siehe [Mitschnitte](Reports-and-recordings.md#recordings).
