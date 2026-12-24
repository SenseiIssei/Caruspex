<!-- en: 210e3d1b -->
# Compilar y probar

La guía completa es [CONTRIBUTING.md](../../CONTRIBUTING.md). Esta página te pone en marcha.

## Qué necesitas

- Rust {{rust}} o posterior con `rustfmt` y `clippy`
- Node 26 con npm
- Python 3.12 para las herramientas (solo la biblioteca estándar); en Windows escribe `py -I` en lugar de `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: el entorno de ejecución WebView2, que Windows 10 y 11 ya tienen

## Primera compilación

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

La interfaz va incorporada en la app, así que compílala antes del primer comando `cargo` y después de cambiar algo en `app/src`.

## Mientras trabajas

| Comando | Qué obtienes |
|---|---|
| `npm --prefix app run dev:app` | la app con recarga en vivo |
| `npm --prefix app run dev` | solo la interfaz en un navegador, en `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | la herramienta de línea de comandos con el coche de demostración |
| `python tools/mock_elm327.py --can` | un adaptador simulado en `127.0.0.1:35000` |

Usa un garaje aparte para las pruebas, para que el tuyo quede limpio: asigna a `CARUSPEX_GARAGE` un archivo o a `CARUSPEX_PROFILE_DIR` una
carpeta.

## Pruebas

Ninguna prueba necesita un coche ni un adaptador.

```bash
cargo test --workspace
npm --prefix app test
```

Todo lo que un pull request tiene que superar se ejecuta con un solo comando, sin conexión:

```bash
bash tools/check_all.sh
```

Sigue adelante después de un fallo y al final los enumera todos. La CI ejecuta lo mismo en Windows, Linux y macOS y genera los
paquetes.

## Tu pull request

1. Una corrección o una función, contra `main`.
2. Di qué ha cambiado, por qué y cómo lo has probado: coche de demostración, grabación o un coche real.
3. Sigue el [estilo de código y las reglas de seguridad](Code-style-and-safety-rules.md).
4. Tu aportación se publica bajo la licencia MIT.
