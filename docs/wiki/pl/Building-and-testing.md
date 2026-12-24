<!-- en: 210e3d1b -->
# Budowanie i testy

Pełny przewodnik to [CONTRIBUTING.md](../../CONTRIBUTING.md). Ta strona pomaga zacząć.

## Czego potrzebujesz

- Rust {{rust}} lub nowszy z `rustfmt` i `clippy`
- Node 26 z npm
- Python 3.12 do narzędzi (tylko biblioteka standardowa); w Windows pisz `py -I` zamiast `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: środowisko WebView2, które Windows 10 i 11 już mają

## Pierwsze budowanie

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

Interfejs jest wbudowany w aplikację, więc zbuduj go przed pierwszym poleceniem `cargo` i po zmianach w `app/src`.

## Podczas pracy

| Polecenie | Co dostajesz |
|---|---|
| `npm --prefix app run dev:app` | aplikację z przeładowaniem na żywo |
| `npm --prefix app run dev` | sam interfejs w przeglądarce, pod `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | narzędzie wiersza poleceń z samochodem demo |
| `python tools/mock_elm327.py --can` | symulowany adapter pod `127.0.0.1:35000` |

Do testów używaj osobnego garażu, żeby twój pozostał czysty: ustaw `CARUSPEX_GARAGE` na plik albo `CARUSPEX_PROFILE_DIR` na
folder.

## Testy

Żaden test nie wymaga auta ani adaptera.

```bash
cargo test --workspace
npm --prefix app test
```

Wszystko, co pull request musi przejść, uruchamia jedno polecenie, offline:

```bash
bash tools/check_all.sh
```

Po błędzie działa dalej i na końcu wypisuje wszystkie. CI uruchamia to samo w Windows, Linux i macOS i buduje
pakiety.

## Twój pull request

1. Jedna poprawka albo jedna funkcja, do gałęzi `main`.
2. Napisz, co się zmieniło, dlaczego i jak to przetestowałeś: samochód demo, nagranie czy prawdziwe auto.
3. Trzymaj się [stylu kodu i zasad bezpieczeństwa](Code-style-and-safety-rules.md).
4. Twój wkład jest publikowany na licencji MIT.
