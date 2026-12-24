<!-- en: 46830762 -->
# Adaptateurs et systèmes

## Ce qui marche où

| Adaptateur | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 ou OBDLink en USB | oui | oui | oui | oui, avec un câble OTG | non |
| Bluetooth LE | oui | oui | oui | oui | oui |
| Bluetooth classique | oui | oui | seulement si macOS propose un port série | oui | non |
| Wi-Fi | oui | oui | oui | oui | oui |
| Câble KKL et K+DCAN (ligne K) | oui | oui | oui | non | non |
| Câble ENET (BMW, Mini), DoIP | oui | oui | oui | non | non |
| Clés SLCAN | oui | oui | oui | non | non |
| SocketCAN | non | oui | non | non | non |
| J2534 PassThru | oui | non | non | non | non |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Limites connues

- **OBDLink MX+ et LX sur un iPhone** : impossible. Ils utilisent le Bluetooth classique, qu'Apple n'ouvre qu'aux fabricants agréés.
- **K+DCAN** : seulement le mode ligne K, pas le D-CAN.
- **CAN FD** : uniquement via SocketCAN et J2534.
- **J2534** : testé avec un pilote simulé, pas encore avec un appareil réel.
- **OBDLink** : un appareil a réussi le test de l'adaptateur. Les requêtes groupées et les réseaux supplémentaires ne sont pas encore confirmés sur une voiture.
- **Plusieurs programmes à la fois** : un adaptateur n'en sert qu'un seul. Fermez les autres logiciels de diagnostic et les applications du téléphone.
