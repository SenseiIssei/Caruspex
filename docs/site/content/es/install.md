# Instalar

Todas las versiones están en la [página de versiones de GitHub](https://github.com/SenseiIssei/Caruspex/releases/latest). Los paquetes aún no están firmados, así que Windows y macOS preguntan una vez antes del primer arranque.

No siempre se puede acceder a GitHub desde China continental. Si la descarga se corta, vuelve a intentarlo más tarde o con otra red. No hay ninguna copia oficial en otro sitio.

## Windows 10 y 11

| Archivo | Qué es |
|---|---|
| `Caruspex-<version>-windows-x64-setup.exe` | El instalador. No necesita permisos de administrador, puede añadir la herramienta de línea de comandos `caruspex_cli` a la ruta de búsqueda e instala el runtime de WebView2 solo si falta. |
| `Caruspex-<version>-windows-x64.zip` | Portable: descomprímelo y arranca `caruspex.exe`. |

En el primer arranque, Windows SmartScreen puede decir que la aplicación es desconocida: pulsa "Más información" y luego "Ejecutar de todas formas".

Los adaptadores USB necesitan un controlador para su chip USB. Windows 10 y 11 suelen encontrarlo solos; si no, consulta [ELM327 por USB](elm327-usb.md).

## macOS 13 y posteriores (Apple Silicon)

Descarga `Caruspex-<version>-macos.dmg`, ábrelo y arrastra Caruspex a Aplicaciones. La aplicación aún no está notarizada, por eso macOS rechaza el primer arranque. Abre entonces Ajustes del Sistema, Privacidad y seguridad, y pulsa abajo "Abrir igualmente". Solo hace falta una vez.

## Linux (x86_64)

| Archivo | Qué es |
|---|---|
| `Caruspex-<version>-linux-x86_64.AppImage` | Funciona en casi todas las distribuciones: hazlo ejecutable con `chmod +x` y arráncalo. También se actualiza solo. |
| `Caruspex-<version>-linux-amd64.deb` | Para Debian y Ubuntu: `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |

Para usar adaptadores serie sin `sudo`, añádete una vez al grupo `dialout` y luego cierra sesión y vuelve a entrar:

```
sudo usermod -aG dialout $USER
```

## Android 7 y posteriores

`Caruspex-<version>-android-arm64.apk`: Para teléfonos y tabletas con procesador ARM de 64 bits, que son casi todos. Abre el archivo y permite una vez que el navegador instale aplicaciones desconocidas. Android pregunta porque la app no viene de Play Store.

## iPhone y iPad

La app para iPhone está en pruebas con [TestFlight](iphone.md) y todavía no está en el App Store.

## Solo la herramienta de línea de comandos

Para scripts y servidores existe `caruspex_cli` sin interfaz gráfica, para Windows, Linux y macOS. `caruspex_cli help` muestra los comandos.

`caruspex_cli report` escribe el informe de diagnóstico como archivo PDF, sin la aplicación y con cualquier conexión que conocen los demás comandos (`--demo`, `--port`, `--tcp`, `--enet`, `--can`, `--replay`):

```
caruspex_cli report --demo report.pdf
caruspex_cli report --port COM5 --lang de report.pdf
```

El informe puede salir en alemán, inglés, español, francés, portugués, italiano, neerlandés e indonesio (`--lang`). En los demás idiomas sale en inglés, porque a las fuentes que trae todo visor de PDF les faltan sus letras.

`caruspex_cli log` escribe los valores en vivo como CSV, una línea por segundo o con la frecuencia que indique `--every`. Cada línea se guarda al momento, así que al parar con Ctrl+C no se pierde nada. Sin nombre de archivo, las líneas van a la salida estándar, para otros programas:

```
caruspex_cli log --port COM5 drive.csv
caruspex_cli log --demo --pids 0C,0D,05 --every 500 --seconds 60
```

## Actualizaciones

En cada instalación Caruspex pregunta una vez si debe buscar actualizaciones. Solo después de un sí pregunta a GitHub si hay una versión más nueva, y nada más. Una versión nueva solo se instala si su firma coincide con una de las dos claves integradas en la aplicación. La comprobación y la instalación automática se pueden cambiar en los ajustes en cualquier momento.

## Gestores de paquetes

Se están preparando paquetes para Homebrew, Flathub y Snap. Hasta que se publiquen, los archivos de arriba son la forma de instalar Caruspex.
