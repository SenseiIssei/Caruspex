<!-- en: 210e3d1b -->
# Sestavení a testy

Úplný návod je [CONTRIBUTING.md](../../CONTRIBUTING.md). Tato stránka vás rozjede.

## Co potřebujete

- Rust {{rust}} nebo novější s `rustfmt` a `clippy`
- Node 26 s npm
- Python 3.12 pro nástroje (jen standardní knihovna); ve Windows pište `py -I` místo `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: modul runtime WebView2, který Windows 10 a 11 mají

## První sestavení

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

Rozhraní je zabudované v aplikaci, takže ho sestavte před prvním příkazem `cargo` a po změnách v `app/src`.

## Při práci

| Příkaz | Co dostanete |
|---|---|
| `npm --prefix app run dev:app` | aplikaci s okamžitým obnovováním |
| `npm --prefix app run dev` | jen rozhraní v prohlížeči, na `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | nástroj pro příkazový řádek s demo autem |
| `python tools/mock_elm327.py --can` | simulovaný adaptér na `127.0.0.1:35000` |

Pro testy používejte vlastní garáž, ať ta vaše zůstane čistá: nastavte `CARUSPEX_GARAGE` na soubor nebo
`CARUSPEX_PROFILE_DIR` na složku.

## Testy

Žádný test nepotřebuje auto ani adaptér.

```bash
cargo test --workspace
npm --prefix app test
```

Všechno, čím musí pull request projít, spustí jeden příkaz, offline:

```bash
bash tools/check_all.sh
```

Po chybě pokračuje dál a na konci všechny vypíše. CI spouští totéž na Windows, Linuxu a macOS a sestavuje balíčky.

## Váš pull request

1. Jedna oprava nebo jedna funkce, proti větvi `main`.
2. Napište, co se změnilo, proč a jak jste to testovali: demo auto, záznam nebo skutečné auto.
3. Dodržujte [styl kódu a bezpečnostní pravidla](Code-style-and-safety-rules.md).
4. Váš příspěvek se zveřejňuje pod licencí MIT.
