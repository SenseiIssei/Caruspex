<!-- en: 78ec6ef8 -->
# Demo-auto

De demo-auto zit in Caruspex ingebouwd. Het is een gesimuleerde adapter met een gesimuleerde auto erachter, zodat je elke
pagina kunt proberen zonder auto, adapter of internet.

## Starten

- In de app: **Verbinden**, daarna **Demo-auto**.
- Vanuit een terminal: `caruspex --demo`, of met het opdrachtregelprogramma `caruspex_cli read --demo`.

## Wat hij simuleert

- Een moderne benzineauto op CAN die start, stationair warmdraait en daarna een rit herhaalt: optrekken, rijden, remmen,
  stilstaan.
- Een motor- en een versnellingsbakregeleenheid met opgeslagen fouten en fouten in afwachting, freeze frame,
  gereedheidsmonitoren en componenttests.
- ABS, airbag, instrumentenpaneel en klimaatregeling, die net als in een echte auto alleen via UDS antwoorden.
- Wissen: de fouten verdwijnen en de gereedheidsmonitoren beginnen bij nul, net als in het echt.
- Een vrachtwagen met vijf regeleenheden op SAE J1939.
- Voor de KKL- en BMW-pagina's staan er gesimuleerde auto's in de poortlijst: een Audi A2, een BMW E46 en een BMW E60.

De auto is verzonnen. Zijn fouten en waarden zeggen niets over een echt model.

## Voor ontwikkelaars

| Schakelaar | Wat die doet |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` of `obdlink-ex` | de demo-adapter antwoordt als een OBDLink met zijn extra netwerken |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | trekt na die tijd de kabel eruit, om te zien hoe een verbroken verbinding eruitziet |

Een echte sessie kun je op dezelfde manier afspelen, zie [opnames](Reports-and-recordings.md#recordings).
