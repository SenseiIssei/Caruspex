# Caruspex

Caruspex est un logiciel de diagnostic gratuit pour voitures et motos. Il tourne sous Windows, Linux et macOS, parle 18 langues et fonctionne avec les adaptateurs que les gens possèdent vraiment : la fiche ELM327 bon marché, un OBDLink, un câble KKL pour les voitures plus anciennes du groupe Volkswagen, un câble ENET pour BMW, et des interfaces CAN professionnelles.

![La vue d'ensemble avec les cadrans en direct](screenshot-overview.png)

{{start}}

## Ce qu'il fait

- Lit et efface les codes défaut, les explique avec des mots simples et dit si vous pouvez continuer à rouler.
- Affiche les valeurs en direct : températures, vitesse, mélange, pression de suralimentation, tension de batterie et bien d'autres, en chiffres et en courbes.
- Interroge chaque calculateur de la voiture, pas seulement le moteur, dans la mesure où la voiture et l'adaptateur le permettent.
- Contrôle une voiture d'occasion avant l'achat : le VIN correspond-il, les kilométrages concordent-ils, des défauts ont-ils été effacés peu avant ?
- Montre la voiture comme un modèle en verre dans lequel défauts et valeurs s'allument là où ils se trouvent.
- Vous dit quoi faire ensuite : s'arrêter maintenant, aller au garage bientôt, ou ça peut attendre.

## Par où commencer

1. [Installez Caruspex](install.md) sur votre ordinateur.
2. Suivez les [premiers pas](first-steps.md) : essayez la voiture de démo, puis connectez la vôtre.
3. Cherchez votre adaptateur dans [adaptateurs et interfaces](interfaces.md).
4. Lisez ce que Caruspex enregistre et envoie dans [confidentialité](privacy.md). En bref : rien ne quitte votre ordinateur, sauf si vous le partagez vous-même.

> Caruspex lit surtout. Il n'écrit qu'après vous avoir demandé : l'effacement des codes défaut et, avec le câble KKL VAG, le test des actionneurs et le réglage de base du papillon (uniquement en KWP1281). Il ne code jamais les calculateurs, ne modifie jamais le kilométrage et ne touche jamais à l'antidémarrage.

## Sans installation

- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=fr) lit et efface les codes défaut directement dans le navigateur, via un adaptateur ELM327 en USB ou en Bluetooth LE. Il fonctionne dans Chrome et Edge. C'est un prototype, testé jusqu'ici uniquement avec l'émulateur de Caruspex.
- La [base de codes défaut](https://senseiissei.github.io/Caruspex/fr/dtc/index.html) explique plus de 3 400 codes génériques, chacun sur sa propre page : signification, urgence, causes fréquentes et ce que l'on peut vérifier soi-même.

## État honnête

Caruspex est développé d'après les spécifications et testé avec des calculateurs simulés, de fausses passerelles et de faux pilotes. Vérifié jusqu'ici sur du vrai matériel : un OBDLink avec la puce STN2232, sans voiture, et un câble KKL sur une Audi A6 C5 (2001), où le moteur, l'ABS et l'airbag ont répondu. Si vous essayez Caruspex sur votre voiture, envoyez un [rapport de test](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) : chaque rapport allonge la liste des voitures testées.
