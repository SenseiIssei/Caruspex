# SLCAN (Lawicel)

SLCAN is een eenvoudig tekstprotocol via een seriële poort voor CAN-sticks: CANable met de slcan-firmware, USBtin, Lawicel CANUSB en veel zelfgebouwde apparaten. Het werkt op Windows, Linux en macOS.

## Verbinden

1. Sluit de stick aan op de computer en met een kabel op de OBD-aansluiting: CAN high op pin 6, CAN low op pin 14, massa op pin 4 en 5.
2. Kies op de pagina **Verbinden** voor **CAN-interface**. SLCAN-sticks worden gevonden door het automatisch zoeken naar poorten en verschijnen in de lijst.
3. Kies de bitrate (500 kbit/s voor OBD via CAN) en verbind. De stick luistert eerst en neemt de bitsnelheid die hij op de bus hoort.

## Wat werkt

Zoals bij elke ruwe CAN-interface: OBD, elke regeleenheid via UDS, de parallelle zoektocht naar regeleenheden, VW TP 2.0 en meeluisteren met uitgezonden waarden. CAN FD is via SLCAN niet mogelijk.

## Tips

- Een CANable met candleLight-firmware heeft geen seriële poort. Onder Windows en macOS staat hij met zijn eigen naam in de lijst en heeft hij geen stuurprogramma nodig, onder Linux verschijnt hij als [SocketCAN](socketcan.md)-interface.
- Printplaten met GVRET (Macchina M2 en A0, ESP32RET) werken net zo via USB. Kies via wifi **CAN-interface via wifi**, dat werkt ook op een telefoon.
- candleLight en GVRET zijn tot nu toe alleen met nagebootste apparaten geprobeerd, niet met een echt apparaat.
- De stick heeft geen afsluitweerstand nodig op de OBD-aansluiting, de auto heeft er zelf een.

## Opdrachtregel

```
caruspex_cli read --can slcan:COM5@500000
caruspex_cli read --can slcan:/dev/ttyACM0@500000
caruspex_cli read --can gsusb:@500000
caruspex_cli read --can net:192.168.4.1:23@500000
```
