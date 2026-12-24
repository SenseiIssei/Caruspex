<!-- en: 210e3d1b -->
# Compilazione e test

La guida completa è [CONTRIBUTING.md](../../CONTRIBUTING.md). Questa pagina ti aiuta a partire.

## Cosa ti serve

- Rust {{rust}} o più recente con `rustfmt` e `clippy`
- Node 26 con npm
- Python 3.12 per gli strumenti (solo libreria standard); su Windows scrivi `py -I` invece di `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: il runtime WebView2, che Windows 10 e 11 hanno già

## Prima compilazione

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

L'interfaccia viene incorporata nell'app, quindi compilala prima del primo comando `cargo` e dopo le modifiche in `app/src`.

## Mentre lavori

| Comando | Cosa ottieni |
|---|---|
| `npm --prefix app run dev:app` | l'app con ricaricamento automatico |
| `npm --prefix app run dev` | solo l'interfaccia in un browser, su `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | lo strumento da riga di comando con l'auto demo |
| `python tools/mock_elm327.py --can` | un adattatore simulato su `127.0.0.1:35000` |

Per i test usa un garage separato, così il tuo resta pulito: imposta `CARUSPEX_GARAGE` su un file o `CARUSPEX_PROFILE_DIR` su
una cartella.

## Test

Nessun test richiede un'auto o un adattatore.

```bash
cargo test --workspace
npm --prefix app test
```

Tutto quello che una pull request deve superare si esegue con un solo comando, offline:

```bash
bash tools/check_all.sh
```

Continua anche dopo un errore e alla fine li elenca tutti. La CI esegue lo stesso su Windows, Linux e macOS e compila i
pacchetti.

## La tua pull request

1. Una correzione o una funzione, rispetto a `main`.
2. Spiega cosa è cambiato, perché e come l'hai testato: auto demo, registrazione o un'auto vera.
3. Segui lo [stile del codice e le regole di sicurezza](Code-style-and-safety-rules.md).
4. Il tuo contributo viene pubblicato con licenza MIT.
