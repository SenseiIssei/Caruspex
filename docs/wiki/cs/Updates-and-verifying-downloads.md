<!-- en: b0cf326a -->
# Aktualizace a ověření stažených souborů

## Aktualizace v aplikaci

Caruspex se **jednou** zeptá, jestli smí hledat aktualizace. Teprve po souhlasu se ptá GitHubu na nejnovější verzi,
a to při spuštění a každých šest hodin za běhu. Nic o vás ani o vašem autě se s tím neposílá. Rozhodnutí můžete
kdykoli změnit v [nastavení](Settings.md#window-and-language).

Nová verze rozsvítí tlačítko v záhlaví okna a nikdy vás neruší.

| Balíček | Jak se aktualizuje |
|---|---|
| Windows, AppImage, macOS | jedním kliknutím v aplikaci, nebo sám, když si to zapnete |
| .deb | aplikace ukáže, že existuje novější verze, a otevře stránku vydání |
| Android | aplikace ukáže, že existuje nová verze, a prohlížeč stáhne APK; otevřením se nainstaluje |
| testovací verze pro iPhone | aplikace to ukáže a otevře TestFlight |

Aktualizace se nainstaluje, jen když její podpis odpovídá jednomu ze **dvou veřejných klíčů zabudovaných v aplikaci**:
klíči pro vydání, nebo záložnímu klíči, který je uložený offline pro případ, že se první ztratí. Kopie, kterou si
sestavíte sami, aktualizace nikdy nehledá.

Opravy dostává jen nejnovější vydání. Pro starší verze samostatné opravy nejsou.

## Ruční ověření staženého souboru

Každé vydání má vedle balíčků tyto soubory:

| Soubor | Co to je |
|---|---|
| `SHA256SUMS` | kontrolní součet každého souboru |
| `Caruspex-<version>-provenance.sigstore.json` | podepsaný záznam GitHubu o tom, jak byly soubory sestaveny; APK má vlastní s `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | soupis softwarových součástí: každá knihovna s verzí |
| `*.sig` | podpisy, které kontroluje aktualizace |

### Kontrolní součet

Na Linuxu, se soubory v jedné složce:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Na Windows a macOS porovnejte výsledek s řádkem v `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Kde byl soubor sestaven

Pomocí [GitHub CLI](https://cli.github.com/) můžete zkontrolovat, že soubor sestavil vydávací workflow tohoto
repozitáře:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Certifikát pro Android

Každá verze aplikace je podepsaná stejným klíčem. `apksigner verify --print-certs <file>.apk` musí ukázat tento
SHA-256 certifikátu:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Jak zkontrolovat podpis aktualizace nástrojem `minisign` a jak ověřovat offline, popisuje
[SECURITY.md](../../SECURITY.md#checking-a-download).
