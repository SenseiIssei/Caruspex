<!-- en: 93ca5945 -->
# Installatie

Elke versie staat op de [releasepagina](https://github.com/SenseiIssei/Caruspex/releases/latest). De links hieronder halen
altijd de nieuwste op. Download Caruspex alleen daar: kopieën van elders kunnen aangepast zijn.

| Systeem | Bestand | Opmerkingen |
|---|---|---|
| Windows 10 en 11 | [Installatieprogramma](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | heeft geen beheerdersrechten nodig |
| macOS 13 en nieuwer, Apple Silicon | [Schijfkopie](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | geen versie voor Intel |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | draait op bijna elke distributie |
| Debian, Ubuntu | [.deb-pakket](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 7 en nieuwer | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64-bits ARM, dat is bijna elke telefoon |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | in test via TestFlight, niet in de App Store |

De pakketten voor Windows en macOS zijn **niet ondertekend met een betaald certificaat**, dus het systeem vraagt het één keer
voor de eerste start. Hoe je controleert dat een bestand echt is, staat bij
[Updates en downloads controleren](Updates-and-verifying-downloads.md).

Alle pakketten komen van GitHub, dat vanaf het Chinese vasteland niet altijd bereikbaar is. Breekt de download af, probeer het dan later
of via een ander netwerk opnieuw. Nergens anders is er een officiële kopie. Heb je een bestand van iemand anders gekregen, controleer het dan voordat je het opent.

## Windows

1. Start het installatieprogramma. Het kan ook het opdrachtregelprogramma `caruspex_cli` aan het zoekpad toevoegen, en het
   installeert Microsofts WebView2-runtime alleen als die ontbreekt.
2. Zegt SmartScreen dat de app onbekend is, klik dan op **Meer informatie** en daarna op **Toch uitvoeren**.

Op de releasepagina staat ook een portable zip: pak die uit en start `caruspex.exe`.

USB-adapters hebben een stuurprogramma nodig voor de chip die erin zit. Windows vindt dat meestal zelf. Verschijnt er geen
COM-poort, zie dan [Problemen oplossen](Troubleshooting.md#no-port-appears).

## macOS

1. Open de schijfkopie en sleep Caruspex naar **Apps**.
2. De eerste start wordt geweigerd. Open **Systeeminstellingen**, **Privacy en beveiliging**, en klik onderaan op **Open
   toch**. Dat is één keer nodig.

## Linux

De AppImage moet uitvoerbaar worden gemaakt, daarna start hij en werkt hij zichzelf later bij:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Het .deb-pakket installeer je met `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Seriële adapters horen bij de groep `dialout`. Voeg jezelf één keer toe, log daarna uit en weer in:

```bash
sudo usermod -aG dialout $USER
```

## Android

Open de APK en sta je browser één keer toe om onbekende apps te installeren. Android vraagt dat omdat de app niet uit de Play
Store komt. Wat op een telefoon werkt en wat niet, staat bij [Telefoons en tablets](Phones-and-tablets.md).

## iPhone en iPad

De app bestaat en is in test via Apples [TestFlight](https://testflight.apple.com/join/R3R5avF2). Ze staat **nog niet in de App Store**.
Wat ze wel en niet kan, staat bij [Telefoons en tablets](Phones-and-tablets.md#iphone-and-ipad).

## Alleen het opdrachtregelprogramma

`caruspex_cli` zit bij het Windows-installatieprogramma en staat ook als los archief voor Windows, Linux en macOS op de
releasepagina. Zie [Opdrachtregel](Command-line.md).

## Caruspex verwijderen

1. Wil je ook je gegevens kwijt, druk dan eerst in de [instellingen](Settings.md) op **Alle gegevens verwijderen**.
2. Windows: **Instellingen**, **Apps**. macOS: sleep Caruspex uit **Apps**. Linux: verwijder de AppImage of voer
   `sudo apt remove caruspex` uit. Telefoon: verwijder de app, daarmee verdwijnen ook haar gegevens.

Rapporten en opnames die je zelf hebt opgeslagen, blijven staan waar je ze hebt neergezet.

## Wat het nodig heeft terwijl het draait

In rust gebruiken alle processen samen ongeveer 220 tot 330 MB geheugen, het meeste daarvan de webweergave van het systeem die
de interface tekent. Het programma zelf neemt minder dan 10 MB, en de processor doet vrijwel niets. Hoe dit gemeten is, staat
in [docs/performance.md](../performance.md).
