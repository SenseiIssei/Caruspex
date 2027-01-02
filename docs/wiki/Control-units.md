# Control units

A car has many small computers. A simple reader only asks the engine. The page **All control units** (Pro mode) asks every
one it can reach: ABS, airbag, instrument cluster, climate control and more.

<img src="../screenshot-ecus.png" alt="List of control units with their faults" width="800">

## A scan

1. Connect with the ignition on and open **All control units**.
2. Start the scan. It only reads.
3. Each unit shows its name, part number, software version and faults with the kind of failure, such as a short circuit.

Caruspex takes the address list of the detected brand. You can also search all usual addresses, which takes longer. Every
complete scan is kept in the [garage](Garage-and-backup.md) and compared with the one before.

## Good to know

- **A unit that does not answer** may simply not be fitted, or it is asleep. Some units keep quiet for about five seconds after a
  question to all units. If one is missing that should be there, Caruspex waits and asks it once more.
- **Response time and silence**: when a unit only answered after being asked again, its details can show how long it stayed
  silent and how quickly it answers, including the time the adapter takes. This silence is not a fault.
- **A unit that refuses** is shown as "not readable", never as "no faults". The result names the units that could not be read.
- **When the connection breaks off** during a scan, the units after that are shown as "not asked", not as "not fitted".
- **Cars without CAN** often let an ELM327 reach only the engine. Engine faults, live values and readiness still work there.
- **Alarm**: a few cars can set off their alarm when a certain unit is asked. Caruspex leaves that unit out and says so.
  It is only asked when you press **Ask it anyway**.
- **Extra networks**: with a matching OBDLink adapter the body units of Ford (MS-CAN) and General Motors (SW-CAN) can be
  asked as well. At a Mazda, Caruspex listens on pins 3 and 11 with such an adapter and asks there only when the car
  talks.
- **Clearing** works per unit and only for units that the last scan found. Caruspex asks first.

## Which way reaches what

| Car | Way |
|---|---|
| most cars from about 2008 | ELM327 or OBDLink over CAN (UDS) |
| VW, Audi, Seat, Skoda, about 2004 to 2012 | VW TP 2.0 over an adapter or a CAN interface |
| VW, Audi, Seat, Skoda, about 1990 to 2004 | OBDLink, KKL cable, see [Older VW and BMW cars](Older-VW-and-BMW-cars.md) |
| BMW and Mini from the F series | ENET cable or ELM327 |
| cars with DoIP, from about 2016 | network cable; the address lists are still short |
| trucks and buses | SAE J1939 |

{{units}} control units in {{unit-families}} brand families are known by name and address. Some newer cars let nobody but
the maker's own tools past their gateway. Caruspex does not try to get around that.
