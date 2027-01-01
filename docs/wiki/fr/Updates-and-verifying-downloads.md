<!-- en: b0cf326a -->
# Mises à jour et vérification

## Les mises à jour dans l'application

Caruspex demande **une seule fois** s'il peut chercher des mises à jour. Ce n'est qu'après un oui qu'il demande à GitHub la dernière version, au démarrage puis toutes les six heures tant qu'il tourne. Rien sur vous ni sur votre voiture n'est envoyé avec cette demande. Vous pouvez changer d'avis à tout moment dans les [réglages](Settings.md#window-and-language).

Une nouvelle version allume un bouton dans la barre de titre et ne vous interrompt jamais.

| Paquet | Comment il se met à jour |
|---|---|
| Windows, AppImage, macOS | un clic dans l'application, ou tout seul si vous activez cette option |
| .deb | l'application indique qu'une version plus récente existe et ouvre la page des versions |
| Android | l'application signale qu'il y a une nouvelle version et le navigateur télécharge l'APK ; ouvrez-le pour l'installer |
| Version d'essai iPhone | l'application le signale et ouvre TestFlight |

Une mise à jour n'est installée que si sa signature correspond à l'une des **deux clés publiques intégrées à l'application** : la clé de publication, ou une clé de secours conservée hors ligne pour le cas où la première serait perdue. Une copie que vous compilez vous-même ne cherche jamais de mises à jour.

Seule la dernière version reçoit des corrections. Il n'y a pas de corrections séparées pour les anciennes versions.

## Vérifier un téléchargement à la main

À côté des paquets, chaque version contient les fichiers suivants :

| Fichier | Ce que c'est |
|---|---|
| `SHA256SUMS` | la somme de contrôle de chaque fichier |
| `Caruspex-<version>-provenance.sigstore.json` | le relevé signé par GitHub de la façon dont les fichiers ont été construits ; l'APK a le sien avec `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | la nomenclature logicielle : chaque bibliothèque avec sa version |
| `*.sig` | les signatures que le programme de mise à jour vérifie |

### La somme de contrôle

Sous Linux, avec les fichiers dans un même dossier :

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Sous Windows et macOS, comparez le résultat avec la ligne dans `SHA256SUMS` :

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Où le fichier a été construit

Avec [GitHub CLI](https://cli.github.com/), vous pouvez vérifier qu'un fichier a bien été construit par le workflow de publication de ce dépôt :

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### Le certificat Android

Chaque version de l'application est signée avec la même clé. `apksigner verify --print-certs <file>.apk` doit afficher ce SHA-256 du certificat :

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Comment vérifier une signature de mise à jour avec `minisign` et comment vérifier hors ligne, c'est dans [SECURITY.md](../../SECURITY.md#checking-a-download).
