<!-- en: bf9a6848 -->
# Téléphones et tablettes

L'application pour téléphone est le même programme que sur l'ordinateur, avec une présentation adaptée aux petits écrans. L'application Android a lu quelques
vraies voitures en Bluetooth, voir [Voitures testées](Tested-cars.md). L'application iPhone ne s'est connectée jusqu'ici qu'à **une seule vraie voiture**, en
Bluetooth LE. Chaque rapport aide donc.

## Android

Il faut Android 7 ou plus récent sur un appareil ARM 64 bits. Installez-la comme décrit dans [Installation](Installation.md#android).

| Ce qui marche | Ce qui ne marche pas |
|---|---|
| Wi-Fi, Bluetooth classique, Bluetooth LE | interfaces CAN sur la prise USB |
| adaptateurs USB sur un câble OTG (FTDI, CH340, CP210x, PL2303) | câbles réseau (ENET, DoIP) |
| câbles KKL sur un adaptateur OTG, en lecture seule (nouveau dans la 0.36, pas encore essayé sur une voiture) | câbles K+DCAN pour BMW |
| interfaces CAN (SLCAN, GVRET) et adaptateurs ENET qui ont leur propre Wi-Fi | mesurer en arrière-plan, à deux exceptions près, voir ci-dessous |
| voiture de démo et enregistrements | |

- **Autorisation** : Android 12 et plus récent demande l'accès aux *appareils à proximité*. Sans lui, aucun adaptateur Bluetooth n'est accessible. Si vous avez refusé, autorisez-le dans les paramètres Android de l'application.
- **Localisation** : jusqu'à Android 11, le système ne montre les nouveaux appareils Bluetooth que si l'application peut utiliser la localisation et que celle-ci est activée. Caruspex ne lit pas où vous êtes. Les adaptateurs déjà associés fonctionnent sans cela.
- **Les adaptateurs Wi-Fi** n'ont pas internet. Si Android demande s'il faut rester connecté, répondez oui.
- **En arrière-plan** : un [ordinateur de bord](Live-values.md#more-measuring-pages) démarré et le
  [calibrage](Garage-and-backup.md#calibration) continuent quand vous passez à une autre application ou éteignez l'écran. Une
  notification silencieuse l'indique. Toutes les autres pages s'arrêtent. **Continuer à fonctionner en arrière-plan** dans les réglages désactive cela.
- **Fichiers** : les enregistrements et les journaux sont dans le dossier de documents de l'application. Les rapports sont des pages HTML.
- **Mises à jour** : l'application signale qu'il y a une nouvelle version et le navigateur télécharge l'APK ; ouvrez-le pour l'installer.

Les interfaces CAN et ENET par Wi-Fi n'ont jusqu'ici été essayés qu'avec des appareils simulés, sur Android comme sur l'iPhone.

## iPhone et iPad

L'application est en test via [TestFlight](https://testflight.apple.com/join/R3R5avF2) et **pas encore sur l'App Store**.

| Ce qui marche | Ce qui ne marche pas |
|---|---|
| adaptateurs Bluetooth LE, par exemple Vgate iCar Pro BLE, vLinker avec LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (celui-ci confirmé dans une voiture) | Bluetooth classique : les boîtiers bon marché avec code PIN, **OBDLink LX** |
| adaptateurs Wi-Fi | câbles USB, KKL et réseau, interfaces CAN sur câble |
| interfaces CAN (SLCAN, GVRET) et adaptateurs ENET qui ont leur propre Wi-Fi | |
| voiture de démo et enregistrements | |
| OBDLink MX+, pas encore essayé avec un vrai, voir plus bas | |

- iOS demande une fois l'accès au **Bluetooth** et une fois au **réseau local**. Les deux sont nécessaires, selon l'adaptateur.
- **ENET par Wi-Fi** : saisissez l'adresse de la voiture. Sur un iPhone, une application ne peut pas la chercher sur le réseau.
- N'associez pas l'adaptateur dans les réglages d'iOS. Les adaptateurs Bluetooth LE se trouvent depuis l'application. L'OBDLink CX
  et le [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) demandent un appairage à la connexion.
- L'exception est l'**OBDLink MX+** : associez-le d'abord dans les réglages de l'iPhone, sous Bluetooth, puis lancez la recherche dans Caruspex. La version de TestFlight peut l'utiliser, mais personne ne l'a encore essayée avec un vrai MX+. Les forks et les versions que vous compilez vous-même ne peuvent pas l'utiliser : il faudrait le demander vous-même à OBDLink.
- Les fichiers sont dans l'application Fichiers, sous « Sur mon iPhone », « Caruspex ».

## Aider avec un essai

Il existe une fiche d'essai de cinq minutes pour [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) et pour [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
