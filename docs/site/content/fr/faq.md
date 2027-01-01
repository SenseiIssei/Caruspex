# Questions fréquentes

## Caruspex est-il payant ?

Non. Caruspex est un logiciel libre sous licence MIT, sans publicité, sans compte et sans options payantes.

## Quel adaptateur acheter ?

Pour la plupart des gens, un ELM327 USB avec une puce FTDI ou CH340, ou un OBDLink (Bluetooth ou USB), est le meilleur départ. Pour VW, Audi, Seat et Skoda d'avant 2004 environ, ajoutez un [câble KKL](kkl.md) ; pour BMW et Mini à partir de la série F, un [câble ENET](enet.md). La [vue d'ensemble des interfaces](interfaces.md) les compare.

## Est-ce que ça marchera avec ma voiture ?

Toute voiture avec OBD-II ou EOBD fonctionne pour le moteur : en Europe, les voitures essence à partir de 2001 et les diesels à partir de 2004, aux États-Unis à partir de 1996, au Japon les nouveaux modèles à partir d'octobre 2008. Les voitures plus anciennes du groupe VW à partir d'environ 1990 fonctionnent avec le câble KKL. La page **Véhicules** indique quelle méthode fonctionne pour une voiture donnée. Les motos à partir d'Euro 5 fonctionnent avec un câble adaptateur pour leur prise de diagnostic.

## A-t-il été testé sur ma voiture ?

Caruspex est testé avec des calculateurs simulés. {{tested-cars}} Aidez-nous avec un [rapport de test](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml).

## Caruspex peut-il abîmer ma voiture ?

Caruspex lit surtout. Il n'écrit qu'après vous avoir demandé : l'effacement des codes défaut et, avec le câble KKL VAG, le test des actionneurs et le réglage de base du papillon (uniquement en KWP1281). Il ne code jamais, ne reprogramme jamais et ne modifie jamais les valeurs d'adaptation. Ne l'utilisez pas en roulant.

## Peut-il modifier le kilométrage, l'antidémarrage ou coder des fonctions ?

Non, et il ne le fera pas. Il en va de même pour les clés, les données d'airbag et d'accident, les freins, la direction, la dépollution et la reprogrammation. C'est juridiquement délicat ou dangereux, et ce n'est pas le but de cet outil. Il ne code pas non plus de fonctions.

Ce qui existe pour l'instant : Caruspex peut remettre à zéro le rappel d'entretien de la voiture de démonstration intégrée. Il demande d'abord, enregistre l'ancienne valeur, relit ce qui a été écrit et peut annuler la modification. Sur une vraie voiture, il refuse. Cela n'a jamais été essayé sur une vraie voiture.

## Pourquoi l'adaptateur annonce la version 2.1 alors que certaines choses échouent ?

Beaucoup d'adaptateurs bon marché annoncent une version d'ELM327 plus récente que ce qu'ils sont réellement. Le **Test de l'adaptateur** détermine quelles commandes l'adaptateur connaît vraiment.

## Pourquoi les valeurs sont-elles lentes sur ma voiture ancienne ?

Les voitures sur K-Line (environ 2001 à 2007 en Europe) répondent lentement par conception. Les voitures en CAN sont bien plus rapides.

## Caruspex envoie-t-il mes données quelque part ?

Non. Seule la recherche de mises à jour demande à GitHub la dernière version, et seulement après un oui de votre part ; vous pouvez le modifier à tout moment. Voir [confidentialité](privacy.md).

## Comment puis-je aider ?

Envoyez un rapport de test de votre voiture, partagez un enregistrement, signalez des bugs ou améliorez une traduction : le guide est [TRANSLATING.md](https://github.com/SenseiIssei/Caruspex/blob/main/translations/TRANSLATING.md), et le bouton **Améliorer la traduction** dans les réglages l'ouvre.

Le code est aussi le bienvenu : [CONTRIBUTING.md](https://github.com/SenseiIssei/Caruspex/blob/main/CONTRIBUTING.md) explique (en anglais) comment compiler Caruspex et ce qu'il faut pour une pull request.

## Une question ou un problème ? {#contact}

Écrivez un e-mail à [dev@senseiissei.dev](mailto:dev@senseiissei.dev) ou publiez sur [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose), les deux conviennent. Sur GitHub, tout le monde peut lire. N'indiquez ni le VIN ni d'autres données privées si vous ne voulez pas les partager.
