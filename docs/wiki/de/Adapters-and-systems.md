<!-- en: 9e3b9051 -->
# Adapter und Systeme

## Was wo geht

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 oder OBDLink über USB | ja | ja | ja | ja, mit OTG-Kabel | nein |
| Bluetooth LE | ja | ja | ja | ja | ja |
| Klassisches Bluetooth | ja | ja | nur wenn macOS einen seriellen Anschluss anbietet | ja | nein |
| WLAN | ja | ja | ja | ja | ja |
| KKL-Kabel (K-Leitung) | ja | ja | ja | nur zum Auslesen, mit OTG-Kabel | nein |
| K+DCAN-Kabel (K-Leitung) | ja | ja | ja | nein | nein |
| ENET-Kabel (BMW, Mini), DoIP | ja | ja | ja | nein | nein |
| ENET-Adapter mit eigenem WLAN | ja | ja | ja | ja | ja |
| SLCAN und GVRET über USB | ja | ja | ja | nein | nein |
| SLCAN und GVRET über WLAN | ja | ja | ja | ja | ja |
| candleLight-Sticks (CANable, CANtact) | ja, ohne Treiber | als SocketCAN | ja, ohne Treiber | nein | nein |
| SocketCAN | nein | ja | nein | nein | nein |
| J2534 PassThru | ja | nein | nein | nein | nein |
| OpenDIAG-Adapter (USB oder Bluetooth LE) | ja | ja | ja | ja, mit OTG-Kabel | nur Bluetooth LE |
| PEAK PCAN, Kvaser mit dem Treiber des Herstellers | ja | als SocketCAN | nein | nein | nein |

„Ja“ heißt, dass Caruspex es unterstützt. Was wirklich mit einem Auto ausprobiert wurde, steht unter
[Getestete Autos](Tested-cars.md).

## Was jeder kann

| Adapter | Motor (OBD-II) | Alle Steuergeräte | Alte Autos aus dem VW-Konzern | Tempo |
|---|---|---|---|---|
| ELM327 | ja | die meisten Autos ab etwa 2008 | nein | mittel |
| OBDLink (STN-Chip) | ja | ja, manche erreichen auch die Karosserienetze von Ford und GM | nein | gut |
| KKL-Kabel | nein | VW-Konzern etwa 1990 bis 2004 | ja | langsam, wie das Auto |
| ENET, DoIP | ja | ja | nein | sehr gut |
| CAN-Interface | ja | ja, auch VW TP 2.0 | nur über J2534 | sehr gut |

## Jede Art einrichten

Die Website hat für jede Art eine eigene Seite mit Treibern, Tipps und typischen Problemen:

- [ELM327 über USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [über Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [über WLAN](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink und STN-Chips](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL-Kabel](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN-Kabel](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET und candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN-Sticks hören erst zu

Sticks mit SLCAN, GVRET oder candleLight hören am Anfang nur zu. Caruspex nimmt die Bitrate, die es auf dem Bus hört, und
sendet nichts, bevor es sie kennt. Das gilt auch für Lkw.

- Ist der Bus still, sendet die automatische Suche nichts und sagt das. Der Knopf **Mit 500 kbit/s verbinden** fragt das Auto
  dann mit der Bitrate fast aller Autos.
- J2534, PCAN, Kvaser und SocketCAN können das hier nicht. Sie öffnen mit der Bitrate, die du gewählt hast.

## WiCAN und WiCAN PRO

Über WLAN geht der WiCAN PRO so, wie er kommt: mit seinem Netzwerk verbinden und die Adresse in Caruspex stehen lassen. Beim
WiCAN muss in seinen eigenen Einstellungen das Protokoll `elm327` gewählt sein.

Bluetooth LE ist bei beiden ab Werk aus und braucht mehr Schritte:

1. Bluetooth in den Einstellungen des Adapters einschalten. Der WiCAN PRO verlangt einen eigenen Code mit sechs Ziffern.
2. Beim WiCAN PRO dort außerdem eine Verbindung zwischen dem OBD-Chip und Bluetooth anlegen.
3. Beim Verbinden fragt dein Gerät nach den sechs Ziffern. Ohne sie antwortet der Adapter nicht. Ein WiCAN PRO nimmt ein neues
   Gerät nur fünf Minuten lang an, nachdem Bluetooth eingeschaltet oder sein Knopf gedrückt wurde.

Auf dem iPhone und am Computer wartet Caruspex bis zu 30 Sekunden auf diese Ziffern. Die Schritte stammen aus der
[Anleitung des Herstellers](https://docs.meatpi.com/). Mit einem echten WiCAN habe ich es nicht ausprobiert.

## Bekannte Grenzen

- **OBDLink MX+ am iPhone**: nur mit der Version aus TestFlight und noch nicht mit einem echten ausprobiert, siehe [Handys und Tablets](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX am iPhone**: nicht möglich. Er nutzt klassisches Bluetooth, das Apple nur für zugelassene Adapter öffnet.
- **K+DCAN**: nur der K-Line-Modus, nicht D-CAN.
- **CAN FD**: nur über SocketCAN, J2534 und candleLight.
- **candleLight, GVRET und ENET über WLAN**: nur mit nachgebauten Geräten geprüft, nicht mit echten.
- **KKL-Kabel am Android-Handy**: noch an keinem Handy und keinem Auto erprobt, deshalb liest es nur.
- **J2534**: gegen einen nachgebildeten Treiber getestet, noch nicht mit einem echten Gerät.
- **OBDLink**: Einer hat den Adaptertest bestanden. Gebündelte Abfragen und die Zusatznetze sind noch an keinem Auto
  bestätigt.
- **Mehrere Programme gleichzeitig**: Ein Adapter bedient nur eines. Schließe andere Diagnoseprogramme und Handy-Apps.
