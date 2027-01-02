# Updates and verifying downloads

## Updates in the app

Caruspex asks **once** whether it may look for updates. Only after a yes does it ask GitHub for the newest version, at the
start and every six hours while it runs. Nothing about you or your car is sent with it. You can change your mind at any
time in the [settings](Settings.md#window-and-language).

A new version lights a button in the title bar and never interrupts you.

| Package | How it updates |
|---|---|
| Windows, AppImage, macOS | one click in the app, or by itself if you switch that on |
| .deb | the app shows that a newer version exists and opens the releases page |
| Android | the app downloads the APK and Android asks whether to install it; without the permission for that the browser downloads it |
| iPhone test version | the app shows it and opens TestFlight |

An update is only installed when its signature matches one of **two public keys built into the app**: the release key, or a
backup key that is kept offline for the case that the first one is lost. A copy you build yourself never looks for updates.

Only the newest release gets fixes. There are no separate fixes for older versions.

## Checking a download by hand

Every release carries these files next to the packages:

| File | What it is |
|---|---|
| `SHA256SUMS` | the checksum of every file |
| `Caruspex-<version>-provenance.sigstore.json` | GitHub's signed record of how the files were built; the APK has one of its own with `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | the software bill of materials: every library with its version |
| `*.sig` | the signatures that the updater checks |

### The checksum

On Linux, with the files in one folder:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

On Windows and macOS, compare the result with the line in `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Where the file was built

With the [GitHub CLI](https://cli.github.com/) you can check that a file was built by the release workflow of this
repository:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### The Android certificate

Every version of the app is signed with the same key. `apksigner verify --print-certs <file>.apk` has to show this SHA-256
of the certificate:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

How to check an update signature with `minisign` and how to verify offline is in
[SECURITY.md](../../SECURITY.md#checking-a-download).
