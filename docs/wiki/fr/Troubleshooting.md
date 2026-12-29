<!-- en: de5d4a3d -->
# Dépannage

Essayez d'abord la [voiture de démo](Demo-car.md). Si elle marche, Caruspex va bien et le problème se situe entre l'ordinateur et la voiture.

## La liste de vérification rapide

1. Le contact est-il **mis** ? Sinon, la plupart des calculateurs dorment.
2. L'adaptateur est-il enfoncé à fond ? Son voyant s'allume-t-il ?
3. Un autre logiciel de diagnostic ou une application du téléphone utilise-t-il l'adaptateur ? Fermez-le.
4. Débranchez l'adaptateur, attendez dix secondes, rebranchez-le.
5. Essayez l'autre ordre des protocoles dans les [réglages](Settings.md#connection-and-measuring).

## L'adaptateur est introuvable

### Aucun port n'apparaît

- Certains câbles ne servent qu'à charger. Essayez-en un autre.
- Windows : ouvrez le Gestionnaire de périphériques. Sous **Ports (COM et LPT)**, l'adaptateur doit apparaître. S'il est sous *Autres périphériques*, il manque le pilote. Ceux de FTDI et CH340 viennent en général tout seuls ; pour CP210x et PL2303, prenez-le chez le fabricant de la puce.
- Linux : votre utilisateur doit être dans le groupe `dialout`, voir [Installation](Installation.md#linux).

### Bluetooth

- Les adaptateurs Bluetooth LE ne s'appairent pas dans le système, on les cherche seulement dans Caruspex. L'OBDLink CX et le
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) demandent un appairage à la connexion.
- L'adaptateur se connecte mais ne répond pas : fermez les autres applications OBD. Sur Android, supprimez l'appairage, rebranchez l'adaptateur et
  appairez-le à nouveau.
- Les adaptateurs classiques s'appairent d'abord dans le système, le code PIN est en général `1234` ou `0000`.
- Un adaptateur ne parle qu'à un seul appareil. Désactivez le Bluetooth sur le téléphone qui l'utilisait avant.
- iPhone : associez d'abord l'OBDLink MX+ dans les réglages de l'iPhone, il lui faut la version de TestFlight. Les autres adaptateurs Bluetooth classique, comme l'OBDLink LX, ne peuvent pas fonctionner, voir [Téléphones et tablettes](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Rejoignez d'abord le réseau de l'adaptateur. Y voir « Pas d'internet » est normal.
- La plupart utilisent `192.168.0.10:35000`. Si vous laissez cela tel quel, Caruspex essaie aussi d'autres adresses connues, mais
  seulement dans le réseau où se trouve votre appareil. Si le vôtre en a une autre, saisissez-la.
- iPhone : autorisez l'accès au réseau local. Android : restez sur le réseau même s'il n'a pas internet.

## L'adaptateur répond, pas la voiture

- Contact mis ? Démarrez alors le moteur une fois : certaines voitures ne répondent qu'à ce moment-là.
- La voiture a-t-elle seulement l'OBD-II ? Voir [Véhicules et couverture](Vehicles-and-coverage.md).
- Il se peut qu'un clone n'ait pas le protocole de votre voiture. La page **Adaptateur** en mode Expert le teste.
- Les VW, Audi, Seat et Skoda d'avant 2004 environ ont souvent besoin d'un [câble KKL](Older-VW-and-BMW-cars.md).
- Le fusible de la prise de diagnostic ou de l'allume-cigare a-t-il sauté ? Alors l'adaptateur n'a pas de voyant non plus.

## Une clé CAN indique que le bus est silencieux

- Le contact est-il mis ? Une voiture endormie n'envoie rien.
- Beaucoup de voitures plus récentes ne disent rien à la prise tant qu'on ne les interroge pas. Appuyez sur **Se connecter à 500 kbit/s**.
- Si vous avez choisi un débit et que la voiture tourne à l'autre, Caruspex n'envoie rien et indique le bon.

## La connexion se coupe

- En Bluetooth et en Wi-Fi, Caruspex essaie de se reconnecter tout seul, toutes les minutes après les quatre premiers essais. Un
  bouton y met fin.
- USB : pas de concentrateur, un autre câble. Bluetooth et Wi-Fi : rapprochez l'ordinateur.
- Augmentez **Patience avec l'adaptateur** dans les réglages pour un clone lent.
- Quand on coupe le contact, beaucoup de voitures mettent fin à la conversation. C'est normal. Caruspex interroge alors de moins
  en moins souvent et s'arrête au bout de 15 minutes.

## Un câble réseau ne trouve rien

- Après le branchement, attendez jusqu'à une minute que l'ordinateur ait une adresse qui commence par `169.254`.
- Un pare-feu peut bloquer la recherche. Tapez l'adresse de la voiture, ou autorisez Caruspex sur le réseau local.

## Les valeurs en direct sont lentes ou manquent

- Cochez moins de valeurs. Les voitures sur ligne K n'en fournissent que quelques-unes par seconde.
- C'est la voiture qui décide quelles valeurs elle donne. Ce qui n'est pas dans la liste, elle ne le propose pas.

## Le système refuse le démarrage

Windows et macOS préviennent parce que les paquets n'ont pas de certificat payant. Ce sur quoi il faut cliquer est dans [Installation](Installation.md#windows).

## Rien n'y fait

Faites un enregistrement et [signalez le problème](Reporting-a-problem.md).
