<!-- en: 080778ad -->
# Een adapter kiezen

De adapter is de stekker tussen de diagnoseaansluiting van de auto en je computer of telefoon. Welke past, hangt af van de
**auto** en van het **apparaat** dat je wilt gebruiken.

## Het korte antwoord

| Jouw auto | Wat past |
|---|---|
| Bijna elke auto: benzine vanaf 2001 en diesel vanaf 2004 in Europa, vanaf 1996 in de VS, [Japan, China en Korea](Vehicles-and-coverage.md#japan-china-and-korea) een paar jaar later | een **ELM327**-adapter via USB, Bluetooth of wifi, of een **OBDLink** |
| VW, Audi, Seat en Skoda van ongeveer 1990 tot 2004 | een **KKL-kabel** (VAG 409.1), het liefst met een FTDI-chip: die bereikt elke regeleenheid |
| BMW en Mini vanaf de F-serie (ongeveer 2008) | een ELM327-adapter, of een **ENET-kabel** voor elke regeleenheid |
| BMW E-serie, voor de regeleenheden op de K-lijn | een **K+DCAN-kabel** in de K-lijnstand, zie [Oudere VW's en BMW's](Older-VW-and-BMW-cars.md) |
| Vrachtwagens en bussen | een adapter die SAE J1939 kent, of een ruwe CAN-interface |

| Jouw apparaat | Wat werkt |
|---|---|
| Windows | alles op deze pagina |
| Linux, macOS | alles behalve J2534; op macOS liefst USB, wifi of Bluetooth LE |
| Android | wifi, klassieke Bluetooth, Bluetooth LE en USB-adapters aan een OTG-kabel; KKL-kabels aan een OTG-adapter alleen om uit te lezen (nieuw in 0.36, nog niet op een auto geprobeerd), CAN-interfaces en ENET alleen via wifi |
| iPhone, iPad | **alleen Bluetooth LE- en wifi**-adapters, ook CAN-interfaces en ENET via wifi, en de OBDLink MX+ |

De volledige tabel staat bij [Adapters en systemen](Adapters-and-systems.md).

## ELM327: USB, Bluetooth of wifi?

- **USB** is het betrouwbaarst: niet koppelen en geen radio. Eerste keus voor een laptop.
- **Bluetooth LE** hoef je niet te koppelen en is de enige Bluetooth die een iPhone voor elke app openstelt.
- **Klassieke Bluetooth** zit in de meeste goedkope stekkers. Je koppelt hem één keer met een pincode, meestal `1234` of
  `0000`.
- **Wifi** werkt overal zonder stuurprogramma, maar het apparaat heeft geen internet zolang het in het netwerk van de adapter
  zit.

## Pas op voor klonen

Veel goedkope adapters zeggen dat ze versie 1.5 of 2.1 zijn, maar kennen alleen de commando's van een veel oudere. Voor de
motor is dat vaak genoeg. Gebeurt er iets vreemds, dan test de pagina **Adapter** in de expertmodus wat die van jou echt kan:
ze vergelijkt wat de adapter *meldt* met hoe hij zich *gedraagt*. Caruspex schrijft nooit iets naar de adapter.

<img src="../screenshot-adapter.png" alt="Adaptertest die de gemelde met de echte versie vergelijkt" width="700">

## Wanneer een OBDLink de moeite waard is

OBDLink-adapters hebben een STN-chip die alles kent wat een ELM327 doet en meer. Caruspex vraagt er tot 24 live-waarden in één
keer mee op in plaats van 6, en sommige modellen bereiken de extra carrosserienetwerken van Ford (MS-CAN) en General Motors
(SW-CAN).

> Op een iPhone kan de versie uit TestFlight de **OBDLink MX+** gebruiken, maar dat is nog niet met een echte geprobeerd. De **OBDLink LX werkt in Caruspex niet met een iPhone**, omdat hij klassieke Bluetooth gebruikt. De OBDLink CX gebruikt Bluetooth LE.

## Wat niet werkt

- "HEX-USB"-interfaces met eigen firmware: die geven de K-lijn niet door.
- De D-CAN-stand van K+DCAN-kabels. Caruspex gebruikt van deze kabels alleen de K-lijnstand.

Verder: [Eerste verbinding](First-connection.md).
