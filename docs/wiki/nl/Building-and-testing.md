<!-- en: 210e3d1b -->
# Bouwen en testen

De volledige handleiding is [CONTRIBUTING.md](../../CONTRIBUTING.md). Met deze pagina kom je op gang.

## Wat je nodig hebt

- Rust {{rust}} of nieuwer met `rustfmt` en `clippy`
- Node 26 met npm
- Python 3.12 voor de tools (alleen de standaardbibliotheek); op Windows schrijf je `py -I` in plaats van `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: de WebView2-runtime, die Windows 10 en 11 al hebben

## Eerste build

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

De interface wordt in de app ingebouwd, dus bouw die vóór het eerste `cargo`-commando en na wijzigingen in `app/src`.

## Tijdens het werk

| Commando | Wat je krijgt |
|---|---|
| `npm --prefix app run dev:app` | de app met live herladen |
| `npm --prefix app run dev` | alleen de interface in een browser, op `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | het opdrachtregelprogramma met de demo-auto |
| `python tools/mock_elm327.py --can` | een gesimuleerde adapter op `127.0.0.1:35000` |

Gebruik voor tests een aparte garage, zodat die van jou schoon blijft: zet `CARUSPEX_GARAGE` op een bestand of
`CARUSPEX_PROFILE_DIR` op een map.

## Tests

Geen enkele test heeft een auto of adapter nodig.

```bash
cargo test --workspace
npm --prefix app test
```

Alles waar een pull request doorheen moet, draait met één commando, offline:

```bash
bash tools/check_all.sh
```

Het gaat na een fout gewoon door en zet ze aan het eind allemaal op een rij. De CI draait hetzelfde op Windows, Linux en
macOS en bouwt de pakketten.

## Jouw pull request

1. Eén reparatie of één functie, tegen `main`.
2. Zeg wat er veranderd is, waarom, en hoe je het getest hebt: demo-auto, opname of een echte auto.
3. Volg de [codestijl en veiligheidsregels](Code-style-and-safety-rules.md).
4. Je bijdrage wordt onder de MIT-licentie gepubliceerd.
