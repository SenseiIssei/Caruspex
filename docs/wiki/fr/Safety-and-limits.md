<!-- en: b4c6cc36 -->
# Sécurité et limites

Caruspex est un projet de loisir gratuit sans aucune garantie, comme le dit la [licence MIT](../../LICENSE). Vous l'utilisez à vos risques et périls.

## Les règles pour vous

- **Ne le manipulez jamais en roulant.** Préparez tout à l'arrêt. Un passager peut regarder les valeurs.
- Ne faites rien qui fasse agir la voiture sans qu'elle soit garée et immobilisée, et seulement sur des voitures sur lesquelles vous avez le droit d'intervenir.
- Caruspex ne remplace pas un garage. Les freins, les airbags et la direction sont l'affaire de personnes formées.
- Ne touchez pas au système haute tension des voitures électriques.

## Ce que Caruspex peut modifier dans une voiture

Tout le reste ne fait que lire.

| Quoi | Où | Limites |
|---|---|---|
| Effacer les codes défaut | Mémoire de défauts, calculateurs, pages ligne K | demande d'abord ; un calculateur seul uniquement si la dernière recherche l'a trouvé |
| Test des sorties | Câble KKL | demande d'abord ; seulement moteur, climatisation et électronique centrale ; actionne de vraies pièces |
| Réglage de base du papillon | Câble KKL | demande d'abord ; seulement le moteur en KWP1281, seulement les blocs 060 et 098 |

L'outil en ligne de commande ne peut qu'effacer, et il le fait sans poser de question, parce que la commande est la décision.

Les commandes tapées à la main et vos propres listes de valeurs ne peuvent que lire. Certaines valeurs nécessitent la session de diagnostic étendue, que Caruspex n'ouvre que pour les lire, voir [Valeurs en direct](Live-values.md#values-of-the-maker).

## Ce que cette version ne fait pas

Elle ne code pas les calculateurs et n'écrit aucune valeur d'adaptation.

## Ce qu'il ne fait jamais

- la reprogrammation des calculateurs ou l'écriture dans leur mémoire
- le kilométrage, l'antidémarrage, les clés, les données d'airbag et d'accident, les chronotachygraphes
- le codage des freins ou de la direction
- la désactivation de l'antipollution
- le contournement de l'accès protégé d'un calculateur, la collecte ou la recherche au hasard de codes d'accès

Cela ne changera pas, et les pull requests qui l'ajoutent sont fermées. Une bonne partie est illégale dans de nombreux pays.

## Les limites du résultat

- Un code défaut désigne un symptôme, pas toujours la cause.
- Des significations peuvent venir d'une seule source, et dans ce cas l'application le dit.
- La plupart des voitures et des adaptateurs ne sont pas encore confirmés sur une vraie voiture, voir [Voitures testées](Tested-cars.md).
- Effacer n'est pas réparer et peut faire échouer le contrôle antipollution pendant un certain temps.
