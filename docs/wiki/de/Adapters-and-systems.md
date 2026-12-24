<!-- en: 46830762 -->
# Adapter und Systeme

## Was wo geht

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 oder OBDLink über USB | ja | ja | ja | ja, mit OTG-Kabel | nein |
| Bluetooth LE | ja | ja | ja | ja | ja |
| Klassisches Bluetooth | ja | ja | nur wenn macOS einen seriellen Anschluss anbietet | ja | nein |
| WLAN | ja | ja | ja | ja | ja |
| KKL- und K+DCAN-Kabel (K-Leitung) | ja | ja | ja | nein | nein |
| ENET-Kabel (BMW, Mini), DoIP | ja | ja | ja | nein | nein |
| SLCAN-Sticks | ja | ja | ja | nein | nein |
| SocketCAN | nein | ja | nein | nein | nein |
| J2534 PassThru | ja | nein | nein | nein | nein |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Bekannte Grenzen

- **OBDLink MX+ und LX am iPhone**: nicht möglich. Sie nutzen klassisches Bluetooth, das Apple nur zugelassenen Herstellern
  öffnet.
- **K+DCAN**: nur der K-Line-Modus, nicht D-CAN.
- **CAN FD**: nur über SocketCAN und J2534.
- **J2534**: gegen einen nachgebildeten Treiber getestet, noch nicht mit einem echten Gerät.
- **OBDLink**: Einer hat den Adaptertest bestanden. Gebündelte Abfragen und die Zusatznetze sind noch an keinem Auto
  bestätigt.
- **Mehrere Programme gleichzeitig**: Ein Adapter bedient nur eines. Schließe andere Diagnoseprogramme und Handy-Apps.
