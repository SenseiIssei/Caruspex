<!-- en: 018936df -->
# Défauts et que faire

## La mémoire de défauts

La page **Mémoire de défauts** lit ce que les calculateurs ont mémorisé et l'explique avec des mots simples.

<img src="../screenshot-faults.png" alt="Mémoire de défauts avec des explications" width="800">

Pour chaque code, vous voyez :

- s'il est **enregistré**, **en attente** ou **permanent**, et quel calculateur l'a signalé,
- son degré d'urgence, le même sur toutes les pages. Le défaut le plus urgent est tout en haut et déjà ouvert,
- les causes courantes, ce que vous pouvez vérifier vous-même et une fourchette de coût approximative,
- où se trouve la pièce dans la voiture.

| Type | Signification |
|---|---|
| En attente | Vu une fois, pas encore confirmé. Le voyant est encore éteint. |
| Enregistré | Confirmé. Le voyant moteur est en général allumé. |
| Permanent | Ne peut pas être effacé à la main. La voiture le retire après avoir constaté elle-même que le défaut a disparu. |

Certaines voitures, par exemple chez Ford, listent aussi tous les codes dont le test n'a simplement pas encore été exécuté. Ce ne sont pas des défauts,
Caruspex les laisse donc de côté.

Pour les freins, la direction, l'airbag et l'ABS, Caruspex ne promet pas que vous pouvez continuer à rouler. Un code défaut ne peut pas le savoir.

Les codes constructeur comme P1xxx ont un sens différent selon la marque. Caruspex utilise le sens de la marque qu'il a détectée. Quand une seule source donne un sens, il le dit.

## Que faire ?

Cette page classe tout ce que Caruspex a trouvé en trois niveaux :

| Niveau | Signification |
|---|---|
| **S'arrêter** | Ne roulez plus, coupez le moteur, appelez de l'aide. |
| **Bientôt au garage** | Vous pouvez continuer à rouler, mais faites contrôler dans les prochaines semaines. |
| **Peut attendre** | Jusqu'au prochain entretien, ou cela se règle tout seul. |

Chaque point dit pourquoi, ce que cela peut coûter et quoi dire au garage. La prise de diagnostic ne permet pas de savoir si le voyant moteur *clignote* ou si un voyant rouge est allumé, c'est pourquoi deux cases vous le demandent.

<img src="../screenshot-todo.png" alt="Que faire, classé en trois niveaux" width="800">

> Un code défaut désigne un symptôme, pas toujours la pièce cassée. Les freins, les airbags et la direction sont l'affaire de personnes formées.

## Effacer les défauts

Caruspex demande avant d'effacer et relit la mémoire ensuite.

- **Effacer n'est pas réparer.** Un défaut dont la cause est toujours là revient.
- L'effacement remet aussi à zéro les **moniteurs de disponibilité**. Tant que la voiture n'a pas fait plusieurs trajets, le contrôle antipollution peut échouer.
- Les données figées (freeze frame), qui montrent le moment où le défaut est apparu, sont perdues. Enregistrez d'abord un [rapport](Reports-and-recordings.md).
- L'**effacement persistant** essaie plusieurs fois. Le nombre de tentatives est dans les réglages.

Un calculateur seul ne peut être effacé que si la dernière recherche l'a trouvé, voir [Calculateurs](Control-units.md).

### La réparation tient-elle ?

Après l'effacement, le garage se souvient des codes. Après chaque lecture, la page des défauts dit ce qu'ils sont devenus :
revenus, pas encore testés ou pas revenus jusqu'ici. Elle demande aussi **Qu'est-ce que c'était finalement ?** Vous choisissez la
pièce, et la réponse reste avec la voiture. Si le code revient, vous voyez ce que c'était la dernière fois. Si vous le souhaitez,
vous partagez la réponse : seuls le code, le type de voiture, la pièce et votre phrase sont envoyés. Quand assez de personnes
auront répondu, Caruspex montrera ce qu'un code était le plus souvent.

## Camions

Sur les camions et les bus, Caruspex lit les défauts actifs et précédents via SAE J1939, avec les voyants qui les accompagnent.

## Le lexique

Le **Lexique des codes défaut** en mode Expert explique les codes sans voiture. Cherchez par code ou par mot, par exemple `P0301` ou « sonde lambda », et filtrez par marque. Les codes génériques sont aussi sur le [site](https://senseiissei.github.io/Caruspex/en/dtc/index.html), une page chacun.

## Enregistrer la liste

La liste peut être enregistrée en CSV, et le tout ensemble sous forme de [rapport](Reports-and-recordings.md).
