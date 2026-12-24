# Caruspex

**Caruspex reads what your car has stored and explains it in plain words.** It is a free diagnostics program for cars,
motorcycles and trucks: plug an adapter into the diagnostic socket, connect, and see the faults, what they mean, how
urgent they are and what to do next. It runs on Windows, Linux, macOS and Android, speaks 18 languages and works
without an account, without adverts and without the internet. An iPhone app is in test.

This wiki describes version **{{version}}**.

<img src="../screenshot-overview.png" alt="Start page of Caruspex with the demo car" width="800">

## Who it is for

- **Car owners** who want to know what a warning lamp means before they drive to a workshop.
- **People who buy a used car** and want to look behind a freshly cleared fault memory.
- **Hobby mechanics** who need live values, every control unit and the measuring blocks of older Volkswagen group cars.
- **Developers** who want an open diagnostics core in Rust, a command line tool or free data about cars.

## Where to start

| I want to ... | Page |
|---|---|
| install it | [Installation](Installation.md) |
| know which adapter to buy | [Choosing an adapter](Choosing-an-adapter.md) |
| connect to my car for the first time | [First connection](First-connection.md) |
| look around without a car | [Demo car](Demo-car.md) |
| understand a fault code | [Faults and what to do](Faults-and-what-to-do.md) |
| know whether my car is covered | [Vehicles and coverage](Vehicles-and-coverage.md) |
| fix a connection that does not work | [Troubleshooting](Troubleshooting.md) |
| use it in a script | [Command line](Command-line.md) |
| build or change it | [Building and testing](Building-and-testing.md) |

## Everything in this wiki

{{map}}

## Please read this first

- **Only a few real cars have been tried so far.** Most of Caruspex is tested against simulated control units. The honest
  list is on [Tested cars](Tested-cars.md), and a report from your car helps a lot.
- **Caruspex mostly reads.** What it can change in a car, and what it never does, is on
  [Safety and limits](Safety-and-limits.md).
- **Never operate it while driving.** Set it up with the car parked.

## Other places

- [Download the newest release](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Documentation website](https://senseiissei.github.io/Caruspex/en/index.html) in 18 languages
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), a prototype for Chrome and Edge that needs no installation
- [Fault code database](https://senseiissei.github.io/Caruspex/en/dtc/index.html), one page per generic code
- Questions: [ask in the discussions](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) or write to [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
