<!-- en: 080778ad -->
# Choisir un adaptateur

L'adaptateur est la pièce qui relie la prise de diagnostic de la voiture à votre ordinateur ou à votre téléphone. Celui qui convient dépend de la **voiture** et de l'**appareil** que vous voulez utiliser.

## La réponse courte

| Votre voiture | Ce qui convient |
|---|---|
| Presque toutes les voitures : essence à partir de 2001 et diesel à partir de 2004 en Europe, à partir de 1996 aux États-Unis, [Japon, Chine et Corée](Vehicles-and-coverage.md#japan-china-and-korea) quelques années plus tard | un adaptateur **ELM327** en USB, Bluetooth ou Wi-Fi, ou un **OBDLink** |
| VW, Audi, Seat et Skoda d'environ 1990 à 2004 | un **câble KKL** (VAG 409.1), de préférence avec une puce FTDI : il atteint tous les calculateurs |
| BMW et Mini à partir de la série F (environ 2008) | un adaptateur ELM327, ou un **câble ENET** pour tous les calculateurs |
| BMW série E, pour les calculateurs sur la ligne K | un **câble K+DCAN** en position ligne K, voir [Anciennes VW et BMW](Older-VW-and-BMW-cars.md) |
| Camions et bus | un adaptateur qui connaît SAE J1939, ou une interface CAN brute |

| Votre appareil | Ce qui marche |
|---|---|
| Windows | tout ce qui figure sur cette page |
| Linux, macOS | tout sauf J2534 ; sur macOS, préférez l'USB, le Wi-Fi ou le Bluetooth LE |
| Android | Wi-Fi, Bluetooth classique, Bluetooth LE et adaptateurs USB sur un câble OTG ; câbles KKL sur un adaptateur OTG en lecture seule (nouveau dans la 0.36, pas encore essayé sur une voiture), interfaces CAN et ENET seulement par Wi-Fi |
| iPhone, iPad | **uniquement les adaptateurs Bluetooth LE et Wi-Fi**, aussi les interfaces CAN et ENET par Wi-Fi, et l'OBDLink MX+ |

Le tableau complet se trouve dans [Adaptateurs et systèmes](Adapters-and-systems.md).

## ELM327 : USB, Bluetooth ou Wi-Fi ?

- L'**USB** est le plus fiable : pas d'appairage et pas de radio. Premier choix pour un ordinateur portable.
- Le **Bluetooth LE** ne demande pas d'appairage et c'est le seul Bluetooth qu'un iPhone ouvre à toutes les applications.
- Le **Bluetooth classique** est celui de la plupart des boîtiers bon marché. On l'appaire une fois avec un code PIN, en général `1234` ou `0000`.
- Le **Wi-Fi** marche partout sans pilote, mais l'appareil n'a pas internet tant qu'il est sur le réseau de l'adaptateur.

## Méfiez-vous des clones

Beaucoup d'adaptateurs bon marché se disent version 1.5 ou 2.1, mais ne connaissent que les commandes d'une version bien plus ancienne. Pour le moteur, cela suffit souvent. Quand quelque chose de bizarre se produit, la page **Adaptateur** en mode Expert teste ce que le vôtre sait vraiment faire : elle compare ce que l'adaptateur *annonce* avec la façon dont il *se comporte*. Caruspex n'écrit jamais rien dans l'adaptateur.

<img src="../screenshot-adapter.png" alt="Test de l'adaptateur comparant la version annoncée et la version réelle" width="700">

## Quand un OBDLink en vaut la peine

Les adaptateurs OBDLink ont une puce STN qui sait faire tout ce que fait un ELM327, et davantage. Caruspex peut demander avec eux jusqu'à 24 valeurs en direct d'un coup au lieu de 6, et certains modèles atteignent les réseaux de carrosserie supplémentaires de Ford (MS-CAN) et General Motors (SW-CAN).

> Sur un iPhone, la version de TestFlight peut utiliser l'**OBDLink MX+**, mais cela n'a pas encore été essayé avec un vrai. L'**OBDLink LX ne fonctionne pas avec un iPhone dans Caruspex**, parce qu'il utilise le Bluetooth classique. L'OBDLink CX utilise le Bluetooth LE.

## Ce qui ne marche pas

- Les interfaces « HEX-USB » avec leur propre firmware : elles ne laissent pas passer la ligne K.
- Le mode D-CAN des câbles K+DCAN. Caruspex n'utilise que le mode ligne K de ces câbles.

Ensuite : [Première connexion](First-connection.md).
