<!-- en: e7c0706c -->
# Bilan de santé

Un bouton, une courte mesure et une note de 0 à 100. Chaque point perdu est expliqué.

<img src="../screenshot-health.png" alt="Résultat d'un bilan de santé" width="800">

## Comment faire

1. Connectez-vous et démarrez le moteur. Un moteur chaud donne le meilleur résultat.
2. Ouvrez **Bilan de santé**, choisissez 15, 30 ou 90 secondes et lancez.
3. Lisez les constatations de haut en bas : les plus graves sont en premier.

## Ce qui est contrôlé

Les codes défaut et le voyant moteur, les moniteurs de disponibilité, le mélange de carburant, les sondes lambda, les ratés d'allumage, le refroidissement et les autres températures, l'alimentation 12 V, les tests de composants de la voiture elle-même (mode 06), et la distance parcourue depuis l'effacement de la mémoire ou avec le voyant allumé. Les camions ont leurs propres contrôles.

Ce à quoi la voiture n'a pas répondu est listé à part. Le résultat ne prétend jamais en savoir plus que ce que la voiture a dit.

## Comment la note est calculée

Elle part de 100. Chaque remarque coûte 3 points, chaque avertissement 12, chaque constatation grave 30. Avec un avertissement, la note ne dépasse jamais 84, avec une constatation grave jamais 49, pour qu'un gros problème ne puisse pas se cacher derrière de nombreux bons résultats. Si la voiture ne répond à aucun des contrôles, il n'y a pas de note.

## Les contrôles un par un

Deux pages en mode Expert montrent les détails :

- **Contrôles et antipollution** : les moniteurs de disponibilité depuis l'effacement et sur ce trajet, comment terminer ceux qui sont encore ouverts, et les données figées (freeze frame). Le contrôle technique exige que les moniteurs soient complets.
- **Surveillance des composants** : les résultats des tests de la voiture elle-même avec la valeur mesurée et ses limites, pas seulement réussi ou échoué. Ils sont conservés dans le [garage](Garage-and-backup.md), et à partir du troisième résultat, Caruspex montre si une valeur se dirige vers sa limite.

**Contrôles et antipollution** a aussi un champ pour taper des commandes d'adaptateur telles que `ATI` ou `0100`. Seul ce qui lit ou configure l'adaptateur est autorisé.
