<!-- en: 842b7778 -->
# Caruspex

**Caruspex lit ce que votre voiture a mémorisé et vous l'explique avec des mots simples.** C'est un logiciel de diagnostic gratuit pour les voitures, les motos et les camions : branchez un adaptateur sur la prise de diagnostic, connectez-vous et vous voyez les défauts, ce qu'ils signifient, à quel point c'est urgent et quoi faire ensuite. Il fonctionne sous Windows, Linux, macOS et Android, parle 18 langues et marche sans compte, sans publicité et sans internet. Une application iPhone est en cours de test.

Ce wiki décrit la version **{{version}}**.

<img src="../screenshot-overview.png" alt="Page d'accueil de Caruspex avec la voiture de démo" width="800">

## Pour qui

- Les **propriétaires de voiture** qui veulent savoir ce que signifie un voyant avant d'aller au garage.
- Les **personnes qui achètent une voiture d'occasion** et veulent voir ce qui se cache derrière une mémoire de défauts fraîchement effacée.
- Les **mécaniciens amateurs** qui ont besoin des valeurs en direct, de tous les calculateurs et des blocs de valeurs des anciennes voitures du groupe Volkswagen.
- Les **développeurs** qui veulent un cœur de diagnostic ouvert en Rust, un outil en ligne de commande ou des données libres sur les voitures.

## Par où commencer

| Je veux ... | Page |
|---|---|
| l'installer | [Installation](Installation.md) |
| savoir quel adaptateur acheter | [Choisir un adaptateur](Choosing-an-adapter.md) |
| me connecter à ma voiture pour la première fois | [Première connexion](First-connection.md) |
| faire un tour sans voiture | [Voiture de démo](Demo-car.md) |
| comprendre un code défaut | [Défauts et que faire](Faults-and-what-to-do.md) |
| savoir si ma voiture est prise en charge | [Véhicules et couverture](Vehicles-and-coverage.md) |
| réparer une connexion qui ne marche pas | [Dépannage](Troubleshooting.md) |
| l'utiliser dans un script | [Ligne de commande](Command-line.md) |
| le compiler ou le modifier | [Compiler et tester](Building-and-testing.md) |

## Tout ce que contient ce wiki

{{map}}

## À lire d'abord, s'il vous plaît

- **Seules quelques vraies voitures ont été essayées jusqu'ici.** La plus grande partie de Caruspex est testée avec des calculateurs simulés. La liste, en toute franchise, se trouve dans [Voitures testées](Tested-cars.md), et un rapport venant de votre voiture aide beaucoup.
- **Caruspex lit surtout.** Ce qu'il peut modifier dans une voiture, et ce qu'il ne fait jamais, se trouve dans [Sécurité et limites](Safety-and-limits.md).
- **Ne le manipulez jamais en roulant.** Préparez tout avec la voiture à l'arrêt.

## Ailleurs

- [Télécharger la dernière version](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Site de documentation](https://senseiissei.github.io/Caruspex/en/index.html) en 18 langues
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), un prototype pour Chrome et Edge qui ne demande aucune installation
- [Base des codes défaut](https://senseiissei.github.io/Caruspex/en/dtc/index.html), une page par code générique
- Questions : [posez-la dans les discussions](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) ou écrivez à [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
