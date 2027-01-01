<!-- en: b0cf326a -->
# Updates und Downloads prüfen

## Updates in der App

Caruspex fragt **einmal**, ob es nach Updates suchen darf. Nur nach einem Ja fragt es GitHub nach der neuesten Version, beim
Start und alle sechs Stunden, solange es läuft. Dabei wird nichts über dich oder dein Auto mitgeschickt. Du kannst deine
Meinung jederzeit in den [Einstellungen](Settings.md#window-and-language) ändern.

Bei einer neuen Version leuchtet ein Knopf in der Titelleiste, gestört wirst du nie.

| Paket | Wie es sich aktualisiert |
|---|---|
| Windows, AppImage, macOS | ein Klick in der App, oder von selbst, wenn du das einschaltest |
| .deb | die App zeigt, dass es eine neuere Version gibt, und öffnet die Release-Seite |
| Android | die App zeigt, dass es eine neue Version gibt, und der Browser lädt die APK; zum Installieren öffnen |
| Testversion fürs iPhone | die App zeigt es an und öffnet TestFlight |

Ein Update wird nur installiert, wenn seine Signatur zu einem von **zwei öffentlichen Schlüsseln passt, die in die App
eingebaut sind**: dem Release-Schlüssel oder einem Ersatzschlüssel, der offline aufbewahrt wird, falls der erste verloren
geht. Eine selbst gebaute Kopie sucht nie nach Updates.

Nur die neueste Version bekommt Korrekturen. Für ältere Versionen gibt es keine eigenen.

## Einen Download von Hand prüfen

Jede Version bringt neben den Paketen diese Dateien mit:

| Datei | Was sie ist |
|---|---|
| `SHA256SUMS` | die Prüfsumme jeder Datei |
| `Caruspex-<version>-provenance.sigstore.json` | GitHubs signierter Nachweis, wie die Dateien gebaut wurden; die APK hat einen eigenen mit `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | die Stückliste der Software: jede Bibliothek mit ihrer Version |
| `*.sig` | die Signaturen, die der Updater prüft |

### Die Prüfsumme

Unter Linux, mit den Dateien in einem Ordner:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Unter Windows und macOS vergleichst du das Ergebnis mit der Zeile in `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Wo die Datei gebaut wurde

Mit der [GitHub CLI](https://cli.github.com/) kannst du prüfen, dass eine Datei vom Release-Ablauf dieses Repositorys gebaut
wurde:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Das Android-Zertifikat

Jede Version der App ist mit demselben Schlüssel signiert. `apksigner verify --print-certs <file>.apk` muss diesen SHA-256
des Zertifikats zeigen:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Wie man eine Update-Signatur mit `minisign` prüft und wie man offline prüft, steht in
[SECURITY.md](../../SECURITY.md#checking-a-download).
