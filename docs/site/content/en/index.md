# Caruspex

Caruspex is a free diagnostics program for cars and motorcycles. It runs on Windows, Linux and macOS, speaks 18 languages and works with the adapters people really own: the cheap ELM327 plug, an OBDLink, a KKL cable for older Volkswagen group cars, an ENET cable for BMW, and professional CAN interfaces.

![The overview with live gauges](screenshot-overview.png)

{{start}}

## What it does

- Reads and clears fault codes, explains them in plain words and says whether you may keep driving.
- Shows live values: temperatures, speed, mixture, boost, battery voltage and many more, as numbers and as charts.
- Asks every control unit of the car, not only the engine, as far as the car and the adapter allow it.
- Checks a used car before you buy it: does the VIN match, do the mileages agree, were faults cleared shortly before?
- Shows the car as a glass model in which faults and values light up where they belong.
- Tells you what to do next: stop now, go to the workshop soon, or it can wait.

## Where to begin

1. [Install Caruspex](install.md) on your computer.
2. Follow the [first steps](first-steps.md): try the demo car, then connect your own.
3. Look up your adapter under [adapters and interfaces](interfaces.md).
4. Read what Caruspex stores and sends under [privacy](privacy.md). In short: nothing leaves your computer unless you share it yourself.

> Caruspex mostly reads. It writes only after asking you: clearing fault codes and, over the VAG KKL cable, the output test and the throttle basic setting (only over KWP1281). It never codes control units, never changes the mileage and never touches the immobiliser.

## Without installing

- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=en) reads and clears fault codes right in the browser, through an ELM327 adapter over USB or Bluetooth LE. It runs in Chrome and Edge. It is a prototype and has so far only been tested against the Caruspex emulator.
- The [fault code database](https://senseiissei.github.io/Caruspex/en/dtc/index.html) explains more than 3,400 generic codes, each on its own page: meaning, urgency, common causes and what you can check yourself.

## Honest state

Caruspex is built after the specifications and tested against simulated control units, fake gateways and fake drivers. Checked on real hardware so far: an OBDLink with the STN2232 chip, without a car, and a KKL cable on an Audi A6 C5 (2001), where engine, ABS and airbag answered. If you try Caruspex on your car, please send a [test report](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): every report makes the list of tested cars longer.
