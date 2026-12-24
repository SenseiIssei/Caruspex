<!-- en: 46830762 -->
# Adapters en systemen

## Wat werkt waar

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 of OBDLink via USB | ja | ja | ja | ja, met een OTG-kabel | nee |
| Bluetooth LE | ja | ja | ja | ja | ja |
| Klassieke Bluetooth | ja | ja | alleen als macOS een seriële poort aanbiedt | ja | nee |
| Wifi | ja | ja | ja | ja | ja |
| KKL- en K+DCAN-kabel (K-lijn) | ja | ja | ja | nee | nee |
| ENET-kabel (BMW, Mini), DoIP | ja | ja | ja | nee | nee |
| SLCAN-sticks | ja | ja | ja | nee | nee |
| SocketCAN | nee | ja | nee | nee | nee |
| J2534 PassThru | ja | nee | nee | nee | nee |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Bekende beperkingen

- **OBDLink MX+ en LX op een iPhone**: niet mogelijk. Ze gebruiken klassieke Bluetooth, en die stelt Apple alleen open voor goedgekeurde fabrikanten.
- **K+DCAN**: alleen de K-lijnstand, niet D-CAN.
- **CAN FD**: alleen via SocketCAN en J2534.
- **J2534**: getest tegen een gesimuleerd stuurprogramma, nog niet met een echt apparaat.
- **OBDLink**: één heeft de adaptertest doorstaan. Gebundelde verzoeken en de extra netwerken zijn nog niet op een auto bevestigd.
- **Meerdere programma's tegelijk**: een adapter bedient er maar één. Sluit andere diagnoseprogramma's en telefoonapps.
