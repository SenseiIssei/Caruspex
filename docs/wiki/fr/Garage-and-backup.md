<!-- en: b21ffc04 -->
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
- **Calculer une courbe.** La carte **Calculer et utiliser la courbe** montre la table utilisée et la proposition calculée sous forme d'image de la courbe, et pour les courbes dont l'entrée et la sortie ont la même unité, aussi une image de l'écart (valeur corrigée moins valeur du capteur). Son axe y va de -35 % à +10 %, et une valeur sous 0 signifie que la jauge indique plus que la valeur corrigée. Les parties de la plage sans données sont tracées en pointillés. La carte montre la fiabilité de la proposition sous forme d'un nombre sur 100 (bonne, moyenne ou préliminaire), quelle part de la plage a des données, et la capacité estimée s'il y en a une. Choisissez une méthode de calcul parmi celles que les données collectées permettent, ou laissez-la sur automatique, et appuyez sur **Calculer maintenant**. **Calculer une courbe à la fin de chaque trajet** est désactivé tant que vous ne l'activez pas ; la fin de chaque trajet calcule alors une nouvelle proposition en arrière-plan. Une proposition ne change jamais d'elle-même la table utilisée.
- **Utiliser une courbe.** **Utiliser cette courbe** demande une fois confirmation, indique que la fonction est expérimentale et écrit la proposition dans la table de la courbe dans le Garage. Une table présente auparavant, par exemple saisie à la main, est conservée comme copie. **Rejeter** abandonne la proposition et laisse la table utilisée telle quelle. **Revenir à la table précédente** restaure la copie conservée, ou **Revenir à la valeur brute du capteur** supprime la table s'il n'y en avait pas avant. Si la table a été modifiée à la main après l'application de la courbe, une confirmation est demandée avant d'utiliser une autre proposition, de revenir en arrière ou de supprimer la courbe ; si vous continuez, la table modifiée est conservée dans le Garage sous un nom comme `fuel_level_saved_1`. Supprimer une courbe utilisée rétablit la table qui existait avant la courbe. Si l'enregistrement échoue, rien n'est modifié.
- **Le niveau de carburant 012F.** Tant qu'une courbe de carburant est utilisée, le niveau de carburant 012F est lu depuis le capteur de cette courbe et passe par la table utilisée, de sorte que 012F montre la part du réservoir plein. Le capteur est celui enregistré dans la courbe, par exemple une valeur du constructeur, ou 012F lui-même. Les valeurs enregistrées pour la voiture ne sont pas modifiées. **Utiliser cette courbe** est refusé, et rien n'est écrit, si une valeur est utilisée comme valeur standard pour le niveau de carburant et lit une autre valeur que le capteur de la courbe ; le message nomme cette valeur. Si une telle valeur est définie plus tard, pendant que la courbe est utilisée, 012F montre cette valeur au lieu de la courbe, et la carte **Calculer et utiliser une courbe** indique que la courbe de carburant utilisée n'est pas utilisée pour 012F et pourquoi. La carte l'indique aussi si le capteur de la courbe ne peut pas être lu comme source de 012F, est désactivé pour la voiture ou n'est pas lu, si la table de la courbe n'est plus dans le Garage, ou si une autre courbe de carburant utilisée est celle que suit 012F. **Revenir à la table précédente** (ou **Revenir à la valeur brute du capteur**) restaure la copie conservée, ou supprime la table s'il n'y en avait pas avant, et cesse d'utiliser la courbe pour 012F. 012F est alors lu de nouveau comme avant : depuis la valeur utilisée comme sa valeur standard, depuis la source de carburant trouvée pour la voiture, ou depuis le 012F propre à la voiture. Une courbe qui n'est pas une courbe de carburant, comme une courbe de batterie, ne change pas 012F.
- **Calcul sans l'application.** L'outil en ligne de commande peut ajuster une courbe à partir d'un fichier exporté sans l'application : `caruspex_cli calibrate export.json`. Il affiche la table ajustée et le score de qualité sur 100. `--method` choisit la méthode, `--trusted-min` et `--trusted-max` remplacent la plage de confiance, `--json` affiche le résultat en JSON, `--chart file.svg` écrit les images de la courbe et de l'écart, et `--animate file.html` écrit une animation montrant comment la courbe change à mesure que des mesures s'ajoutent. `--reference curve.json` superpose une courbe connue sur les images, seulement sur la dernière image de l'animation sauf si `--reference-all-frames` est indiqué.

Pendant la conduite, le collecteur enregistre la valeur du capteur avant l'application d'une courbe, stocke de courts segments de conduite en mouvement et, séparément, les arrêts où la valeur s'est stabilisée. Les mesures enregistrées n'ont ni date, ni position, ni VIN. Les connexions de démo et de relecture ne lisent ni n'écrivent jamais les données de calibrage d'une voiture. **Supprimer toutes les données** supprime aussi les données de calibrage.

La collecte tourne en arrière-plan dans l'application dès que la voiture est connectée, quelle que soit la page ouverte. Sur Android, Caruspex démarre aussi un service de premier plan avec une notification silencieuse permanente tant que la collecte est active, afin de continuer à collecter lorsque vous changez d'application ou éteignez l'écran ; le service s'arrête à la déconnexion ou lorsque la collecte est désactivée. Android 13 et versions ultérieures demandent une fois l'autorisation de notification pour afficher cette notification permanente. Un ordinateur de bord démarré maintient le service de la même manière, et le service reste actif tant que la collecte ou l'ordinateur de bord en a besoin. Le réglage **Continuer à fonctionner en arrière-plan** contrôle le service et est activé par défaut.
