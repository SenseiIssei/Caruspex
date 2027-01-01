<!-- en: 9e3b9051 -->
# Adaptery i systemy

## Co gdzie działa

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 lub OBDLink przez USB | tak | tak | tak | tak, z kablem OTG | nie |
| Bluetooth LE | tak | tak | tak | tak | tak |
| Klasyczny Bluetooth | tak | tak | tylko gdy macOS udostępnia port szeregowy | tak | nie |
| Wi-Fi | tak | tak | tak | tak | tak |
| Kabel KKL (linia K) | tak | tak | tak | tylko odczyt, z kablem OTG | nie |
| Kabel K+DCAN (linia K) | tak | tak | tak | nie | nie |
| Kabel ENET (BMW, Mini), DoIP | tak | tak | tak | nie | nie |
| Adapter ENET z własnym Wi-Fi | tak | tak | tak | tak | tak |
| SLCAN i GVRET przez USB | tak | tak | tak | nie | nie |
| SLCAN i GVRET przez Wi-Fi | tak | tak | tak | tak | tak |
| Interfejsy candleLight (CANable, CANtact) | tak, bez sterownika | jako SocketCAN | tak, bez sterownika | nie | nie |
| SocketCAN | nie | tak | nie | nie | nie |
| J2534 PassThru | tak | nie | nie | nie | nie |
| Adapter OpenDIAG (USB lub Bluetooth LE) | tak | tak | tak | tak, z kablem OTG | tylko Bluetooth LE |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET i candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Interfejsy CAN najpierw słuchają

Interfejsy SLCAN, GVRET i candleLight na początku tylko słuchają. Caruspex przyjmuje prędkość transmisji, którą słyszy na
magistrali, i nic nie wysyła, zanim jej nie pozna. Dotyczy to także ciężarówek.

- Gdy na magistrali jest cisza, automatyczne wyszukiwanie nic nie wysyła i o tym informuje. Przycisk **Połącz z 500 kbit/s**
  pyta wtedy auto z prędkością, którą mają prawie wszystkie auta.
- J2534, PCAN, Kvaser i SocketCAN tutaj tego nie potrafią. Otwierają się z prędkością transmisji, którą wybrałeś.

## WiCAN i WiCAN PRO

Przez Wi-Fi WiCAN PRO działa od razu po wyjęciu z pudełka: połącz się z jego siecią i zostaw adres w Caruspex bez zmian. W
WiCAN protokół w jego własnych ustawieniach musi być ustawiony na `elm327`.

Bluetooth LE jest w obu nowych adapterach wyłączony i wymaga więcej kroków:

1. Włącz Bluetooth w ustawieniach adaptera. WiCAN PRO wymaga własnego kodu dostępu z sześciu cyfr.
2. W WiCAN PRO dodaj tam też połączenie między układem OBD a Bluetooth.
3. Przy łączeniu twoje urządzenie pyta o te sześć cyfr. Bez nich adapter nie odpowiada. WiCAN PRO przyjmuje nowe urządzenie
   tylko przez pięć minut po włączeniu Bluetooth lub naciśnięciu jego przycisku.

Na iPhonie i na komputerze Caruspex czeka na te cyfry do 30 sekund. Te kroki pochodzą z
[instrukcji producenta](https://docs.meatpi.com/). Nie sprawdziłem tego z prawdziwym WiCAN.

## Znane ograniczenia

- **OBDLink MX+ na iPhonie**: tylko z wersją z TestFlight i jeszcze nie sprawdzony z prawdziwym, zobacz [Telefony i tablety](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX na iPhonie**: niemożliwe. Używa klasycznego Bluetooth, który Apple udostępnia tylko zatwierdzonym adapterom.
- **K+DCAN**: tylko tryb linii K, bez D-CAN.
- **CAN FD**: tylko przez SocketCAN, J2534 i candleLight.
- **candleLight, GVRET i ENET przez Wi-Fi**: sprawdzone tylko z symulowanymi urządzeniami, nie z prawdziwymi.
- **Kabel KKL na telefonie z Androidem**: jeszcze niesprawdzony na telefonie ani w aucie, dlatego tylko odczytuje.
- **J2534**: testowane z symulowanym sterownikiem, jeszcze nie z prawdziwym urządzeniem.
- **OBDLink**: jeden przeszedł test adaptera. Zapytania grupowe i dodatkowe sieci nie są jeszcze potwierdzone na aucie.
- **Kilka programów naraz**: adapter obsługuje tylko jeden. Zamknij inne programy diagnostyczne i aplikacje na telefonie.
