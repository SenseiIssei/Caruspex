<!-- en: 8199679d -->
# Réglages

Tout s'applique immédiatement, sauf la langue et l'apparence, qui changent au prochain démarrage.

## Réglages courants

| Réglage | Ce qu'il fait |
|---|---|
| Mode | Débutant ou Expert, voir [Se repérer](Finding-your-way-around.md) |
| Ouvrir l'assistant de configuration | vous guide à nouveau de l'adaptateur à la première connexion |
| Contraste élevé, taille du texte | plus facile à lire, aussi en plein soleil |
| Se connecter au dernier port utilisé au démarrage | un clic de moins si vous utilisez toujours le même adaptateur |
| Surveiller les nouveaux codes défaut pendant la mesure | interroge toutes les 30 secondes, désactivé au départ |

## Connexion et mesure

Ces réglages sont pour les adaptateurs difficiles. Les valeurs par défaut conviennent à presque tout le monde.

| Réglage | Valeur par défaut | Quand le changer |
|---|---|---|
| Vitesse de transmission de l'adaptateur | automatique | vous connaissez la vitesse et voulez vous connecter plus vite |
| Ordre des protocoles | ligne K d'abord | *CAN d'abord* trouve un peu plus vite les voitures récentes |
| Patience avec l'adaptateur | 100 % | plus pour un clone poussif |
| Temporisation | standard | *rapide* seulement avec un bon adaptateur |
| Intervalle entre deux requêtes | 20 ms | 0 signifie aussi vite que l'adaptateur le peut |
| Fenêtre de temps du graphique | 60 s | jusqu'à une heure |
| Session de diagnostic étendue | activée | désactivez-la si vous n'en voulez pas, voir [Valeurs en direct](Live-values.md#values-of-the-maker) |
| Tentatives pour l'effacement persistant | 5 | |
| Demander avant d'effacer | activé | laissez-le activé |
| Continuer à fonctionner en arrière-plan (Android uniquement) | activé | désactivez-le si l'ordinateur de bord et le calibrage doivent s'arrêter quand l'application n'est pas à l'écran |

## Fenêtre et langue

- **Langue** : 20 langues, ou celle de votre système. **Apparence** : sombre, claire ou comme le système.
- Rechercher une nouvelle version et **Installer les mises à jour automatiquement**, voir [Mises à jour et vérification](Updates-and-verifying-downloads.md).

- **Unités** et **Devise** : selon la région ou choisies à la main, par exemple miles, °F, gallons et mpg.

## Ce qui appartient à une seule voiture

Le carburant, la taille du moteur, la taille du réservoir, les tableaux de bord et les valeurs personnelles ne sont pas dans les réglages. Caruspex les conserve avec chaque voiture dans le
[garage](Garage-and-backup.md) et les change de lui-même quand vous vous connectez à une autre voiture. Ils font partie de la sauvegarde.

## L'IA lit en parallèle

Un programme d'IA sur cet ordinateur peut utiliser la connexion de Caruspex, uniquement pour lire et uniquement jusqu'à ce que
vous fermiez Caruspex. C'est désactivé tant que vous ne l'activez pas. Ce que cela signifie se trouve dans [Programmes d'IA](AI-programs.md).

## Vos données

- **Journal** : le journal peut aussi être écrit dans un fichier. Contrairement à la fenêtre, le fichier ne masque rien et peut contenir le VIN complet.
- **Ouvrir l'emplacement de stockage** montre le dossier contenant tout ce que Caruspex a enregistré.
- **Supprimer toutes les données** efface le garage, les données de calibrage, les réglages et les rapports sur cet appareil. C'est irréversible. Rien ne change dans
  la voiture. Les fichiers que vous avez sauvegardés vous-même restent.
