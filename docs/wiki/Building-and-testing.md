# Building and testing

The complete guide is [CONTRIBUTING.md](../../CONTRIBUTING.md). This page gets you started.

## What you need

- Rust {{rust}} or newer with `rustfmt` and `clippy`
- Node 26 with npm
- Python 3.12 for the tools (standard library only); on Windows write `py -I` instead of `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: the WebView2 runtime, which Windows 10 and 11 have

## First build

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

The interface is built into the app, so build it before the first `cargo` command and after changes in `app/src`.

## While you work

| Command | What you get |
|---|---|
| `npm --prefix app run dev:app` | the app with live reload |
| `npm --prefix app run dev` | only the interface in a browser, at `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | the command line tool with the demo car |
| `python tools/mock_elm327.py --can` | a simulated adapter at `127.0.0.1:35000` |

Use a garage of its own for tests, so that yours stays clean: set `CARUSPEX_GARAGE` to a file or `CARUSPEX_PROFILE_DIR` to a
folder.

## Tests

No test needs a car or an adapter.

```bash
cargo test --workspace
npm --prefix app test
```

Everything that a pull request has to pass runs with one command, offline:

```bash
bash tools/check_all.sh
```

It goes on after a failure and lists all of them at the end. The CI runs the same on Windows, Linux and macOS and builds the
packages.

## Your pull request

1. One fix or one feature, against `main`.
2. Say what changed, why, and how you tested it: demo car, recording or a real car.
3. Follow the [code style and safety rules](Code-style-and-safety-rules.md).
4. Your contribution is published under the MIT licence.
