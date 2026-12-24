<!-- en: 210e3d1b -->
# Bauen und Testen

Die vollständige Anleitung ist [CONTRIBUTING.md](../../CONTRIBUTING.md). Diese Seite bringt dich in Gang.

## Was du brauchst

- Rust {{rust}} oder neuer mit `rustfmt` und `clippy`
- Node 26 mit npm
- Python 3.12 für die Werkzeuge (nur Standardbibliothek); unter Windows schreibst du `py -I` statt `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: die WebView2-Laufzeit, die Windows 10 und 11 mitbringen

## Der erste Build

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

Die Oberfläche wird in die App eingebaut, baue sie also vor dem ersten `cargo`-Befehl und nach Änderungen in `app/src`.

## Während der Arbeit

| Befehl | Was du bekommst |
|---|---|
| `npm --prefix app run dev:app` | die App mit Live-Reload |
| `npm --prefix app run dev` | nur die Oberfläche im Browser, unter `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | das Kommandozeilenwerkzeug mit dem Demo-Auto |
| `python tools/mock_elm327.py --can` | ein nachgebildeter Adapter unter `127.0.0.1:35000` |

Nimm für Tests eine eigene Garage, damit deine sauber bleibt: Setz `CARUSPEX_GARAGE` auf eine Datei oder
`CARUSPEX_PROFILE_DIR` auf einen Ordner.

## Tests

Kein Test braucht ein Auto oder einen Adapter.

```bash
cargo test --workspace
npm --prefix app test
```

Alles, was ein Pull Request bestehen muss, läuft mit einem Befehl, offline:

```bash
bash tools/check_all.sh
```

Er macht nach einem Fehler weiter und listet am Ende alle auf. Die CI führt dasselbe unter Windows, Linux und macOS aus und
baut die Pakete.

## Dein Pull Request

1. Eine Korrektur oder eine Funktion, gegen `main`.
2. Sag, was sich geändert hat, warum und wie du es getestet hast: Demo-Auto, Mitschnitt oder ein echtes Auto.
3. Halte dich an die [Codestil- und Sicherheitsregeln](Code-style-and-safety-rules.md).
4. Dein Beitrag wird unter der MIT-Lizenz veröffentlicht.
