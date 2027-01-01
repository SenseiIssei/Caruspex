# Installation

Every version is on the [releases page](https://github.com/SenseiIssei/Caruspex/releases/latest). The links below always
fetch the newest one. Download Caruspex only from there: copies from elsewhere may be changed.

| System | File | Notes |
|---|---|---|
| Windows 10 and 11 | [Installer](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | needs no admin rights |
| macOS 13 and newer, Apple Silicon | [Disk image](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | no Intel version |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | runs on almost every distribution |
| Debian, Ubuntu | [.deb package](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 and newer | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64-bit ARM, which is almost every phone |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | in test through TestFlight, not in the App Store |

The Windows and macOS packages are **not signed with a paid certificate**, so the system asks once before the first
start. How to make sure that a file is the real one is on
[Updates and verifying downloads](Updates-and-verifying-downloads.md).

All packages come from GitHub, which cannot always be reached from mainland China. If the download breaks off, try again
later or on another network. There is no official copy anywhere else. If you got a file from someone else, check it before you open it.

## Windows

1. Run the installer. It can also put the command line tool `caruspex_cli` on the search path, and it installs
   Microsoft's WebView2 runtime only if it is missing.
2. If SmartScreen says that the app is unknown, click **More info**, then **Run anyway**.

There is also a portable zip on the releases page: unpack it and start `caruspex.exe`.

USB adapters need a driver for the chip inside. Windows usually finds it by itself. If no COM port appears, see
[Troubleshooting](Troubleshooting.md#no-port-appears).

## macOS

1. Open the disk image and drag Caruspex to **Applications**.
2. The first start is refused. Open **System Settings**, **Privacy & Security**, and click **Open Anyway** at the bottom.
   That is needed once.

## Linux

The AppImage has to be made executable, then it starts and later updates itself:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

The .deb package is installed with `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Serial adapters belong to the group `dialout`. Add yourself once, then log out and back in:

```bash
sudo usermod -aG dialout $USER
```

## Android

Open the APK and allow your browser once to install unknown apps. Android asks because the app does not come from the
Play Store. What works on a phone and what does not is on [Phones and tablets](Phones-and-tablets.md).

## iPhone and iPad

The app exists and is in test through Apple's [TestFlight](https://testflight.apple.com/join/R3R5avF2). It is **not in the App Store yet**. What it can and cannot do is on [Phones and tablets](Phones-and-tablets.md#iphone-and-ipad).

## Only the command line tool

`caruspex_cli` comes with the Windows installer and also as its own archive for Windows, Linux and macOS on the releases
page. See [Command line](Command-line.md).

## Removing Caruspex

1. If you want your data gone too, first press **Delete all data** in the [settings](Settings.md).
2. Windows: **Settings**, **Apps**. macOS: drag Caruspex out of **Applications**. Linux: delete the AppImage or run
   `sudo apt remove caruspex`. Phone: delete the app, which deletes its data as well.

Reports and recordings that you saved yourself stay where you saved them.

## What it needs while it runs

At rest, all processes together take about 220 to 330 MB of memory, most of it the web view of the system that draws the
interface. The program itself takes less than 10 MB, and the processor is practically idle. How this is measured is in
[docs/performance.md](../performance.md).
