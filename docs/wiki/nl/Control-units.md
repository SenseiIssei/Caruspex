<!-- en: 8d2e8137 -->
# Regeleenheden

Een auto heeft veel kleine computers. Een eenvoudige uitlezer vraagt alleen de motor. De pagina **Alle regeleenheden**
(expertmodus) vraagt elke eenheid die ze kan bereiken: ABS, airbag, instrumentenpaneel, klimaatregeling en meer.

<img src="../screenshot-ecus.png" alt="Lijst van regeleenheden met hun fouten" width="800">

## Een scan

1. Verbind met het contact aan en open **Alle regeleenheden**.
2. Start de scan. Die leest alleen.
3. Elke eenheid toont haar naam, onderdeelnummer, softwareversie en fouten met het soort storing, bijvoorbeeld kortsluiting.

Caruspex neemt de adreslijst van het herkende merk. Je kunt ook alle gebruikelijke adressen afzoeken, wat langer duurt. Elke
volledige scan wordt in de [garage](Garage-and-backup.md) bewaard en met de vorige vergeleken.

## Goed om te weten

- **Een eenheid die niet antwoordt** is misschien gewoon niet ingebouwd, of ze slaapt. Sommige eenheden blijven ongeveer vijf seconden stil na een
  vraag aan alle eenheden. Ontbreekt er een die er zou moeten zijn, dan wacht Caruspex en vraagt het die eenheid nog een keer.
- **Antwoordtijd en stilte**: als een eenheid pas antwoordde nadat ze opnieuw was gevraagd, kunnen de details tonen hoelang ze
  stil bleef en hoe snel ze antwoordt, inclusief de tijd die de adapter nodig heeft. Deze stilte is geen fout.
- **Een eenheid die weigert** wordt getoond als "niet uitleesbaar", nooit als "geen fouten". Het resultaat noemt de eenheden die niet konden worden uitgelezen.
- **Als de verbinding wegvalt** tijdens een scan, worden de eenheden daarna getoond als "niet gevraagd", niet als "niet ingebouwd".
- **Auto's zonder CAN** laten een ELM327 vaak alleen de motor bereiken. Motorfouten, live-waarden en readiness werken daar nog wel.
- **Alarm**: bij een paar auto's kan het alarm afgaan als een bepaalde eenheid bevraagd wordt. Caruspex slaat die eenheid over
  en zegt dat ook. Ze wordt alleen bevraagd als je op **Toch bevragen** drukt.
- **Extra netwerken**: met een passende OBDLink-adapter kun je ook de carrosserie-eenheden van Ford (MS-CAN) en General Motors
  (SW-CAN) bevragen.
- **Wissen** gaat per eenheid en alleen bij eenheden die de laatste scan gevonden heeft. Caruspex vraagt het eerst.

## Welke weg bereikt wat

| Auto | Weg |
|---|---|
| de meeste auto's vanaf ongeveer 2008 | ELM327 of OBDLink via CAN (UDS) |
| VW, Audi, Seat, Skoda, ongeveer 2004 tot 2012 | VW TP 2.0 via een adapter of een CAN-interface |
| VW, Audi, Seat, Skoda, ongeveer 1990 tot 2004 | OBDLink, KKL-kabel, zie [Oudere VW's en BMW's](Older-VW-and-BMW-cars.md) |
| BMW en Mini vanaf de F-serie | ENET-kabel of ELM327 |
| auto's met DoIP, vanaf ongeveer 2016 | netwerkkabel; de adreslijsten zijn nog kort |
| vrachtwagens en bussen | SAE J1939 |

{{units}} regeleenheden uit {{unit-families}} merkfamilies zijn bekend met naam en adres. Sommige nieuwere auto's laten
niemand behalve de eigen apparatuur van de fabrikant langs hun gateway. Caruspex probeert daar niet omheen te komen.
