# Choosing an adapter

The adapter is the plug between the diagnostic socket of the car and your computer or phone. Which one fits depends on the
**car** and on the **device** you want to use.

## The short answer

| Your car | What fits |
|---|---|
| Almost any car: petrol from 2001 and diesel from 2004 in Europe, from 1996 in the US, [Japan, China and Korea](Vehicles-and-coverage.md#japan-china-and-korea) a few years later | an **ELM327** adapter over USB, Bluetooth or Wi-Fi, or an **OBDLink** |
| VW, Audi, Seat and Skoda from about 1990 to 2004 | a **KKL cable** (VAG 409.1), best with an FTDI chip: it reaches every control unit |
| BMW and Mini from the F series on (about 2008) | an ELM327 adapter, or an **ENET cable** for every control unit |
| BMW E series, for the control units over the K-line | a **K+DCAN cable** in K-line position, see [Older VW and BMW cars](Older-VW-and-BMW-cars.md) |
| Trucks and buses | an adapter that knows SAE J1939, or a raw CAN interface |

| Your device | What works |
|---|---|
| Windows | everything on this page |
| Linux, macOS | everything except J2534; on macOS prefer USB, Wi-Fi or Bluetooth LE |
| Android | Wi-Fi, classic Bluetooth, Bluetooth LE, and USB adapters on an OTG cable; KKL cables on an OTG adapter for reading only (new in 0.36, not tried on a car yet), CAN interfaces and ENET only over Wi-Fi |
| iPhone, iPad | **only Bluetooth LE and Wi-Fi** adapters, also CAN interfaces and ENET over Wi-Fi, and the OBDLink MX+ |

The full table is on [Adapters and systems](Adapters-and-systems.md).

## ELM327: USB, Bluetooth or Wi-Fi?

- **USB** is the most reliable: no pairing and no radio. First choice for a laptop.
- **Bluetooth LE** needs no pairing and is the only Bluetooth an iPhone opens to every app.
- **Classic Bluetooth** is what most cheap plugs have. It is paired once with a PIN, usually `1234` or `0000`.
- **Wi-Fi** works everywhere without a driver, but the device has no internet while it is in the adapter's network.

## Beware of clones

Many cheap adapters say that they are version 1.5 or 2.1, but only know the commands of a much older one. Often that is
enough for the engine. When something odd happens, the **Adapter** page in Pro mode tests what yours can really do: it
compares what the adapter *reports* with how it *behaves*. Caruspex never writes anything to the adapter.

<img src="../screenshot-adapter.png" alt="Adapter test comparing the reported with the real version" width="700">

## When an OBDLink is worth it

OBDLink adapters have an STN chip that knows everything an ELM327 does and more. Caruspex asks up to 24 live values in one
go with it instead of 6, and some models reach the extra body networks of Ford (MS-CAN) and General Motors (SW-CAN).

> On an iPhone the version from TestFlight can use the **OBDLink MX+**, but it has not been tried with a real one yet. The **OBDLink LX does not work with an iPhone in Caruspex**, because it uses classic Bluetooth. The OBDLink CX uses Bluetooth LE.

## What does not work

- "HEX-USB" interfaces with their own firmware: they do not pass the K-line through.
- The D-CAN mode of K+DCAN cables. Caruspex uses the K-line mode of these cables only.

Next: [First connection](First-connection.md).
