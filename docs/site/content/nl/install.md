# Installeren

Elke versie staat op de [releasepagina op GitHub](https://github.com/SenseiIssei/Caruspex/releases/latest). De pakketten zijn nog niet ondertekend, daarom vragen Windows en macOS één keer om bevestiging voor de eerste start.

GitHub is vanaf het Chinese vasteland niet altijd bereikbaar. Breekt de download af, probeer het dan later of via een ander netwerk opnieuw. Nergens anders is er een officiële kopie.

## Windows 10 en 11

| Bestand | Wat het is |
|---|---|
| `Caruspex-<version>-windows-x64-setup.exe` | Het installatieprogramma. Het heeft geen beheerdersrechten nodig, kan het opdrachtregelprogramma `caruspex_cli` aan het zoekpad toevoegen en installeert de WebView2-runtime alleen als die ontbreekt. |
| `Caruspex-<version>-windows-x64.zip` | Draagbaar: uitpakken en `caruspex.exe` starten. |

Bij de eerste start kan Windows SmartScreen melden dat de app onbekend is: klik op "Meer informatie" en dan op "Toch uitvoeren".

USB-adapters hebben een driver nodig voor hun USB-chip. Windows 10 en 11 vinden die meestal zelf; zo niet, kijk dan bij [ELM327 via USB](elm327-usb.md).

## macOS 13 en nieuwer (Apple Silicon)

Download `Caruspex-<version>-macos.dmg`, open het en sleep Caruspex naar Apps. De app is nog niet genotariseerd, daarom weigert macOS de eerste start. Open dan Systeeminstellingen, Privacy en beveiliging, en klik onderaan op "Open toch". Dat is maar één keer nodig.

## Linux (x86_64)

| Bestand | Wat het is |
|---|---|
| `Caruspex-<version>-linux-x86_64.AppImage` | Draait op bijna elke distributie: maak het uitvoerbaar met `chmod +x` en start het. Het werkt zichzelf ook bij. |
| `Caruspex-<version>-linux-amd64.deb` | Voor Debian en Ubuntu: `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |

Om seriële adapters zonder `sudo` te gebruiken, voeg je jezelf één keer toe aan de groep `dialout` en meld je je daarna af en weer aan:

```
sudo usermod -aG dialout $USER
```

## Android 8 en nieuwer

`Caruspex-<version>-android-arm64.apk`: Voor telefoons en tablets met een 64-bits ARM-processor, en dat zijn ze bijna allemaal. Open het bestand en sta de browser één keer toe onbekende apps te installeren. Android vraagt dat omdat de app niet uit de Play Store komt.

## iPhone en iPad

De iPhone-app wordt getest via [TestFlight](iphone.md) en staat nog niet in de App Store.

## Alleen het opdrachtregelprogramma

Voor scripts en servers is er `caruspex_cli` zonder interface, voor Windows, Linux en macOS. `caruspex_cli help` toont de opdrachten.

`caruspex_cli report` schrijft het diagnoserapport als pdf-bestand, zonder de app en via elke verbinding die de andere opdrachten kennen (`--demo`, `--port`, `--tcp`, `--enet`, `--can`, `--replay`):

```
caruspex_cli report --demo report.pdf
caruspex_cli report --port COM5 --lang de report.pdf
```

Het rapport kan in het Duits, Engels, Spaans, Frans, Portugees, Italiaans, Nederlands en Indonesisch (`--lang`). Voor de andere talen komt het in het Engels, omdat de lettertypen die elke pdf-lezer ingebouwd heeft hun letters missen.

`caruspex_cli log` schrijft livewaarden als CSV weg, één regel per seconde of zo vaak als `--every` aangeeft. Elke regel wordt meteen opgeslagen, dus stoppen met Ctrl+C kost niets. Zonder bestandsnaam gaan de regels naar de standaarduitvoer, voor andere programma's:

```
caruspex_cli log --port COM5 drive.csv
caruspex_cli log --demo --pids 0C,0D,05 --every 500 --seconds 60
```

## Updates

Bij elke installatie vraagt Caruspex één keer of het naar updates moet zoeken. Pas na een ja vraagt het aan GitHub of er een nieuwere versie is, en verder niets. Een nieuwe versie wordt alleen geïnstalleerd als de handtekening past bij een van de twee sleutels die in de app zijn ingebouwd. De controle en de automatische installatie kun je in de instellingen altijd wijzigen.

## Pakketbeheerders

Pakketten voor Homebrew, Flathub en Snap worden voorbereid. Tot ze gepubliceerd zijn, installeer je Caruspex met de bestanden hierboven.
