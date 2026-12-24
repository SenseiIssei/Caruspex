# SLCAN (Lawicel)

SLCAN ist ein einfaches Textprotokoll über einen seriellen Anschluss für CAN-Sticks: CANable mit der slcan-Firmware, USBtin, Lawicel CANUSB und viele selbst gebaute Geräte. Es geht unter Windows, Linux und macOS.

## Verbinden

1. Den Stick an den Rechner und mit einem Kabel an die OBD-Buchse anschließen: CAN High an Pin 6, CAN Low an Pin 14, Masse an Pin 4 und 5.
2. Auf der Seite **Verbinden** **CAN-Interface** wählen. SLCAN-Sticks findet die automatische Suche über die Anschlüsse, sie erscheinen in der Liste.
3. Die Bitrate wählen (500 kbit/s für OBD über CAN) und verbinden. Der Stick hört erst zu und nimmt die Bitrate, die er auf dem Bus hört.

## Was geht

Wie bei jeder rohen CAN-Schnittstelle: OBD, alle Steuergeräte über UDS, die parallele Suche nach Steuergeräten, VW TP 2.0 und das Mithören von Rundfunkwerten. CAN FD geht über SLCAN nicht.

## Tipps

- Ein CANable mit candleLight-Firmware hat keinen seriellen Anschluss. Unter Windows und macOS steht er mit eigenem Namen in der Liste und braucht keinen Treiber, unter Linux erscheint er als [SocketCAN](socketcan.md)-Schnittstelle.
- Platinen mit GVRET (Macchina M2 und A0, ESP32RET) gehen genauso über USB. Über WLAN **CAN-Interface über WLAN** wählen, das geht auch am Handy.
- candleLight und GVRET liefen bisher nur gegen nachgebaute Geräte, nicht mit einem echten.
- Der Stick braucht an der OBD-Buchse keinen Abschlusswiderstand, das Auto hat eigene.

## Kommandozeile

```
caruspex_cli read --can slcan:COM5@500000
caruspex_cli read --can slcan:/dev/ttyACM0@500000
caruspex_cli read --can gsusb:@500000
caruspex_cli read --can net:192.168.4.1:23@500000
```
