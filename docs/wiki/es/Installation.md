<!-- en: 93ca5945 -->
# Instalación

Todas las versiones están en la [página de versiones](https://github.com/SenseiIssei/Caruspex/releases/latest). Los enlaces de abajo descargan
siempre la más reciente. Descarga Caruspex solo desde ahí: las copias de otros sitios pueden estar modificadas.

| Sistema | Archivo | Notas |
|---|---|---|
| Windows 10 y 11 | [Instalador](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | no necesita permisos de administrador |
| macOS 13 y posteriores, Apple Silicon | [Imagen de disco](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | no hay versión para Intel |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | funciona en casi todas las distribuciones |
| Debian, Ubuntu | [paquete .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 y posteriores | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | ARM de 64 bits, es decir, casi todos los móviles |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | en pruebas mediante TestFlight, no está en la App Store |

Los paquetes de Windows y macOS **no están firmados con un certificado de pago**, así que el sistema pregunta una vez antes del primer
arranque. Cómo asegurarte de que un archivo es el auténtico está en
[Actualizaciones y comprobar descargas](Updates-and-verifying-downloads.md).

Todos los paquetes vienen de GitHub, al que no siempre se puede acceder desde China continental. Si la descarga se corta, vuelve a intentarlo
más tarde o con otra red. No hay ninguna copia oficial en otro sitio. Si el archivo te lo ha pasado otra persona, compruébalo antes de abrirlo.

## Windows

1. Ejecuta el instalador. También puede añadir la herramienta de línea de comandos `caruspex_cli` a la ruta de búsqueda, e instala
   el entorno WebView2 de Microsoft solo si falta.
2. Si SmartScreen dice que la app es desconocida, haz clic en **Más información** y después en **Ejecutar de todas formas**.

En la página de versiones hay además un zip portátil: descomprímelo y ejecuta `caruspex.exe`.

Los adaptadores USB necesitan un controlador para el chip que llevan dentro. Windows suele encontrarlo solo. Si no aparece ningún puerto COM, consulta
[Solución de problemas](Troubleshooting.md#no-port-appears).

## macOS

1. Abre la imagen de disco y arrastra Caruspex a **Aplicaciones**.
2. El primer arranque se rechaza. Abre **Ajustes del Sistema**, **Privacidad y seguridad**, y haz clic abajo en **Abrir igualmente**.
   Solo hace falta una vez.

## Linux

Hay que hacer ejecutable el AppImage; después arranca y más adelante se actualiza solo:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

El paquete .deb se instala con `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Los adaptadores serie pertenecen al grupo `dialout`. Añádete una vez y después cierra la sesión y vuelve a iniciarla:

```bash
sudo usermod -aG dialout $USER
```

## Android

Abre el APK y permite una vez a tu navegador instalar aplicaciones desconocidas. Android lo pide porque la app no viene de
Play Store. Qué funciona en un móvil y qué no está en [Móviles y tabletas](Phones-and-tablets.md).

## iPhone y iPad

La app existe y está en pruebas mediante [TestFlight](https://testflight.apple.com/join/R3R5avF2) de Apple. **Todavía no está en la App Store**.
Lo que puede y no puede hacer está en [Móviles y tabletas](Phones-and-tablets.md#iphone-and-ipad).

## Solo la herramienta de línea de comandos

`caruspex_cli` viene con el instalador de Windows y también como archivo propio para Windows, Linux y macOS en la página de
versiones. Consulta [Línea de comandos](Command-line.md).

## Desinstalar Caruspex

1. Si quieres que desaparezcan también tus datos, pulsa antes **Borrar todos los datos** en los [ajustes](Settings.md).
2. Windows: **Configuración**, **Aplicaciones**. macOS: arrastra Caruspex fuera de **Aplicaciones**. Linux: borra el AppImage o ejecuta
   `sudo apt remove caruspex`. Móvil: borra la app, lo que también borra sus datos.

Los informes y grabaciones que hayas guardado tú se quedan donde los guardaste.

## Qué necesita mientras funciona

En reposo, todos los procesos juntos ocupan unos 220 a 330 MB de memoria, la mayor parte para la vista web del sistema que dibuja la
interfaz. El programa en sí ocupa menos de 10 MB, y el procesador está prácticamente parado. Cómo se mide esto está en
[docs/performance.md](../performance.md).
