<!-- en: ad612b92 -->
# Garage et sauvegarde

Chaque voiture que Caruspex a vue reçoit une fiche dans le **Garage**, reconnue par son VIN. Tout reste sur votre appareil.

## Ce que contient une voiture

| Onglet | Ce qu'on y trouve |
|---|---|
| Historique | chaque contrôle avec note, défauts et compteur kilométrique ; un avertissement si le kilométrage a baissé |
| Entretien | ce qui est à faire et quand, selon la distance ou le temps |
| Trajets | les trajets de l'ordinateur de bord |
| Carnet de carburant | les pleins ; deux pleins complets donnent la consommation réelle |
| Recherches | les dernières recherches de tous les calculateurs et ce qui a changé entre elles |
| Tests des composants | à quel point les tests de la voiture elle-même s'approchent de leurs limites au fil du temps |
| Remarque | tout ce dont vous voulez vous souvenir |

Les voitures anciennes sans VIN dans le calculateur ne peuvent pas être reconnues une nouvelle fois.

## Sauvegarde

1. **Sauvegarder le garage** enregistre tout dans un seul fichier JSON.
2. **Charger une sauvegarde** ajoute les voitures d'un tel fichier. Rien n'est supprimé.

C'est aussi la façon d'emporter votre garage sur un autre ordinateur. Le fichier contient les VIN complets et vos notes, ne le publiez donc pas.

**Supprimer** efface une voiture avec son historique. C'est irréversible.

## Où sont les fichiers

**Ouvrir l'emplacement de stockage** dans les réglages ouvre le dossier. Le garage est un seul fichier, `garage.json`. S'il ne peut pas être ouvert, parce qu'un logiciel de sauvegarde le bloque par exemple, Caruspex le dit et réessaie. S'il est abîmé, l'ancien fichier est conservé.
