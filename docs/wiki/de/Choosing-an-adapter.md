<!-- en: 080778ad -->
# Adapter wählen

Der Adapter ist der Stecker zwischen der Diagnosebuchse des Autos und deinem Computer oder Handy. Welcher passt, hängt vom
**Auto** ab und von dem **Gerät**, das du benutzen willst.

## Die kurze Antwort

| Dein Auto | Was passt |
|---|---|
| Fast jedes Auto: in Europa Benziner ab 2001 und Diesel ab 2004, in den USA ab 1996, in [Japan, China und Korea](Vehicles-and-coverage.md#japan-china-and-korea) ein paar Jahre später | ein **ELM327**-Adapter über USB, Bluetooth oder WLAN oder ein **OBDLink** |
| VW, Audi, Seat und Skoda von etwa 1990 bis 2004 | ein **KKL-Kabel** (VAG 409.1), am besten mit FTDI-Chip: Es erreicht jedes Steuergerät |
| BMW und Mini ab der F-Baureihe (etwa 2008) | ein ELM327-Adapter oder ein **ENET-Kabel** für jedes Steuergerät |
| BMW E-Reihe, für die Steuergeräte an der K-Leitung | ein **K+DCAN-Kabel** in K-Line-Stellung, siehe [Ältere VW und BMW](Older-VW-and-BMW-cars.md) |
| Lastwagen und Busse | ein Adapter, der SAE J1939 kann, oder ein rohes CAN-Interface |

| Dein Gerät | Was geht |
|---|---|
| Windows | alles auf dieser Seite |
| Linux, macOS | alles außer J2534; unter macOS lieber USB, WLAN oder Bluetooth LE |
| Android | WLAN, klassisches Bluetooth, Bluetooth LE und USB-Adapter an einem OTG-Kabel; KKL-Kabel an einem OTG-Adapter nur zum Auslesen (neu in 0.36, noch an keinem Auto erprobt), CAN-Interfaces und ENET nur über WLAN |
| iPhone, iPad | **nur Bluetooth-LE- und WLAN**-Adapter, auch CAN-Interfaces und ENET über WLAN, dazu der OBDLink MX+ |

Die vollständige Tabelle steht unter [Adapter und Systeme](Adapters-and-systems.md).

## ELM327: USB, Bluetooth oder WLAN?

- **USB** ist am zuverlässigsten: kein Koppeln und kein Funk. Erste Wahl am Laptop.
- **Bluetooth LE** braucht kein Koppeln und ist das einzige Bluetooth, das ein iPhone jeder App öffnet.
- **Klassisches Bluetooth** haben die meisten billigen Stecker. Es wird einmal mit einer PIN gekoppelt, meist `1234` oder
  `0000`.
- **WLAN** geht überall ohne Treiber, aber das Gerät hat kein Internet, solange es im Netz des Adapters ist.

## Vorsicht vor Nachbauten

Viele billige Adapter geben sich als Version 1.5 oder 2.1 aus, kennen aber nur die Befehle einer viel älteren. Für den Motor
reicht das oft. Wenn etwas Seltsames passiert, testet die Seite **Adapter** im Profimodus, was deiner wirklich kann: Sie
vergleicht, was der Adapter *meldet*, mit dem, wie er sich *verhält*. Caruspex schreibt nie etwas in den Adapter.

<img src="../screenshot-adapter.png" alt="Adaptertest mit gemeldeter und wirklicher Version im Vergleich" width="700">

## Wann sich ein OBDLink lohnt

OBDLink-Adapter haben einen STN-Chip, der alles kann, was ein ELM327 kann, und mehr. Caruspex fragt mit ihm bis zu 24
Live-Werte auf einmal ab statt 6, und manche Modelle erreichen die zusätzlichen Karosserienetze von Ford (MS-CAN) und
General Motors (SW-CAN).

> Am iPhone kann die Version aus TestFlight den **OBDLink MX+** nutzen, mit einem echten ist das aber noch nicht ausprobiert. Der **OBDLink LX funktioniert in Caruspex nicht mit einem iPhone**, weil er klassisches Bluetooth nutzt. Der OBDLink CX nutzt Bluetooth LE.

## Was nicht geht

- „HEX-USB“-Interfaces mit eigener Firmware: Sie reichen die K-Leitung nicht durch.
- Der D-CAN-Modus von K+DCAN-Kabeln. Caruspex nutzt bei diesen Kabeln nur den K-Line-Modus.

Weiter: [Erste Verbindung](First-connection.md).
