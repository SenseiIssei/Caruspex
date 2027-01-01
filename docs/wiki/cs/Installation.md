<!-- en: 93ca5945 -->
# Instalace

Všechny verze najdete na [stránce vydání](https://github.com/SenseiIssei/Caruspex/releases/latest). Odkazy níže vždy
stáhnou tu nejnovější. Caruspex stahujte jen odtud: kopie odjinud mohou být pozměněné.

| Systém | Soubor | Poznámky |
|---|---|---|
| Windows 10 a 11 | [Instalátor](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | nepotřebuje práva správce |
| macOS 13 a novější, Apple Silicon | [Obraz disku](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | verze pro Intel není |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | běží téměř na každé distribuci |
| Debian, Ubuntu | [balíček .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 a novější | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64bitový ARM, tedy téměř každý telefon |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | testuje se přes TestFlight, v App Storu není |

Balíčky pro Windows a macOS **nejsou podepsané placeným certifikátem**, takže se systém před prvním spuštěním jednou
zeptá. Jak si ověřit, že je soubor pravý, najdete na stránce
[Aktualizace a ověření stažených souborů](Updates-and-verifying-downloads.md).

Všechny balíčky pocházejí z GitHubu, který z pevninské Číny není vždy dostupný. Pokud se stahování přeruší, zkuste to znovu
později nebo přes jinou síť. Jinde žádná oficiální kopie není. Pokud jste soubor dostali od někoho jiného, zkontrolujte ho, než ho otevřete.

## Windows

1. Spusťte instalátor. Může také přidat nástroj pro příkazový řádek `caruspex_cli` do vyhledávací cesty a
   nainstaluje modul WebView2 od Microsoftu, jen pokud chybí.
2. Když SmartScreen řekne, že aplikace je neznámá, klikněte na **Další informace** a potom na **Přesto spustit**.

Na stránce vydání je také přenosný zip: rozbalte ho a spusťte `caruspex.exe`.

USB adaptéry potřebují ovladač pro čip uvnitř. Windows si ho obvykle najde samy. Pokud se neobjeví žádný port COM,
podívejte se na [Řešení potíží](Troubleshooting.md#no-port-appears).

## macOS

1. Otevřete obraz disku a přetáhněte Caruspex do složky **Aplikace**.
2. První spuštění systém odmítne. Otevřete **Nastavení systému**, **Soukromí a zabezpečení** a dole klikněte na
   **Přesto otevřít**. Stačí to jednou.

## Linux

AppImage musí být spustitelný, potom se spustí a později se sám aktualizuje:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Balíček .deb se instaluje přes `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Sériové adaptéry patří do skupiny `dialout`. Jednou se do ní přidejte, pak se odhlaste a znovu přihlaste:

```bash
sudo usermod -aG dialout $USER
```

## Android

Otevřete APK a jednou povolte prohlížeči instalovat neznámé aplikace. Android se ptá, protože aplikace nepochází
z Obchodu Play. Co na telefonu funguje a co ne, najdete na stránce [Telefony a tablety](Phones-and-tablets.md).

## iPhone a iPad

Aplikace existuje a testuje se přes Apple [TestFlight](https://testflight.apple.com/join/R3R5avF2). **V App Storu zatím není**.
Co umí a neumí, najdete na stránce [Telefony a tablety](Phones-and-tablets.md#iphone-and-ipad).

## Jen nástroj pro příkazový řádek

`caruspex_cli` je součástí instalátoru pro Windows a na stránce vydání je i jako samostatný archiv pro Windows, Linux
a macOS. Viz [Příkazový řádek](Command-line.md).

## Odinstalování Caruspexu

1. Pokud chcete odstranit i svá data, nejdřív v [nastavení](Settings.md) stiskněte **Smazat všechna data**.
2. Windows: **Nastavení**, **Aplikace**. macOS: přetáhněte Caruspex pryč ze složky **Aplikace**. Linux: smažte
   AppImage nebo spusťte `sudo apt remove caruspex`. Telefon: odstraňte aplikaci, tím se smažou i její data.

Zprávy a záznamy, které jste si sami uložili, zůstanou tam, kam jste je uložili.

## Kolik potřebuje za běhu

V klidu zaberou všechny procesy dohromady asi 220 až 330 MB paměti, z toho většinu webové zobrazení systému, které
kreslí rozhraní. Samotný program si vezme méně než 10 MB a procesor je prakticky nečinný. Jak se to měří, popisuje
[docs/performance.md](../performance.md).
