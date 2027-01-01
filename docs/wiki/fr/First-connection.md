<!-- en: 3b5147e8 -->
# Première connexion

Il vous faut la voiture, un [adaptateur](Choosing-an-adapter.md) et environ cinq minutes. Pas de voiture sous la main ? Prenez la [voiture de démo](Demo-car.md).

## Pas à pas

1. **Trouvez la prise.** Elle est à portée du conducteur, en général sous le tableau de bord près de la colonne de direction. L'assistant de
   configuration montre un dessin ; pour {{sockets}} générations de modèles, il connaît l'emplacement exact. Le dessin montre toujours une voiture
   avec le volant à gauche. Si le vôtre est à droite, regardez de ce côté.
2. **Branchez l'adaptateur.**
3. **Mettez le contact.** Le moteur peut tourner, mais ce n'est pas obligatoire.
4. Dans Caruspex, ouvrez **Connecter** et appuyez sur **Chercher les adaptateurs**. Caruspex liste ce qu'il a trouvé en USB et en Bluetooth.
5. **Cliquez sur votre adaptateur.** Caruspex essaie les protocoles de la voiture l'un après l'autre.

<img src="../screenshot-connect.png" alt="La page Connecter" width="700">

Au tout premier démarrage, un assistant vous guide à travers les mêmes étapes. Chaque étape peut être sautée, et l'assistant peut être rouvert depuis les réglages et depuis la page Connecter.

## Selon le type d'adaptateur

| Adaptateur | Que faire |
|---|---|
| USB | Branchez-le sur l'ordinateur ; laissez le port sur automatique. |
| Bluetooth LE | Lancez la recherche et choisissez-le. Pas d'appairage, à deux exceptions près : l'OBDLink CX n'accepte un nouvel appareil que dans les cinq premières minutes après son branchement, et le [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) demande six chiffres. |
| Bluetooth classique | Sur un ordinateur, appairez-le d'abord dans les réglages du système, le code PIN est en général `1234` ou `0000`. Sur un iPhone, cela ne fonctionne qu'avec l'OBDLink MX+, voir [Téléphones et tablettes](Phones-and-tablets.md#iphone-and-ipad). |
| Wi-Fi | Rejoignez d'abord le réseau de l'adaptateur. La plupart utilisent l'adresse `192.168.0.10` et le port `35000`, qui sont préréglés. Laissez-les tels quels, Caruspex essaie alors aussi d'autres adresses connues de ce réseau. |
| ENET ou DoIP | Branchez le câble, attendez jusqu'à une minute qu'une adresse automatique soit attribuée, choisissez **Câble réseau** et laissez le champ vide. |
| ENET avec son propre Wi-Fi | Rejoignez son réseau. Sur un téléphone, choisissez **ENET par Wi-Fi**, sur un ordinateur **Câble réseau**. Sur l'iPhone, saisissez l'adresse de la voiture. |
| Interface CAN | Choisissez **Interface CAN**, sélectionnez l'appareil et 500 kbit/s. [Certaines clés](Adapters-and-systems.md#can-sticks-listen-first) écoutent d'abord et reprennent le débit de la voiture. |
| Interface CAN avec Wi-Fi | Rejoignez son réseau, choisissez **Interface CAN par Wi-Fi** et vérifiez l'adresse. La plupart utilisent `192.168.4.1:23`. |
| Câble KKL | A ses propres pages en mode Expert, voir [Anciennes VW et BMW](Older-VW-and-BMW-cars.md). |

Si Caruspex ne connaît pas le nom d'un appareil Bluetooth, il demande si c'est votre adaptateur OBD. Ne répondez oui que si c'est celui qui est
dans la prise. Des lampes et des imprimantes à proximité peuvent aussi figurer dans la liste.

## Ce qui se passe après la connexion

Caruspex lit le VIN et vous dit de quelle voiture il s'agit. Quand plusieurs modèles correspondent, il demande. La voiture reçoit
sa fiche dans le [garage](Garage-and-backup.md), même [sans VIN](Garage-and-backup.md#cars-without-a-vin), et Caruspex mémorise l'adaptateur, le port et le protocole : la fois suivante est plus rapide.

Appuyez ensuite sur **Tout lire** sur la page d'accueil. Caruspex lit à tour de rôle la voiture, ses défauts et chaque calculateur. Il ne fait que lire et ne change rien. Si une étape n'obtient pas de réponse, il passe au bout d'un moment à la suivante. À la fin, vous pouvez créer un rapport d'essai, qui laisse de côté le VIN et la plaque d'immatriculation.

## Bonnes étapes suivantes

- [Défauts et que faire](Faults-and-what-to-do.md)
- [Bilan de santé](Health-check.md)
- [Se repérer](Finding-your-way-around.md)

## Si la connexion échoue

Caruspex affiche une courte liste de vérifications avec ce qu'il a déjà découvert. Les raisons les plus fréquentes sont un contact coupé, un pilote USB manquant et un autre programme qui monopolise l'adaptateur. Plus d'informations dans [Dépannage](Troubleshooting.md).
