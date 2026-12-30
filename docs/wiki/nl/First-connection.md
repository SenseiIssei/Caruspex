<!-- en: 3b5147e8 -->
# Eerste verbinding

Je hebt de auto, een [adapter](Choosing-an-adapter.md) en ongeveer vijf minuten nodig. Geen auto bij de hand? Neem de
[demo-auto](Demo-car.md).

## Stap voor stap

1. **Zoek de aansluiting.** Die zit binnen handbereik van de bestuurder, meestal onder het dashboard bij de stuurkolom. De
   installatie-assistent toont een tekening; van {{sockets}} modelgeneraties kent hij de exacte plek. De tekening toont altijd een auto met het
   stuur links. Zit het bij jou rechts, kijk dan aan die kant.
2. **Steek de adapter erin.**
3. **Zet het contact aan.** De motor mag draaien, maar dat hoeft niet.
4. Open in Caruspex **Verbinden** en druk op **Adapters zoeken**. Caruspex zet op een rij wat het via USB en Bluetooth heeft
   gevonden.
5. **Klik op je adapter.** Caruspex probeert de protocollen van de auto een voor een.

<img src="../screenshot-connect.png" alt="De pagina Verbinden" width="700">

Bij de allereerste start leidt een assistent je door dezelfde stappen. Elke stap kun je overslaan, en de assistent kun je
opnieuw openen via de instellingen en via de pagina Verbinden.

## Per soort adapter

| Adapter | Wat te doen |
|---|---|
| USB | Steek hem in de computer; laat de poort op automatisch staan. |
| Bluetooth LE | Zoeken en kiezen. Niet koppelen, met twee uitzonderingen: de OBDLink CX accepteert een nieuw apparaat alleen in de eerste vijf minuten nadat hij is ingestoken, en de [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) vraagt om zes cijfers. |
| Klassieke Bluetooth | Op een computer eerst in de systeeminstellingen koppelen, de pincode is meestal `1234` of `0000`. Op een iPhone werkt dit alleen met de OBDLink MX+, zie [Telefoons en tablets](Phones-and-tablets.md#iphone-and-ipad). |
| Wifi | Verbind eerst met het netwerk van de adapter. De meeste gebruiken het adres `192.168.0.10` en poort `35000`, wat vooraf is ingevuld. Laat het zo staan, dan probeert Caruspex ook andere bekende adressen in dit netwerk. |
| ENET of DoIP | Sluit de kabel aan, wacht maximaal een minuut op een automatisch adres, kies **Netwerkkabel** en laat het veld leeg. |
| ENET met eigen wifi | Verbind met zijn netwerk. Kies op een telefoon **ENET via wifi**, op een computer **Netwerkkabel**. Typ op de iPhone het adres van de auto in. |
| CAN-interface | Kies **CAN-interface**, selecteer het apparaat en 500 kbit/s. [Sommige sticks](Adapters-and-systems.md#can-sticks-listen-first) luisteren eerst en nemen de bitsnelheid van de auto over. |
| CAN-interface met wifi | Verbind met zijn netwerk, kies **CAN-interface via wifi** en controleer het adres. De meeste gebruiken `192.168.4.1:23`. |
| KKL-kabel | Heeft eigen pagina's in de expertmodus, zie [Oudere VW's en BMW's](Older-VW-and-BMW-cars.md). |

Als Caruspex de naam van een Bluetooth-apparaat niet kent, vraagt het of dit jouw OBD-adapter is. Zeg alleen ja als het de adapter
in de aansluiting is. Ook lampen en printers in de buurt kunnen in de lijst staan.

## Wat er na het verbinden gebeurt

Caruspex leest het VIN en vertelt je welke auto het is. Passen er meerdere modellen, dan vraagt het welke. De auto krijgt een
eigen plek in de [garage](Garage-and-backup.md), ook [zonder VIN](Garage-and-backup.md#cars-without-a-vin), en Caruspex onthoudt
adapter, poort en protocol, zodat het de volgende keer sneller gaat.

Druk daarna op de startpagina op **Alles uitlezen**. Dat leest de auto, zijn fouten en elke regeleenheid achter elkaar uit.
Het leest alleen en verandert niets. Krijgt een stap geen antwoord, dan gaat het na een tijdje door met de volgende. Aan het eind kun je een testverslag maken, waarin het VIN en het kenteken ontbreken.

## Goede volgende stappen

- [Fouten en wat te doen](Faults-and-what-to-do.md)
- [Gezondheidscheck](Health-check.md)
- [De weg vinden](Finding-your-way-around.md)

## Als het niet verbindt

Caruspex toont een korte checklist met wat het al heeft uitgezocht. De meest voorkomende oorzaken zijn een contact dat uit
staat, een ontbrekend USB-stuurprogramma en een ander programma dat de adapter bezet houdt. Meer staat bij
[Problemen oplossen](Troubleshooting.md).
