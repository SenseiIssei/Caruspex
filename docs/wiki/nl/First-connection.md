<!-- en: 03184d66 -->
# Eerste verbinding

Je hebt de auto, een [adapter](Choosing-an-adapter.md) en ongeveer vijf minuten nodig. Geen auto bij de hand? Neem de
[demo-auto](Demo-car.md).

## Stap voor stap

1. **Zoek de aansluiting.** Die zit binnen handbereik van de bestuurder, meestal onder het dashboard bij de stuurkolom. De
   installatie-assistent toont een tekening; van {{sockets}} modelgeneraties kent hij de exacte plek.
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
| Bluetooth LE | Zoeken en kiezen. Niet koppelen, behalve bij de OBDLink CX: die accepteert een nieuw apparaat alleen in de eerste vijf minuten nadat hij is ingestoken. |
| Klassieke Bluetooth | Op een computer eerst in de systeeminstellingen koppelen, de pincode is meestal `1234` of `0000`. |
| Wifi | Verbind eerst met het netwerk van de adapter. De meeste gebruiken het adres `192.168.0.10` en poort `35000`, wat vooraf is ingevuld. |
| ENET of DoIP | Sluit de kabel aan, wacht maximaal een minuut op een automatisch adres, kies **Netwerkkabel** en laat het veld leeg. |
| CAN-interface | Kies **CAN-interface**, selecteer het apparaat en 500 kbit/s. |
| KKL-kabel | Heeft eigen pagina's in de expertmodus, zie [Oudere VW's en BMW's](Older-VW-and-BMW-cars.md). |

## Wat er na het verbinden gebeurt

Caruspex leest het VIN en vertelt je welke auto het is. Passen er meerdere modellen, dan vraagt het welke. De auto krijgt een
eigen plek in de [garage](Garage-and-backup.md), en Caruspex onthoudt adapter, poort en protocol, zodat het de volgende keer
sneller gaat.

Druk daarna op de startpagina op **Alles uitlezen**. Dat leest de auto, zijn fouten en elke regeleenheid achter elkaar uit.
Het leest alleen en verandert niets. Aan het eind kun je een testverslag maken, waarin het VIN en het kenteken ontbreken.

## Goede volgende stappen

- [Fouten en wat te doen](Faults-and-what-to-do.md)
- [Gezondheidscheck](Health-check.md)
- [De weg vinden](Finding-your-way-around.md)

## Als het niet verbindt

Caruspex toont een korte checklist met wat het al heeft uitgezocht. De meest voorkomende oorzaken zijn een contact dat uit
staat, een ontbrekend USB-stuurprogramma en een ander programma dat de adapter bezet houdt. Meer staat bij
[Problemen oplossen](Troubleshooting.md).
