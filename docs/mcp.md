# Caruspex in AI programs (MCP server)

Claude Desktop, Claude Code, VS Code, Cursor and other programs that speak the
[Model Context Protocol](https://modelcontextprotocol.io) (MCP) can use Caruspex to read a car. You ask in your own
words ("what is wrong with my car?"), the AI picks the tools, and Caruspex does the reading.

The server is part of the command-line tool: `caruspex_cli mcp`. There is no second program to install and no Python.
It is started by the AI program, talks to it over the standard input and output, opens no network port and ends with
it.

**So far it has been tested with the built-in demo car, with recordings and with simulated adapters, not on a real
car.** Reports are welcome.

## Before you start

- **What the tools return goes to the AI you chose**, and with most programs that means to the servers of its maker.
  The VIN is shortened and serial numbers are left out for that reason. The garage of the Caruspex app is never read.
- **Only with the car parked**, never while driving.
- **An AI can be wrong.** Caruspex marks what was measured; what the AI concludes from it is its own. A fault code
  names a circuit, not the part to buy.
- An adapter serves one program at a time. Either disconnect the Caruspex app first, or let the AI read over the
  connection of the app, see [below](#reading-along-with-the-app).

## Setting it up

You need `caruspex_cli`. The Windows installer brings it along; for all systems there is a `caruspex_cli-...` package on
the [releases page](https://github.com/SenseiIssei/Caruspex/releases/latest). Use the full path of the program in the
entries below. On Windows every `\` in a JSON file has to be written twice.

Try it without a car first: ask the AI to connect to the demo car.

### Claude Desktop

Settings, Developer, Edit Config opens `claude_desktop_config.json` (Windows: `%APPDATA%\Claude\`, macOS:
`~/Library/Application Support/Claude/`, Linux: `~/.config/Claude/`). Enter this and restart Claude Desktop:

```json
{
  "mcpServers": {
    "caruspex": {
      "command": "C:\\Path\\to\\caruspex_cli.exe",
      "args": ["mcp"]
    }
  }
}
```

### Claude Code

```
claude mcp add --transport stdio --scope user caruspex -- /path/to/caruspex_cli mcp
```

`--scope user` makes it available in all your projects. `/mcp` in Claude Code shows whether it is connected.

### VS Code

With GitHub Copilot: run **MCP: Add Server** from the command palette, choose **Command (stdio)** and enter
`/path/to/caruspex_cli mcp`. Or write it into `~/.copilot/mcp-config.json` yourself (or, for one workspace, into
`.mcp.json` in its root):

```json
{
  "mcpServers": {
    "caruspex": {
      "type": "stdio",
      "command": "/path/to/caruspex_cli",
      "args": ["mcp"],
      "tools": ["*"]
    }
  }
}
```

The older `.vscode/mcp.json` belongs to a part of VS Code that is being removed.

### Cursor

`~/.cursor/mcp.json` for all projects, or `.cursor/mcp.json` in one project:

```json
{
  "mcpServers": {
    "caruspex": {
      "type": "stdio",
      "command": "/path/to/caruspex_cli",
      "args": ["mcp"]
    }
  }
}
```

### Any other program

A local server over stdio with the command `/path/to/caruspex_cli` and the argument `mcp`. Caruspex speaks the
versions 2026-07-28, 2025-11-25, 2025-06-18 and 2024-11-05 of the protocol.

The entries were checked against the instructions of these programs on 24 December 2026.

## What the AI can do

| Tool | What it does | Car needed |
|---|---|---|
| `explain_fault_code` | Meaning, urgency, usual causes and first checks for a code | no |
| `find_vehicle` | Vehicle catalog: where the OBD socket is, which plug, what can be diagnosed | no |
| `list_adapters` | Serial ports, CAN interfaces, demo car, released recordings | no |
| `connect`, `disconnect` | One connection at a time; closed by itself after ten minutes without use | |
| `identify_car` | Brand, model and year from the VIN | yes |
| `read_fault_codes` | Warning lamp and codes of engine and gearbox, with freeze frames on request | yes |
| `read_live_values` | Live values, once per call | yes |
| `check_readiness` | Self-tests of the exhaust system, for example before an emissions test | yes |
| `scan_control_units`, `get_control_unit` | Identity and codes of every control unit over UDS (CAN cars) | yes |
| `check_health` | The health check with a score from 0 (bad) to 100 (good) and what to do now, soon or later | yes |
| `clear_fault_codes` | Only with `--allow-clear`, see below | yes |

There are two ready questions (prompts) as well: "Check my car" and "Explain a fault code".

What `connect` takes:

| Id | Way |
|---|---|
| `app` | the connection of the running Caruspex app, while it is switched on there |
| `demo` | the built-in demo car |
| `serial:COM5` | USB adapter, or a Bluetooth adapter that is paired in the system and has a serial port. On macOS a port named after the serial number of the adapter is listed as `serial:cu.usbserial#1` |
| `wifi:192.168.0.10:35000` | Wi-Fi adapter at its usual address. Another address has to be released with `--wifi`; unlike the app, the server never tries other addresses by itself |
| `network` | network cable: BMW ENET or DoIP |
| `j2534:...`, `can:...` | CAN interfaces from the list |
| `stick:COM5` | CAN stick with a serial port, GVRET or SLCAN; `slcan:COM5` skips the question which of the two |
| `net:192.168.4.1:23` | CAN device on the network (GVRET or SLCAN), only at an address released with `--wifi-can` |
| `recording:...` | a recording from a released folder |

Bluetooth LE adapters do not work here directly, only over the Caruspex app.

**Toyota 4Runner, model years 2003 and 2004:** add `--no-can` to the arguments. Even an attempt over CAN can upset the
stability control of these cars.

## Reading along with the app

With the Caruspex app open and connected, the AI can use the connection of the app. That also works with adapters the
server cannot open itself, such as Bluetooth LE.

Switch it on in the app: Settings, **AI reads along**. It is off by default, is not saved and ends when you close
Caruspex. The entry in the AI program stays the same; the AI finds `app` in the list of adapters.

- **Only reading.** Clearing does not exist on this way, whatever arguments the server was started with. The VIN is
  shortened by the app itself, `--full-ids` has no effect here.
- **You come first.** When you click something that needs the adapter, the reading of the AI stops after the request in
  flight. While the app measures or records, the AI only gets the values the app reads anyway.
- **You see it.** The title bar shows that it is on and what is being read. A click there shows the last 20 requests and
  switches it off.
- Connecting is up to you. The AI cannot connect or disconnect the app, and it does not get at the garage. What it reads
  does not appear on the pages of the app and is not saved in the garage.
- Trucks, and cars the app talks to over the K-line or TP 2.0, are not possible this way.

App and server talk over a named pipe on Windows and a socket file on macOS and Linux that only your own user account
can open, not over the network. Other programs that run under your account could use it, too, while it is on.

Tested with the demo car only.

## What it cannot do

There is no tool for commands typed by hand, for coding, adaptations, output tests or service resets, and none that
reads the garage. That is not a setting: these tools do not exist. What does get sent goes through the same driver as
in the app.

## Options

What the server may do is decided by the arguments you start it with. The AI cannot change them.

| Argument | Effect |
|---|---|
| `--allow-recordings FOLDER` | Recordings (`.jsonl`) in this folder may be opened. Can be repeated |
| `--allow-clear FOLDER` | Adds the tool for clearing fault codes; the codes are saved in this folder first |
| `--wifi ADDRESS:PORT` | The Wi-Fi adapter the AI may open, instead of the usual `192.168.0.10:35000`. Only on the own network. Can be repeated |
| `--wifi-can ADDRESS:PORT` | A CAN device on the network (GVRET or SLCAN) the AI may open. Without it, none. Can be repeated |
| `--full-ids` | VIN and serial numbers in full. They then go to the AI |
| `--no-can` | Never try CAN |

Example: `"args": ["mcp", "--allow-recordings", "C:\\Users\\me\\Documents\\Recordings"]`

### Clearing fault codes

Without `--allow-clear` the tool is not there. With it, this happens every time:

1. Caruspex reads the codes and saves them, with the freeze frames, in a new file in the folder. If the codes cannot
   be read or saved, nothing is cleared. If only the freeze frames cannot be read, the question says so.
2. The AI program shows you a question of Caruspex with the codes in it. Only your yes there counts, not what the
   AI says about it. A program that cannot show such questions (MCP calls them elicitation) cannot clear.
3. Your yes is good for once, for five minutes, for this connection and for exactly these codes.
4. Caruspex clears the codes of engine and gearbox (OBD-II mode 04) and reads them again.

After a no the AI cannot have you asked again for ten minutes. If the connection breaks off while the car is clearing,
Caruspex says that it is not certain how it ended: connect again and read the codes.

A car that reports a speed is not cleared while it moves. A car that reports none is, but then the question says that
its speed could not be checked. Clearing repairs nothing, and it resets the readiness for the emissions test.

## If something does not work

- **The program does not show Caruspex:** run `caruspex_cli mcp` in a terminal. It must start and wait without a word
  (Ctrl+C ends it). If not, the path or an argument is wrong; the message says which.
- **"The adapter ... in use":** another program holds the port, usually the Caruspex app or a second AI program. With the
  app, [let the AI read along](#reading-along-with-the-app).
- **No fault codes for ABS or airbag:** these are in `scan_control_units`, not in `read_fault_codes`.
- **A call ends after a minute:** some programs give a tool only 60 seconds. A scan of an old car can take longer; raise
  the limit in the program (in Claude Code with `"timeout"` in the entry of the server).
- The log of the AI program shows what Caruspex writes to the standard error.
