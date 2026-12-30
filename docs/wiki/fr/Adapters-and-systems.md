<!-- en: 9e3b9051 -->
# Adaptateurs et systèmes

## Ce qui marche où

| Adaptateur | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 ou OBDLink en USB | oui | oui | oui | oui, avec un câble OTG | non |
| Bluetooth LE | oui | oui | oui | oui | oui |
| Bluetooth classique | oui | oui | seulement si macOS propose un port série | oui | non |
| Wi-Fi | oui | oui | oui | oui | oui |
| Câble KKL (ligne K) | oui | oui | oui | lecture seule, avec un câble OTG | non |
| Câble K+DCAN (ligne K) | oui | oui | oui | non | non |
| Câble ENET (BMW, Mini), DoIP | oui | oui | oui | non | non |
| Adaptateur ENET avec son propre Wi-Fi | oui | oui | oui | oui | oui |
| SLCAN et GVRET par USB | oui | oui | oui | non | non |
| SLCAN et GVRET par Wi-Fi | oui | oui | oui | oui | oui |
| Clés candleLight (CANable, CANtact) | oui, sans pilote | en tant que SocketCAN | oui, sans pilote | non | non |
| SocketCAN | non | oui | non | non | non |
| J2534 PassThru | oui | non | non | non | non |
| Adaptateur OpenDIAG (USB ou Bluetooth LE) | oui | oui | oui | oui, avec câble OTG | Bluetooth LE seulement |
| PEAK PCAN, Kvaser avec le pilote du fabricant | oui | comme SocketCAN | non | non | non |

« Oui » signifie que Caruspex le prend en charge. Ce qui a vraiment été essayé sur une voiture se trouve dans [Voitures testées](Tested-cars.md).

## Ce que chacun sait faire

| Adaptateur | Moteur (OBD-II) | Tous les calculateurs | Anciennes voitures du groupe VW | Vitesse |
|---|---|---|---|---|
| ELM327 | oui | la plupart des voitures à partir de 2008 environ | non | correcte |
| OBDLink (puce STN) | oui | oui, certains atteignent aussi les réseaux de carrosserie de Ford et GM | non | bonne |
| Câble KKL | non | groupe VW, environ 1990 à 2004 | oui | lente, comme la voiture |
| ENET, DoIP | oui | oui | non | très bonne |
| Interface CAN | oui | oui, VW TP 2.0 aussi | seulement via J2534 | très bonne |

## Configurer chaque type

Le site a une page par type, avec les pilotes, des conseils et les problèmes courants :

- [ELM327 en USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [en Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [en Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink et puces STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [Câble KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [câble K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET et candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Les clés CAN écoutent d'abord

Au début, les clés SLCAN, GVRET et candleLight ne font qu'écouter. Caruspex reprend le débit qu'il entend sur le bus et
n'envoie rien avant de le connaître. Cela vaut aussi pour les camions.

- Quand le bus est silencieux, la recherche automatique n'envoie rien et le dit. Le bouton **Se connecter à 500 kbit/s**
  interroge alors la voiture au débit de presque toutes les voitures.
- J2534, PCAN, Kvaser et SocketCAN ne savent pas le faire ici. Ils s'ouvrent au débit que vous avez choisi.

## WiCAN et WiCAN PRO

En Wi-Fi, le WiCAN PRO fonctionne tel qu'il est livré : rejoignez son réseau et laissez l'adresse dans Caruspex telle quelle. Sur
le WiCAN, le protocole dans ses propres réglages doit être `elm327`.

Le Bluetooth LE est désactivé sur les deux quand ils sont neufs, et il demande plus d'étapes :

1. Activez le Bluetooth dans les réglages de l'adaptateur. Le WiCAN PRO exige un code d'accès à vous, à six chiffres.
2. Sur le WiCAN PRO, ajoutez-y aussi une liaison entre la puce OBD et le Bluetooth.
3. À la connexion, votre appareil demande les six chiffres. Sans eux, l'adaptateur ne répond pas. Un WiCAN PRO n'accepte un
   nouvel appareil que pendant les cinq minutes qui suivent l'activation du Bluetooth ou l'appui sur son bouton.

Sur un iPhone et sur un ordinateur, Caruspex attend ces chiffres jusqu'à 30 secondes. Les étapes viennent de la
[notice du fabricant](https://docs.meatpi.com/). Je ne l'ai pas essayé avec un vrai WiCAN.

## Limites connues

- **OBDLink MX+ sur un iPhone** : seulement avec la version de TestFlight, et pas encore essayé avec un vrai, voir [Téléphones et tablettes](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX sur un iPhone** : impossible. Il utilise le Bluetooth classique, qu'Apple n'ouvre qu'aux adaptateurs agréés.
- **K+DCAN** : seulement le mode ligne K, pas le D-CAN.
- **CAN FD** : uniquement via SocketCAN, J2534 et candleLight.
- **candleLight, GVRET et ENET par Wi-Fi** : essayés uniquement avec des appareils simulés, pas avec de vrais.
- **Câble KKL sur un téléphone Android** : pas encore essayé sur un téléphone ni sur une voiture, il ne fait donc que lire.
- **J2534** : testé avec un pilote simulé, pas encore avec un appareil réel.
- **OBDLink** : un appareil a réussi le test de l'adaptateur. Les requêtes groupées et les réseaux supplémentaires ne sont pas encore confirmés sur une voiture.
- **Plusieurs programmes à la fois** : un adaptateur n'en sert qu'un seul. Fermez les autres logiciels de diagnostic et les applications du téléphone.
