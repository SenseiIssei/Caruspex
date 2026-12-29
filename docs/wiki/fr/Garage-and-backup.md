<!-- en: 3c0b36cc -->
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
