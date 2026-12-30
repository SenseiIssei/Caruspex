<!-- en: e05103cc -->
# Valeurs en direct

## La page

**Valeurs en direct** (mode Expert) montre ce que les capteurs mesurent à l'instant. Caruspex demande à la voiture quelles valeurs elle possède, vous ne voyez donc que ce que votre voiture propose.

<img src="../screenshot-live.png" alt="Valeurs en direct avec un graphique" width="800">

- Cochez des valeurs pour les tracer sur un même graphique, cherchez ou filtrez les autres.
- Chaque valeur a son minimum, sa moyenne et son maximum.
- **Vos propres seuils d'alerte** : quand une valeur en franchit un, un message apparaît sur toutes les pages, avec un son si vous le souhaitez.
- **Enregistrer les dernières minutes** conserve après coup jusqu'à dix minutes, même si aucun enregistrement n'était en cours.
- **Enregistrer l'enregistrement** sauvegarde les valeurs, **Enregistrer la liste** sauvegarde quelles valeurs la voiture propose.
- Moins de valeurs à la fois, c'est des valeurs plus rapides. Les voitures sur ligne K sont lentes par conception.

## Toutes les valeurs

**Toutes les valeurs** montre tout ce que votre voiture fournit, avec nom, chiffre et unité, en plein écran. Le bouton se trouve sur la page d'accueil,
en mode débutant aussi. Vous n'avez rien à choisir au préalable.

- Seules les valeurs affichées à l'écran sont demandées. Quand vous faites défiler, la demande avance avec vous.
- Une valeur que la voiture ne donne pas trois fois de suite disparaît. La dernière ligne indique combien sont masquées, et **Demander à nouveau**
  les fait revenir.

Certaines voitures plus anciennes disent ne pas avoir de valeurs et en envoient quand même quelques-unes. Caruspex demande alors lui-même les valeurs habituelles. Cette méthode
n'a pas encore été essayée sur une vraie voiture.

## Valeurs du constructeur

En plus des valeurs standard, il existe des packs pour certaines marques et certains modèles, par exemple la température d'huile, la pression des pneus ou les cellules de batterie. La plupart viennent du projet libre OBDb et sont proposés d'eux-mêmes quand votre voiture est reconnue.

Certains moteurs ne donnent quelques valeurs que dans leur *session de diagnostic étendue*. En mode Expert, Caruspex l'ouvre uniquement pour les lire, marque ces valeurs avec **Session 03** et revient ensuite à la session normale. Cela peut être désactivé dans les réglages.

Vous pouvez aussi charger une liste au format CSV de l'application Torque. Caruspex n'envoie que les lignes qui **lisent**, et seulement aux adresses de diagnostic habituelles. Il écarte les autres lignes et dit pourquoi.

Une telle liste peut contenir des formules avec conditions, textes, sommes et moyennes, voir [Equations](../equations.md) (en
anglais). Un tableau de points redresse un capteur qui mesure de travers, par exemple celui du réservoir de carburant. Pour une
valeur qui additionne ou lisse dans le temps, vous choisissez si elle reprend de là à la prochaine mesure de cette voiture.

Le bouton à côté d'une telle valeur la règle pour cette voiture : la désactiver complètement, la lire à chaque mesure ou l'utiliser comme valeur standard. Si votre voiture ne donne pas le niveau de carburant par la voie habituelle, votre propre valeur remplit alors la tuile, les tableaux et l'ordinateur de bord. Une valeur calculée à partir d'autres lit celles-ci d'elle-même.

Une formule peut aussi utiliser ce que le garage sait de la voiture, par exemple `car{TankCapacity}` pour la taille du réservoir. Tous les noms
sont dans [Équations](../equations.md).

## Quand un capteur indique une valeur fausse

La jauge à carburant de certaines voitures indique un réservoir à moitié plein alors qu'il ne l'est pas. Si vous savez quelle lecture correspond à quelle quantité,
un tableau de points corrige cela. Caruspex peut relever ces points pendant que vous roulez et faites le plein. C'est désactivé tant que vous ne l'activez pas
pour la voiture, sous [Calibrage](Garage-and-backup.md#calibration) dans le garage.

## Tableaux

Vos propres instruments, jusqu'à six tableaux par voiture. Chaque valeur peut être un chiffre, un cadran rond, une barre ou une courbe de son historique. Seul ce qui est à l'écran est demandé à la voiture.

## Mode conduite

De grandes valeurs à lire d'un coup d'œil. Il peut surveiller l'apparition de nouveaux défauts toutes les 30 secondes et lire les avertissements à voix haute avec la voix de l'appareil. L'affichage pare-brise inverse l'image en miroir, pour un téléphone posé sur le tableau de bord la nuit.

> Préparez tout à l'arrêt. Un passager peut le manipuler, le conducteur jamais.

## Autres pages de mesure

| Page | Ce qu'elle fait |
|---|---|
| Ordinateur de bord | distance, consommation, coût et style de conduite ; le trajet est conservé dans le garage. Le carburant et la taille du moteur sont enregistrés pour chaque voiture |
| Puissance | temps de 0 à 100 km/h, de 80 à 120 km/h, de 0 à 60 mph, au quart de mile et freinage, sur routes fermées uniquement |
| Comparer des trajets | affiche un trajet enregistré avec ses valeurs les plus basses et les plus hautes, ou en superpose deux, par exemple avant et après une réparation. Dans un trajet seul, vous pouvez nommer un instant avec **Marquer le point**, y revenir et enregistrer les valeurs qui l'entourent dans un fichier |
| Statistiques | minimum, moyenne et maximum de la mesure en cours |

La consommation que la voiture n'indique pas elle-même est calculée à partir de la masse d'air et n'est qu'une estimation.
