# Demo car

The demo car is built into Caruspex. It is a simulated adapter with a simulated car behind it, so every page can be tried
without a car, an adapter or the internet.

## Starting it

- In the app: **Connect**, then **Demo car**.
- From a terminal: `caruspex --demo`, or with the command line tool `caruspex_cli read --demo`.

## What it simulates

- A modern petrol car on CAN that starts, warms up at idle and then repeats a drive: accelerate, cruise, brake, stand.
- An engine and a gearbox control unit with stored and pending faults, freeze frame, readiness and component tests.
- ABS, airbag, instrument cluster and climate control, which only answer over UDS, as in a real car.
- Clearing: the faults go away and the readiness monitors start from zero, just like in reality.
- A truck with five control units on SAE J1939.
- For the KKL and BMW pages there are simulated cars in the port list: an Audi A2, a BMW E46 and a BMW E60.

The car is made up. Its faults and values say nothing about any real model.

## For developers

| Switch | What it does |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` or `obdlink-ex` | the demo adapter answers like an OBDLink with its extra networks |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | pulls the cable after that time, to see what a lost connection looks like |

A real session can be played back in the same way, see [recordings](Reports-and-recordings.md#recordings).
