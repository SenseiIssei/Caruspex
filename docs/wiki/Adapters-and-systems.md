# Adapters and systems

## What works where

| Adapter | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 or OBDLink over USB | yes | yes | yes | yes, with an OTG cable | no |
| Bluetooth LE | yes | yes | yes | yes | yes |
| Classic Bluetooth | yes | yes | only if macOS offers a serial port | yes | no |
| Wi-Fi | yes | yes | yes | yes | yes |
| KKL cable (K-line) | yes | yes | yes | reading only, with an OTG cable | no |
| K+DCAN cable (K-line) | yes | yes | yes | no | no |
| ENET cable (BMW, Mini), DoIP | yes | yes | yes | no | no |
| ENET adapter with its own Wi-Fi | yes | yes | yes | yes | yes |
| SLCAN and GVRET over USB | yes | yes | yes | no | no |
| SLCAN and GVRET over Wi-Fi | yes | yes | yes | yes | yes |
| candleLight sticks (CANable, CANtact) | yes, without a driver | as SocketCAN | yes, without a driver | no | no |
| SocketCAN | no | yes | no | no | no |
| J2534 PassThru | yes | no | no | no | no |
| OpenDIAG adapter (USB or Bluetooth LE) | yes | yes | yes | yes, with an OTG cable | Bluetooth LE only |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET and candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN sticks listen first

SLCAN, GVRET and candleLight sticks only listen at first. Caruspex takes the bit rate that it hears on the bus and sends
nothing before it knows it. That goes for trucks too.

- When the bus is silent, the automatic search sends nothing and says so. The button **Connect at 500 kbit/s** then asks the
  car at the rate of almost all cars.
- J2534, PCAN, Kvaser and SocketCAN cannot do this here. They open at the bit rate you have chosen.

## WiCAN and WiCAN PRO

Over Wi-Fi the WiCAN PRO works as it comes: join its network and leave the address in Caruspex as it is. On the WiCAN the
protocol in its own settings has to be `elm327`.

Bluetooth LE is switched off on both when they are new, and it needs more steps:

1. Switch Bluetooth on in the settings of the adapter. The WiCAN PRO wants a passkey of your own with six digits.
2. On the WiCAN PRO also add a connection there between the OBD chip and Bluetooth.
3. When you connect, your device asks for the six digits. Without them the adapter does not answer. A WiCAN PRO takes a new
   device only for five minutes after Bluetooth was switched on or its button was pressed.

On an iPhone and on a computer Caruspex waits up to 30 seconds for these digits. The steps come from the
[manual of the maker](https://docs.meatpi.com/). I have not tried it with a real WiCAN.

## Known limits

- **OBDLink MX+ on an iPhone**: only with the version from TestFlight, and not tried with a real one yet, see [Phones and tablets](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX on an iPhone**: not possible. It uses classic Bluetooth, which Apple opens only to approved adapters.
- **K+DCAN**: only the K-line mode, not D-CAN.
- **CAN FD**: over SocketCAN, J2534 and candleLight only.
- **candleLight, GVRET and ENET over Wi-Fi**: only tried against simulated devices, not with real ones.
- **KKL cable on an Android phone**: not tried on a phone or a car yet, so it only reads.
- **J2534**: tested against a simulated driver, not yet with a real device.
- **OBDLink**: one passed the adapter test. Batched requests and the extra networks are not confirmed on a car yet.
- **Several programs at once**: an adapter serves only one. Close other diagnostic programs and phone apps.
