<!-- en: 46830762 -->
# Adaptery i systemy

## Co gdzie działa

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 lub OBDLink przez USB | tak | tak | tak | tak, z kablem OTG | nie |
| Bluetooth LE | tak | tak | tak | tak | tak |
| Klasyczny Bluetooth | tak | tak | tylko gdy macOS udostępnia port szeregowy | tak | nie |
| Wi-Fi | tak | tak | tak | tak | tak |
| Kabel KKL i K+DCAN (linia K) | tak | tak | tak | nie | nie |
| Kabel ENET (BMW, Mini), DoIP | tak | tak | tak | nie | nie |
| Interfejsy SLCAN | tak | tak | tak | nie | nie |
| SocketCAN | nie | tak | nie | nie | nie |
| J2534 PassThru | tak | nie | nie | nie | nie |
| PEAK PCAN, Kvaser ze sterownikiem producenta | tak | jako SocketCAN | nie | nie | nie |

"Tak" oznacza, że Caruspex to obsługuje. Co naprawdę wypróbowano z autem, jest na stronie [Przetestowane auta](Tested-cars.md).

## Co potrafi każdy z nich

| Adapter | Silnik (OBD-II) | Wszystkie sterowniki | Stare auta koncernu VW | Szybkość |
|---|---|---|---|---|
| ELM327 | tak | większość aut od około 2008 | nie | przeciętna |
| OBDLink (układ STN) | tak | tak, niektóre docierają też do sieci nadwozia Forda i GM | nie | dobra |
| Kabel KKL | nie | koncern VW od około 1990 do 2004 | tak | wolna, jak samo auto |
| ENET, DoIP | tak | tak | nie | bardzo dobra |
| Interfejs CAN | tak | tak, także VW TP 2.0 | tylko przez J2534 | bardzo dobra |

## Konfiguracja każdego rodzaju

Na stronie internetowej jest osobna strona dla każdego rodzaju, ze sterownikami, wskazówkami i typowymi problemami:

- [ELM327 przez USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [przez Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [przez Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink i układy STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [Kabel KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [kabel K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Znane ograniczenia

- **OBDLink MX+ i LX na iPhonie**: niemożliwe. Używają klasycznego Bluetooth, który Apple udostępnia tylko zatwierdzonym producentom.
- **K+DCAN**: tylko tryb linii K, bez D-CAN.
- **CAN FD**: tylko przez SocketCAN i J2534.
- **J2534**: testowane z symulowanym sterownikiem, jeszcze nie z prawdziwym urządzeniem.
- **OBDLink**: jeden przeszedł test adaptera. Zapytania grupowe i dodatkowe sieci nie są jeszcze potwierdzone na aucie.
- **Kilka programów naraz**: adapter obsługuje tylko jeden. Zamknij inne programy diagnostyczne i aplikacje na telefonie.
