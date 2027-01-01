<!-- en: b0cf326a -->
# Updates en downloads controleren

## Updates in de app

Caruspex vraagt **één keer** of het naar updates mag zoeken. Alleen na een ja vraagt het GitHub naar de nieuwste versie, bij het
starten en elke zes uur zolang het draait. Er wordt niets over jou of je auto meegestuurd. Je kunt je altijd bedenken in de
[instellingen](Settings.md#window-and-language).

Bij een nieuwe versie licht er een knop in de titelbalk op; je wordt nooit onderbroken.

| Pakket | Hoe het bijwerkt |
|---|---|
| Windows, AppImage, macOS | met één klik in de app, of vanzelf als je dat aanzet |
| .deb | de app laat zien dat er een nieuwere versie is en opent de releasepagina |
| Android | de app laat zien dat er een nieuwe versie is en de browser downloadt de APK; open die om te installeren |
| iPhone-testversie | de app laat het zien en opent TestFlight |

Een update wordt alleen geïnstalleerd als de handtekening klopt met een van **twee openbare sleutels die in de app zijn
ingebouwd**: de releasesleutel, of een reservesleutel die offline bewaard wordt voor het geval de eerste verloren gaat. Een
kopie die je zelf bouwt, zoekt nooit naar updates.

Alleen de nieuwste release krijgt reparaties. Voor oudere versies zijn er geen aparte reparaties.

## Een download met de hand controleren

Bij elke release staan naast de pakketten deze bestanden:

| Bestand | Wat het is |
|---|---|
| `SHA256SUMS` | de checksum van elk bestand |
| `Caruspex-<version>-provenance.sigstore.json` | het ondertekende bewijs van GitHub over hoe de bestanden gebouwd zijn; de APK heeft een eigen met `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | de materiaallijst van de software: elke bibliotheek met haar versie |
| `*.sig` | de handtekeningen die de updater controleert |

### De checksum

Op Linux, met de bestanden in één map:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Op Windows en macOS vergelijk je het resultaat met de regel in `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Waar het bestand gebouwd is

Met de [GitHub CLI](https://cli.github.com/) kun je controleren dat een bestand door de releaseworkflow van deze repository is
gebouwd:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Het Android-certificaat

Elke versie van de app is met dezelfde sleutel ondertekend. `apksigner verify --print-certs <file>.apk` moet deze SHA-256 van het
certificaat tonen:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Hoe je een updatehandtekening met `minisign` controleert en hoe je offline verifieert, staat in
[SECURITY.md](../../SECURITY.md#checking-a-download).
