<!-- en: 03184d66 -->
# Première connexion

Il vous faut la voiture, un [adaptateur](Choosing-an-adapter.md) et environ cinq minutes. Pas de voiture sous la main ? Prenez la [voiture de démo](Demo-car.md).

## Pas à pas

1. **Trouvez la prise.** Elle est à portée du conducteur, en général sous le tableau de bord près de la colonne de direction. L'assistant de configuration montre un dessin ; pour {{sockets}} générations de modèles, il connaît l'emplacement exact.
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
| Bluetooth LE | Lancez la recherche et choisissez-le. Pas d'appairage, sauf pour l'OBDLink CX : il n'accepte un nouvel appareil que dans les cinq premières minutes après son branchement. |
| Bluetooth classique | Sur un ordinateur, appairez-le d'abord dans les réglages du système, le code PIN est en général `1234` ou `0000`. |
| Wi-Fi | Rejoignez d'abord le réseau de l'adaptateur. La plupart utilisent l'adresse `192.168.0.10` et le port `35000`, qui sont préréglés. |
| ENET ou DoIP | Branchez le câble, attendez jusqu'à une minute qu'une adresse automatique soit attribuée, choisissez **Câble réseau** et laissez le champ vide. |
| Interface CAN | Choisissez **Interface CAN**, sélectionnez l'appareil et 500 kbit/s. |
| Câble KKL | A ses propres pages en mode Expert, voir [Anciennes VW et BMW](Older-VW-and-BMW-cars.md). |

## Ce qui se passe après la connexion

Caruspex lit le VIN et vous dit de quelle voiture il s'agit. Quand plusieurs modèles correspondent, il demande. La voiture reçoit sa fiche dans le [garage](Garage-and-backup.md), et Caruspex mémorise l'adaptateur, le port et le protocole : la fois suivante est plus rapide.

Appuyez ensuite sur **Tout lire** sur la page d'accueil. Caruspex lit à tour de rôle la voiture, ses défauts et chaque calculateur. Il ne fait que lire et ne change rien. À la fin, vous pouvez créer un rapport d'essai, qui laisse de côté le VIN et la plaque d'immatriculation.

## Bonnes étapes suivantes

- [Défauts et que faire](Faults-and-what-to-do.md)
- [Bilan de santé](Health-check.md)
- [Se repérer](Finding-your-way-around.md)

## Si la connexion échoue

Caruspex affiche une courte liste de vérifications avec ce qu'il a déjà découvert. Les raisons les plus fréquentes sont un contact coupé, un pilote USB manquant et un autre programme qui monopolise l'adaptateur. Plus d'informations dans [Dépannage](Troubleshooting.md).
