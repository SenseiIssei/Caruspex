<!-- en: 210e3d1b -->
# Compiler et tester

Le guide complet est [CONTRIBUTING.md](../../CONTRIBUTING.md). Cette page vous permet de démarrer.

## Ce qu'il vous faut

- Rust {{rust}} ou plus récent avec `rustfmt` et `clippy`
- Node 26 avec npm
- Python 3.12 pour les outils (bibliothèque standard seulement) ; sous Windows, écrivez `py -I` au lieu de `python`
- Linux : `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows : le runtime WebView2, que Windows 10 et 11 possèdent déjà

## Première compilation

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

L'interface est intégrée à l'application : compilez-la donc avant la première commande `cargo` et après toute modification dans `app/src`.

## Pendant que vous travaillez

| Commande | Ce que vous obtenez |
|---|---|
| `npm --prefix app run dev:app` | l'application avec rechargement à chaud |
| `npm --prefix app run dev` | seulement l'interface dans un navigateur, à `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | l'outil en ligne de commande avec la voiture de démo |
| `python tools/mock_elm327.py --can` | un adaptateur simulé à `127.0.0.1:35000` |

Utilisez un garage à part pour les tests, pour que le vôtre reste propre : faites pointer `CARUSPEX_GARAGE` vers un fichier ou `CARUSPEX_PROFILE_DIR` vers un dossier.

## Tests

Aucun test n'a besoin d'une voiture ou d'un adaptateur.

```bash
cargo test --workspace
npm --prefix app test
```

Tout ce qu'une pull request doit réussir se lance avec une seule commande, hors ligne :

```bash
bash tools/check_all.sh
```

Le script continue après un échec et les liste tous à la fin. La CI fait la même chose sous Windows, Linux et macOS et construit les paquets.

## Votre pull request

1. Une correction ou une fonction, contre `main`.
2. Dites ce qui a changé, pourquoi et comment vous l'avez testé : voiture de démo, enregistrement ou vraie voiture.
3. Suivez le [style de code et les règles de sécurité](Code-style-and-safety-rules.md).
4. Votre contribution est publiée sous licence MIT.
