# Adapters and systems

## What works where

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 or OBDLink over USB | yes | yes | yes | yes, with an OTG cable | no |
| Bluetooth LE | yes | yes | yes | yes | yes |
| Classic Bluetooth | yes | yes | only if macOS offers a serial port | yes | no |
| Wi-Fi | yes | yes | yes | yes | yes |
| KKL and K+DCAN cable (K-line) | yes | yes | yes | no | no |
| ENET cable (BMW, Mini), DoIP | yes | yes | yes | no | no |
| SLCAN sticks | yes | yes | yes | no | no |
| SocketCAN | no | yes | no | no | no |
| J2534 PassThru | yes | no | no | no | no |
| PEAK PCAN, Kvaser with the maker's driver | yes | as SocketCAN | no | no | no |

"Yes" means that Caruspex supports it. What was really tried with a car is on [Tested cars](Tested-cars.md).

## What each one can do

| Adapter | Engine (OBD-II) | All control units | Old VW group cars | Speed |
|---|---|---|---|---|
| ELM327 | yes | most cars from about 2008 | no | fair |
| OBDLink (STN chip) | yes | yes, some also reach the body networks of Ford and GM | no | good |
| KKL cable | no | VW group about 1990 to 2004 | yes | slow, like the car |
| ENET, DoIP | yes | yes | no | very good |
| CAN interface | yes | yes, also VW TP 2.0 | over J2534 only | very good |

## Setting up each kind

The website has one page per kind, with drivers, tips and typical problems:

- [ELM327 over USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [over Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [over Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink and STN chips](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL cable](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN cable](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Known limits

- **OBDLink MX+ and LX on an iPhone**: not possible. They use classic Bluetooth, which Apple opens only to approved makers.
- **K+DCAN**: only the K-line mode, not D-CAN.
- **CAN FD**: over SocketCAN and J2534 only.
- **J2534**: tested against a simulated driver, not yet with a real device.
- **OBDLink**: one passed the adapter test. Batched requests and the extra networks are not confirmed on a car yet.
- **Several programs at once**: an adapter serves only one. Close other diagnostic programs and phone apps.
