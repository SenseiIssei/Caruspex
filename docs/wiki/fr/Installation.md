<!-- en: 93ca5945 -->
# Installation

Toutes les versions sont sur la [page des versions](https://github.com/SenseiIssei/Caruspex/releases/latest). Les liens ci-dessous vont toujours chercher la plus récente. Ne téléchargez Caruspex que de là : les copies venant d'ailleurs peuvent avoir été modifiées.

| Système | Fichier | Remarques |
|---|---|---|
| Windows 10 et 11 | [Installateur](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | pas besoin des droits d'administrateur |
| macOS 13 et plus récent, Apple Silicon | [Image disque](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | pas de version Intel |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | fonctionne sur presque toutes les distributions |
| Debian, Ubuntu | [Paquet .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 et plus récent | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | ARM 64 bits, soit presque tous les téléphones |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | en test via TestFlight, pas sur l'App Store |

Les paquets Windows et macOS **ne sont pas signés avec un certificat payant**, le système demande donc confirmation une fois avant le premier démarrage. Pour vous assurer qu'un fichier est bien le bon, voir [Mises à jour et vérification](Updates-and-verifying-downloads.md).

Tous les paquets viennent de GitHub, qui n'est pas toujours accessible depuis la Chine continentale. Si le téléchargement s'interrompt,
réessayez plus tard ou avec un autre réseau. Il n'existe aucune copie officielle ailleurs. Si quelqu'un d'autre vous a donné un fichier, vérifiez-le avant de l'ouvrir.

## Windows

1. Lancez l'installateur. Il peut aussi ajouter l'outil en ligne de commande `caruspex_cli` au chemin de recherche, et il n'installe le runtime WebView2 de Microsoft que s'il manque.
2. Si SmartScreen indique que l'application est inconnue, cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**.

Il y a aussi un zip portable sur la page des versions : décompressez-le et lancez `caruspex.exe`.

Les adaptateurs USB ont besoin d'un pilote pour la puce qu'ils contiennent. Windows le trouve en général tout seul. Si aucun port COM n'apparaît, voir [Dépannage](Troubleshooting.md#no-port-appears).

## macOS

1. Ouvrez l'image disque et faites glisser Caruspex dans **Applications**.
2. Le premier démarrage est refusé. Ouvrez **Réglages Système**, **Confidentialité et sécurité**, et cliquez en bas sur **Ouvrir quand même**. Ce n'est nécessaire qu'une fois.

## Linux

L'AppImage doit être rendue exécutable, puis elle démarre et se met ensuite à jour toute seule :

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Le paquet .deb s'installe avec `apt` :

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Les adaptateurs série appartiennent au groupe `dialout`. Ajoutez-vous une fois, puis déconnectez-vous et reconnectez-vous :

```bash
sudo usermod -aG dialout $USER
```

## Android

Ouvrez l'APK et autorisez une fois votre navigateur à installer des applications inconnues. Android le demande parce que l'application ne vient pas du Play Store. Ce qui marche sur un téléphone et ce qui ne marche pas, c'est dans [Téléphones et tablettes](Phones-and-tablets.md).

## iPhone et iPad

L'application existe et est en test via [TestFlight](https://testflight.apple.com/join/R3R5avF2) d'Apple. Elle n'est **pas encore sur l'App Store**. Ce qu'elle sait faire ou non, c'est dans [Téléphones et tablettes](Phones-and-tablets.md#iphone-and-ipad).

## Seulement l'outil en ligne de commande

`caruspex_cli` est fourni avec l'installateur Windows et aussi dans sa propre archive pour Windows, Linux et macOS sur la page des versions. Voir [Ligne de commande](Command-line.md).

## Désinstaller Caruspex

1. Si vous voulez aussi faire disparaître vos données, appuyez d'abord sur **Supprimer toutes les données** dans les [réglages](Settings.md).
2. Windows : **Paramètres**, **Applications**. macOS : retirez Caruspex du dossier **Applications**. Linux : supprimez l'AppImage ou lancez `sudo apt remove caruspex`. Téléphone : supprimez l'application, ce qui supprime aussi ses données.

Les rapports et enregistrements que vous avez sauvegardés vous-même restent là où vous les avez mis.

## Ce qu'il consomme quand il tourne

Au repos, tous les processus ensemble occupent environ 220 à 330 Mo de mémoire, en majeure partie pour la vue web du système qui dessine l'interface. Le programme lui-même prend moins de 10 Mo, et le processeur est pratiquement inactif. La méthode de mesure est décrite dans [docs/performance.md](../performance.md).
