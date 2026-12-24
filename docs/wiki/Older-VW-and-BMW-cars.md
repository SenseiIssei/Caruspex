# Older VW and BMW cars

These pages are for cars that are older than CAN diagnosis. They are in Pro mode under **Older cars (K-Line)** and use a
cable with a serial chip instead of an ELM327. They work on a computer, not on a phone.

## VW, Audi, Seat and Skoda with a KKL cable

A KKL cable (VAG 409.1) reaches every control unit of cars from about 1990 to 2004. Caruspex speaks KWP1281 and KWP2000 and
finds out by itself which one the unit uses.

| Page | What it does |
|---|---|
| First test on the car | checks the cable and the car step by step, only reads, best place to start |
| Control units via KKL | scan, faults, measuring blocks |
| Throttle body | basic setting of the throttle |
| Adaptation and output tests | reads adaptation channels, runs the output test |

### Setting up the cable

1. Take a cable with a genuine FTDI chip if you can. The cheapest clones lose bytes.
2. On Windows set the **latency timer** of the port to 1 ms: Device Manager, Ports, your cable, Port Settings, Advanced.
3. Plug it straight into the computer, without a USB hub, and close other diagnostic programs.
4. Test it without the car: `caruspex_cli kklcheck --port COM3`

### What is limited, and why

- **Basic setting** of the throttle: only over KWP1281, only for the engine, only blocks 060 and 098. Over KWP2000 and
  TP 2.0 it is closed, because no safe way is documented. Please do not use it over those protocols in versions before 0.32.
- **Output test**: only for the engine (01), air conditioning (08) and central electrics (09). It moves real parts, so it
  stays closed for airbag, brakes, steering and everything else.
- **Adaptation channels** are read only. A wrong value in the wrong channel can disable a car.

Everything that moves a part asks first. Park the car, engine off, hands out of the engine bay.

## BMW E series over the K-line

With a **K+DCAN cable** in K-line position, the page **BMW via K-line** asks the control units of the E36 to E90 up to
about March 2007 over DS2, KWP2000 and BMW-FAST. A scan takes about half a minute.

- Shown are the units with their identification and faults. BMW publishes no texts for these codes, so most are plain numbers.
- Clearing is possible after a question. Coding, adaptation and output tests do not exist here.
- The D-CAN position of the cable is not supported.

> This part was only tested against simulated cars so far, not on a real BMW. A [report](Reporting-a-problem.md) helps.

For BMW and Mini from the F series on use an ENET cable or an ELM327, see [Control units](Control-units.md).

More about the cables: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
