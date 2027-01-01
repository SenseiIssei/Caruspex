# Install

Every release is on the [releases page on GitHub](https://github.com/SenseiIssei/Caruspex/releases/latest). The packages are not signed yet, so Windows and macOS ask once before the first start.

GitHub cannot always be reached from mainland China. If the download breaks off, try again later or on another network. There is no official copy anywhere else.

## Windows 10 and 11

| File | What it is |
|---|---|
| `Caruspex-<version>-windows-x64-setup.exe` | The installer. It needs no admin rights, can put the command-line tool `caruspex_cli` on the search path and installs the WebView2 runtime only if it is missing. |
| `Caruspex-<version>-windows-x64.zip` | Portable: unzip it and start `caruspex.exe`. |

On the first start Windows SmartScreen may say that the app is unknown: click "More info", then "Run anyway".

USB adapters need a driver for their USB chip. Windows 10 and 11 usually find it by themselves; if not, see [ELM327 over USB](elm327-usb.md).

## macOS 13 and newer (Apple Silicon)

Download `Caruspex-<version>-macos.dmg`, open it and drag Caruspex to Applications. The app is not notarised yet, so macOS refuses the first start. Then open System Settings, Privacy & Security, and click "Open Anyway" at the bottom. That is needed once.

## Linux (x86_64)

| File | What it is |
|---|---|
| `Caruspex-<version>-linux-x86_64.AppImage` | Runs on almost every distribution: make it executable with `chmod +x` and start it. It also updates itself. |
| `Caruspex-<version>-linux-amd64.deb` | For Debian and Ubuntu: `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |

To use serial adapters without `sudo`, add yourself to the `dialout` group once, then log out and back in:

```
sudo usermod -aG dialout $USER
```

## Android 8 and newer

`Caruspex-<version>-android-arm64.apk`: For phones and tablets with a 64-bit ARM processor, which is almost all of them. Open the file and allow your browser once to install unknown apps. Android asks because the app does not come from the Play Store.

## iPhone and iPad

The iPhone app is in test through [TestFlight](iphone.md) and not in the App Store yet.

## Command-line tool only

For scripts and servers there is `caruspex_cli` without the interface, for Windows, Linux and macOS. `caruspex_cli help` lists the commands.

`caruspex_cli report` writes the diagnostic report as a PDF file, without the app and over every connection the other commands know (`--demo`, `--port`, `--tcp`, `--enet`, `--can`, `--replay`):

```
caruspex_cli report --demo report.pdf
caruspex_cli report --port COM5 --lang de report.pdf
```

The report can be written in German, English, Spanish, French, Portuguese, Italian, Dutch and Indonesian (`--lang`). For the other languages it comes out in English, because the fonts every PDF viewer has built in lack their letters.

`caruspex_cli log` writes live values as CSV, one line per second or as often as `--every` says. Every line is saved at once, so a stop with Ctrl+C loses nothing. Without a file name the lines go to the standard output, for other programs:

```
caruspex_cli log --port COM5 drive.csv
caruspex_cli log --demo --pids 0C,0D,05 --every 500 --seconds 60
```

## Updates

On every installation Caruspex asks once whether it should look for updates. Only after a yes does it ask GitHub whether there is a newer version, and nothing else. A new version is only installed if its signature matches one of the two keys built into the app. The check and the automatic installation can be changed in the settings any time.

## Package managers

Packages for Homebrew, Flathub and Snap are being prepared. Until they are published, the files above are the way to install Caruspex.
