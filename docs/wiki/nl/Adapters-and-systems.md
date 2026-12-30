<!-- en: 9e3b9051 -->
# Adapters en systemen

## Wat werkt waar

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 of OBDLink via USB | ja | ja | ja | ja, met een OTG-kabel | nee |
| Bluetooth LE | ja | ja | ja | ja | ja |
| Klassieke Bluetooth | ja | ja | alleen als macOS een seriële poort aanbiedt | ja | nee |
| Wifi | ja | ja | ja | ja | ja |
| KKL-kabel (K-lijn) | ja | ja | ja | alleen uitlezen, met een OTG-kabel | nee |
| K+DCAN-kabel (K-lijn) | ja | ja | ja | nee | nee |
| ENET-kabel (BMW, Mini), DoIP | ja | ja | ja | nee | nee |
| ENET-adapter met eigen wifi | ja | ja | ja | ja | ja |
| SLCAN en GVRET via USB | ja | ja | ja | nee | nee |
| SLCAN en GVRET via wifi | ja | ja | ja | ja | ja |
| candleLight-sticks (CANable, CANtact) | ja, zonder stuurprogramma | als SocketCAN | ja, zonder stuurprogramma | nee | nee |
| SocketCAN | nee | ja | nee | nee | nee |
| J2534 PassThru | ja | nee | nee | nee | nee |
| OpenDIAG-adapter (USB of Bluetooth LE) | ja | ja | ja | ja, met OTG-kabel | alleen Bluetooth LE |
| PEAK PCAN, Kvaser met het stuurprogramma van de maker | ja | als SocketCAN | nee | nee | nee |

"Ja" betekent dat Caruspex het ondersteunt. Wat echt met een auto geprobeerd is, staat bij [Geteste auto's](Tested-cars.md).

## Wat elk kan

| Adapter | Motor (OBD-II) | Alle regeleenheden | Oude auto's van de VW-groep | Snelheid |
|---|---|---|---|---|
| ELM327 | ja | de meeste auto's vanaf ongeveer 2008 | nee | redelijk |
| OBDLink (STN-chip) | ja | ja, sommige bereiken ook de carrosserienetwerken van Ford en GM | nee | goed |
| KKL-kabel | nee | VW-groep ongeveer 1990 tot 2004 | ja | traag, net als de auto |
| ENET, DoIP | ja | ja | nee | zeer goed |
| CAN-interface | ja | ja, ook VW TP 2.0 | alleen via J2534 | zeer goed |

## Elke soort instellen

De website heeft een pagina per soort, met stuurprogramma's, tips en veelvoorkomende problemen:

- [ELM327 via USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [via Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [via wifi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink en STN-chips](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL-kabel](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN-kabel](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET en candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN-sticks luisteren eerst

SLCAN-, GVRET- en candleLight-sticks luisteren in het begin alleen. Caruspex neemt de bitsnelheid over die het op de bus hoort en
verstuurt niets voordat het die kent. Dat geldt ook voor vrachtwagens.

- Is de bus stil, dan verstuurt het automatisch zoeken niets en meldt dat. De knop **Verbinden met 500 kbit/s** vraagt de auto
  dan op de snelheid van bijna alle auto's.
- J2534, PCAN, Kvaser en SocketCAN kunnen dit hier niet. Ze openen met de bitsnelheid die je gekozen hebt.

## WiCAN en WiCAN PRO

Via wifi werkt de WiCAN PRO zoals hij geleverd wordt: verbind met zijn netwerk en laat het adres in Caruspex staan zoals het is.
Bij de WiCAN moet het protocol in zijn eigen instellingen op `elm327` staan.

Bluetooth LE staat bij beide uit als ze nieuw zijn, en er zijn meer stappen voor nodig:

1. Zet Bluetooth aan in de instellingen van de adapter. De WiCAN PRO wil een eigen toegangscode van zes cijfers.
2. Voeg bij de WiCAN PRO daar ook een verbinding toe tussen de OBD-chip en Bluetooth.
3. Bij het verbinden vraagt je apparaat om de zes cijfers. Zonder die cijfers antwoordt de adapter niet. Een WiCAN PRO neemt een
   nieuw apparaat alleen aan gedurende vijf minuten nadat Bluetooth is aangezet of zijn knop is ingedrukt.

Op een iPhone en op een computer wacht Caruspex tot 30 seconden op deze cijfers. De stappen komen uit de
[handleiding van de maker](https://docs.meatpi.com/). Ik heb het niet met een echte WiCAN geprobeerd.

## Bekende beperkingen

- **OBDLink MX+ op een iPhone**: alleen met de versie uit TestFlight en nog niet met een echte geprobeerd, zie [Telefoons en tablets](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX op een iPhone**: niet mogelijk. Hij gebruikt klassieke Bluetooth, en die stelt Apple alleen open voor goedgekeurde adapters.
- **K+DCAN**: alleen de K-lijnstand, niet D-CAN.
- **CAN FD**: alleen via SocketCAN, J2534 en candleLight.
- **candleLight, GVRET en ENET via wifi**: alleen met gesimuleerde apparaten geprobeerd, niet met echte.
- **KKL-kabel op een Android-telefoon**: nog niet op een telefoon of auto geprobeerd, daarom leest hij alleen uit.
- **J2534**: getest tegen een gesimuleerd stuurprogramma, nog niet met een echt apparaat.
- **OBDLink**: één heeft de adaptertest doorstaan. Gebundelde verzoeken en de extra netwerken zijn nog niet op een auto bevestigd.
- **Meerdere programma's tegelijk**: een adapter bedient er maar één. Sluit andere diagnoseprogramma's en telefoonapps.
