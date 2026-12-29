# AI programs

An AI program on your computer can read the car through Caruspex. You ask in your own words, for example "What is wrong with
my car?", the AI picks the question, and Caruspex does the reading. This works with every program that speaks the *Model
Context Protocol* (MCP).

**So far this has only been tested with the demo car, with recordings and with simulated adapters, not on a real car.**

## Before you start

- **The answers go to the AI you chose**, with most programs to the servers of its maker. That is why the VIN is shortened
  and serial numbers are left out. The garage is never read.
- **Only with the car parked**, never while driving.
- **An AI can be wrong.** Caruspex says what was measured. What the AI makes of it is its own. A fault code names a circuit,
  not the part to buy.

## Setting it up

1. You need the [command line tool](Command-line.md) `caruspex_cli`. The Windows installer brings it along.
2. Enter it in your AI program as a local server: the full path of `caruspex_cli` as the command and `mcp` as the argument.
   The exact entry for each program is in [docs/mcp.md](../mcp.md#setting-it-up).
3. Try it without a car: ask the AI to connect to the demo car.

The AI program starts Caruspex by itself and ends it again. No network port is opened.

## What the AI can do

| It can | Car needed |
|---|---|
| explain a fault code, find a model and its socket, list the adapters | no |
| read faults, live values, readiness, the control units and the health check | yes |
| clear faults of engine and gearbox, only if you allowed it at the start | yes |

There is no coding, no output test and no command typed by hand. These tools do not exist there.

## Letting it read along with the app

When Caruspex is open and connected, the AI can use this connection, also with Bluetooth LE adapters, which it cannot open by
itself. Switch it on in the [settings](Settings.md) under **AI reads along**. It ends when you close Caruspex.

- The AI can only read there. Clearing is not possible this way.
- What you click comes first. You can minimize Caruspex or work in another window, the AI reads on.
- For a car without a VIN the model you picked in Caruspex counts for the AI too.
- The title bar shows that it is on and what is being read. **What the AI has read** lists the last requests.

## Allowing it to clear faults

Without the argument `--allow-clear` and a folder, the AI cannot clear anything. With it, Caruspex first saves the codes into
this folder. Then your AI program shows a question from Caruspex with the codes in it. Only your yes there counts, and only
once. Read [what clearing does](Faults-and-what-to-do.md#clearing-faults) first.

## Good to know

- An adapter serves one program at a time. Disconnect the app first, or let the AI read along.
- A Wi-Fi adapter at another address than `192.168.0.10:35000` has to be allowed with `--wifi`.
- **Toyota 4Runner of 2003 and 2004:** add `--no-can`, see
  [Protocols](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Every argument and help with problems are in [docs/mcp.md](../mcp.md).
