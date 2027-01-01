<!-- en: 93ca5945 -->
# Installation

Alle Versionen findest du auf der [Release-Seite](https://github.com/SenseiIssei/Caruspex/releases/latest). Die Links unten
holen immer die neueste. Lade Caruspex nur von dort herunter: Kopien von anderswo könnten verändert sein.

| System | Datei | Hinweise |
|---|---|---|
| Windows 10 und 11 | [Installationsprogramm](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | braucht keine Administratorrechte |
| macOS 13 und neuer, Apple Silicon | [Disk-Image](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | keine Intel-Version |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | läuft auf fast jeder Distribution |
| Debian, Ubuntu | [.deb-Paket](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 und neuer | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64-Bit-ARM, also fast jedes Handy |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | im Test über TestFlight, nicht im App Store |

Die Pakete für Windows und macOS sind **nicht mit einem bezahlten Zertifikat signiert**, deshalb fragt das System vor dem
ersten Start einmal nach. Wie du sicherstellst, dass eine Datei die echte ist, steht unter
[Updates und Downloads prüfen](Updates-and-verifying-downloads.md).

Alle Pakete kommen von GitHub, und das ist vom chinesischen Festland aus nicht immer erreichbar. Bricht der Download ab, versuch es
später noch einmal oder über ein anderes Netz. Eine offizielle Kopie an anderer Stelle gibt es nicht. Hast du eine Datei von
jemand anderem, prüfe sie, bevor du sie öffnest.

## Windows

1. Starte das Installationsprogramm. Es kann auch das Kommandozeilenwerkzeug `caruspex_cli` in den Suchpfad legen, und es
   installiert die WebView2-Laufzeit von Microsoft nur, wenn sie fehlt.
2. Wenn SmartScreen meldet, dass die App unbekannt ist, klicke auf **Weitere Informationen** und dann auf
   **Trotzdem ausführen**.

Auf der Release-Seite gibt es außerdem ein portables Zip: entpacken und `caruspex.exe` starten.

USB-Adapter brauchen einen Treiber für den Chip darin. Meist findet Windows ihn von selbst. Wenn kein COM-Anschluss
erscheint, schau unter [Fehlersuche](Troubleshooting.md#no-port-appears) nach.

## macOS

1. Öffne das Disk-Image und zieh Caruspex in den Ordner **Programme**.
2. Der erste Start wird abgelehnt. Öffne die **Systemeinstellungen**, **Datenschutz & Sicherheit**, und klicke unten auf
   **Dennoch öffnen**. Das ist nur einmal nötig.

## Linux

Das AppImage muss ausführbar gemacht werden, dann startet es und aktualisiert sich später selbst:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Das .deb-Paket wird mit `apt` installiert:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Serielle Adapter gehören zur Gruppe `dialout`. Trag dich einmal ein, dann melde dich ab und wieder an:

```bash
sudo usermod -aG dialout $USER
```

## Android

Öffne die APK und erlaube deinem Browser einmal, unbekannte Apps zu installieren. Android fragt, weil die App nicht aus dem
Play Store kommt. Was auf dem Handy geht und was nicht, steht unter [Handys und Tablets](Phones-and-tablets.md).

## iPhone und iPad

Die App gibt es schon und wird über Apples [TestFlight](https://testflight.apple.com/join/R3R5avF2) getestet. Sie ist **noch nicht im App Store**.
Was sie kann und was nicht, steht unter
[Handys und Tablets](Phones-and-tablets.md#iphone-and-ipad).

## Nur das Kommandozeilenwerkzeug

`caruspex_cli` kommt mit dem Windows-Installationsprogramm und liegt außerdem als eigenes Archiv für Windows, Linux und
macOS auf der Release-Seite. Siehe [Kommandozeile](Command-line.md).

## Caruspex entfernen

1. Wenn auch deine Daten weg sollen, drück zuerst in den [Einstellungen](Settings.md) auf **Alle Daten löschen**.
2. Windows: **Einstellungen**, **Apps**. macOS: Zieh Caruspex aus dem Ordner **Programme**. Linux: Lösche das AppImage oder
   führe `sudo apt remove caruspex` aus. Handy: Lösche die App, dabei werden auch ihre Daten gelöscht.

Berichte und Mitschnitte, die du selbst gespeichert hast, bleiben dort, wo du sie gespeichert hast.

## Was es im Betrieb braucht

Im Leerlauf belegen alle Prozesse zusammen etwa 220 bis 330 MB Arbeitsspeicher, das meiste davon die Webansicht des
Systems, die die Oberfläche zeichnet. Das Programm selbst braucht weniger als 10 MB, und der Prozessor ist praktisch
untätig. Wie das gemessen wird, steht in [docs/performance.md](../performance.md).
