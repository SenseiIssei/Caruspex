<!-- en: 52865af6 -->
# Garage et sauvegarde

Chaque voiture que Caruspex a vue reçoit une fiche dans le **Garage**, reconnue en général par son VIN. Tout reste sur votre appareil.

## Ce que contient une voiture

| Onglet | Ce qu'on y trouve |
|---|---|
| Historique | chaque contrôle avec note, défauts et compteur kilométrique ; un avertissement si le kilométrage a baissé |
| Entretien | ce qui est à faire et quand, selon la distance ou le temps ; **Pour le calendrier** enregistre les dates dans un fichier pour votre téléphone ou votre ordinateur |
| Trajets | les trajets de l'ordinateur de bord |
| Carnet de carburant | les pleins ; deux pleins complets donnent la consommation réelle |
| Recherches | les dernières recherches de tous les calculateurs et ce qui a changé entre elles |
| Tests des composants | à quel point les tests de la voiture elle-même s'approchent de leurs limites au fil du temps |
| Remarque | tout ce dont vous voulez vous souvenir, la capacité du réservoir, ainsi que le carburant et la cylindrée utilisés par l'ordinateur de bord |
| Calibrage | les courbes de cette voiture et les mesures collectées pour elles |

## Voitures sans VIN

Beaucoup de voitures anciennes ne communiquent pas de VIN. Caruspex les reconnaît à d'autres choses, par exemple le numéro de
série du calculateur moteur. S'il n'est pas sûr, il demande.

- **Ajouter un véhicule sans VIN** crée une telle voiture à la main.
- **Cet adaptateur reste dans ce véhicule** lie un adaptateur à une voiture. Cela aide quand la voiture n'indique rien du tout.
- Si ce n'était pas la bonne voiture, **Ce n'est pas ce véhicule : enregistrer comme nouveau véhicule** arrange les choses.
- Choisissez le modèle sur la page de démarrage. Les textes des défauts et les valeurs supplémentaires s'y conforment alors, la fois suivante aussi.

## Sauvegarde

1. **Sauvegarder le garage** enregistre tout dans un seul fichier JSON.
2. **Charger une sauvegarde** ajoute les voitures d'un tel fichier. Rien n'est supprimé, et une voiture présente dans les deux
   est fusionnée. Pour une voiture déjà présente dans le garage, la capacité du réservoir et son origine, le carburant et la cylindrée sont restaurés depuis la sauvegarde. Si l'une de ces valeurs diffère, Caruspex affiche les changements et demande confirmation avant de les remplacer. Annuler ne charge rien. Si la sauvegarde ne contient pas de valeur valide pour l'une d'elles, la voiture conserve sa valeur actuelle et Caruspex vous l'indique.

C'est aussi la façon d'emporter votre garage sur un autre ordinateur. Le fichier contient les VIN complets et vos notes, ne le publiez donc pas.

**Supprimer** efface une voiture avec son historique. C'est irréversible.

## Où sont les fichiers

**Ouvrir l'emplacement de stockage** dans les réglages ouvre le dossier. Le garage est un seul fichier, `garage.json`. S'il ne peut pas être ouvert,
parce qu'un logiciel de sauvegarde le bloque par exemple, Caruspex le dit et réessaie. S'il est abîmé, il n'est pas écrasé,
et les trois dernières copies sont conservées.

## Calibrage

Certains capteurs mesurent quelque chose de lié à la valeur que vous voulez voir, et une courbe convertit l'un en l'autre : la position du flotteur de la jauge en carburant dans le réservoir, la tension de la batterie en charge restante, ou la tension d'un capteur de température en température. `INTERP(expr:'name')` dans une équation lit une telle courbe dans une table nommée de la voiture, dont les points doivent sinon être saisis à la main dans `garage.json`.

L'onglet **Calibrage** d'une voiture collecte les mesures à partir desquelles une telle courbe peut être déterminée. Chaque voiture peut avoir plusieurs courbes, enregistrées dans `calibration/<car>/<curve>/` à côté de `garage.json`.

- **Courbes.** Ajoutez une courbe à partir d'un modèle (niveau de carburant, charge de la batterie, température ou pression, capteur personnalisé) et modifiez ses réglages : le nom de la table, le capteur de l'axe x avec sa requête, son pack et son en-tête, l'unité de sortie, si la courbe monte ou descend, une plage fiable facultative pour les capteurs avec des zones mortes, un capteur de débit facultatif dont les valeurs sont additionnées au fil du temps (débit de carburant ou courant de batterie), une capacité facultative comme la capacité du réservoir, et les modes d'enregistrement utilisés par la courbe. Le modèle de niveau de carburant reprend la source du niveau de carburant et la capacité du réservoir de la voiture. Modifier les capteurs d'une courbe qui a déjà des mesures est refusé, afin de ne pas mélanger des données de capteurs différents ; créez plutôt une autre courbe.
- **Collecte de données.** La collecte pendant la conduite et la conservation des valeurs brutes sont désactivées jusqu'à ce que vous les activiez pour une courbe. La ligne d'état indique si des données sont collectées, et l'onglet montre quelle part du stockage de 8 MiB de la voiture est utilisée. Quand le stockage est plein, la collecte se met en pause et l'onglet propose de supprimer les mesures d'une courbe.
- **Enregistrement manuel.** Étapes mesurées guidées : démarrez une session, attendez que la valeur soit stable, reprenez la valeur de départ, ajoutez une quantité mesurée, comme les litres à la pompe, et enregistrez la valeur stable suivante, aussi souvent que nécessaire. Points de référence : attendez que la valeur soit stable et saisissez la valeur réelle connue. Les deux fonctionnent même si la collecte pendant la conduite est désactivée. Ils nécessitent que la voiture sélectionnée soit connectée.
- **Données collectées.** Les mesures sont listées par type : trajets, arrêts stabilisés, étapes mesurées et points de référence. Chacune peut être exclue, incluse à nouveau ou supprimée. Les données d'une courbe peuvent être exportées en JSON ou JSONL, ce qui suffit pour déterminer vous-même une courbe et la saisir comme table.

Pendant la conduite, le collecteur enregistre la valeur du capteur avant l'application d'une courbe, stocke de courts segments de conduite en mouvement et, séparément, les arrêts où la valeur s'est stabilisée. Les mesures enregistrées n'ont ni date, ni position, ni VIN. Les connexions de démo et de relecture ne lisent ni n'écrivent jamais les données de calibrage d'une voiture. **Supprimer toutes les données** supprime aussi les données de calibrage.

La collecte tourne en arrière-plan dans l'application dès que la voiture est connectée, quelle que soit la page ouverte. Sur Android, Caruspex démarre aussi un service de premier plan avec une notification silencieuse permanente tant que la collecte est active, afin de continuer à collecter lorsque vous changez d'application ou éteignez l'écran ; le service s'arrête à la déconnexion ou lorsque la collecte est désactivée. Android 13 et versions ultérieures demandent une fois l'autorisation de notification pour afficher cette notification permanente. Un ordinateur de bord démarré maintient le service de la même manière, et le service reste actif tant que la collecte ou l'ordinateur de bord en a besoin. Le réglage **Continuer à fonctionner en arrière-plan** contrôle le service et est activé par défaut.

## Réserve sous le niveau vide

La jauge indique vide avant que le réservoir le soit. Caruspex retient la plus grande quantité encore fournie ensuite. Les deux valeurs se trouvent dans l'onglet des notes de la voiture, et une sauvegarde les contient. Après avoir modifié la valeur de la jauge à vide ou la source du niveau de carburant, vérifiez que la réserve est toujours exacte.

Ce n'est pas une garantie. La voiture peut s'arrêter plus tôt, et une pompe à carburant qui tourne à sec s'abîme. Faites le plein à temps.
