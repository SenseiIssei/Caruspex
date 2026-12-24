<!-- en: 0dab13ce -->
# Téléphones et tablettes

L'application pour téléphone est le même programme que sur l'ordinateur, avec une présentation adaptée aux petits écrans. **Ni l'application Android ni l'application iPhone n'a encore été confirmée avec un vrai adaptateur dans une vraie voiture**, chaque rapport aide donc.

## Android

Il faut Android 7 ou plus récent sur un appareil ARM 64 bits. Installez-la comme décrit dans [Installation](Installation.md#android).

| Ce qui marche | Ce qui ne marche pas |
|---|---|
| Wi-Fi, Bluetooth classique, Bluetooth LE | câbles KKL et interfaces CAN |
| adaptateurs USB sur un câble OTG (FTDI, CH340, CP210x, PL2303) | câbles réseau (ENET, DoIP) |
| voiture de démo et enregistrements | mesurer en arrière-plan |

- **Autorisation** : Android 12 et plus récent demande l'accès aux *appareils à proximité*. Sans lui, aucun adaptateur Bluetooth n'est accessible. Si vous avez refusé, autorisez-le dans les paramètres Android de l'application.
- **Localisation** : jusqu'à Android 11, le système ne montre les nouveaux appareils Bluetooth que si l'application peut utiliser la localisation et que celle-ci est activée. Caruspex ne lit pas où vous êtes. Les adaptateurs déjà associés fonctionnent sans cela.
- **Les adaptateurs Wi-Fi** n'ont pas internet. Si Android demande s'il faut rester connecté, répondez oui.
- **Fichiers** : les enregistrements et les journaux sont dans le dossier de documents de l'application. Les rapports sont des pages HTML.
- **Mises à jour** : l'application signale qu'il y a une nouvelle version et ouvre la page des versions.

## iPhone et iPad

L'application est en test via TestFlight et **pas encore sur l'App Store**.

| Ce qui marche | Ce qui ne marche pas |
|---|---|
| adaptateurs Bluetooth LE, par exemple Vgate iCar Pro BLE, vLinker avec LE, OBDLink CX, Veepeak BLE | Bluetooth classique : les boîtiers bon marché avec code PIN, **OBDLink MX+ et LX** |
| adaptateurs Wi-Fi | câbles USB, KKL et réseau, interfaces CAN |
| voiture de démo et enregistrements | |

- iOS demande une fois l'accès au **Bluetooth** et une fois au **réseau local**. Les deux sont nécessaires, selon l'adaptateur.
- N'associez pas l'adaptateur dans les réglages d'iOS. Les adaptateurs Bluetooth LE se trouvent depuis l'application. Seul l'OBDLink CX demande un appairage.
- Les fichiers sont dans l'application Fichiers, sous « Sur mon iPhone », « Caruspex ».

## Aider avec un essai

Il existe une fiche d'essai de cinq minutes pour [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) et pour [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
