# Valeurs en direct

La page **Valeurs en direct** (mode expert) montre ce que mesurent les capteurs en ce moment. En mode débutant, le **Mode conduite** affiche les valeurs les plus importantes en gros caractères.

![Valeurs en direct](screenshot-live.png)

## Ce qu'il y a

- Toutes les valeurs du mode 01 de la SAE J1979 jusqu'au PID C4 : 145 PID avec plus de 300 mesures, regroupées et consultables par recherche. C'est la voiture elle-même qui dit lesquelles elle propose.
- Kilométrage, rapport engagé, température d'huile, consommation, couple, pression de suralimentation, températures d'échappement, filtre à particules, AdBlue, NOx et batterie hybride, dans la mesure où la voiture les transmet.
- Une courbe défilante pour plusieurs valeurs à la fois. Sur de longues fenêtres (jusqu'à une heure), la courbe éclaircit les anciens points mais garde chaque pic et chaque creux.
- Enregistrement en CSV.
- La liste des valeurs que cette voiture propose, en CSV avec **Enregistrer la liste** ou avec `caruspex_cli pids`.
- Valeur minimale, moyenne et maximale de chaque mesure, et **vos propres seuils d'alerte** : quand une valeur passe au-dessus ou en dessous de votre seuil, un message apparaît sur toutes les pages, avec un son si vous le souhaitez.
- **Nouveaux codes défaut aussitôt** : tant que des valeurs sont lues, Caruspex demande les défauts en attente toutes les 30 secondes. Si un nouveau code apparaît, un message avec un son s'affiche sur toutes les pages, souvent avant que le voyant moteur ne s'allume. Désactivé par défaut, cela s'active dans **Mode conduite** ou dans les réglages, sous **Valeurs en direct**.
- **Tableaux** : vos propres tableaux avec les valeurs qui vous intéressent, chacune en nombre, cadran, barre ou courbe de la dernière minute. Ils sont enregistrés par voiture. Seul ce qui est à l'écran est lu.
- **Affichage pare-brise** en mode conduite : une image inversée sur fond noir qui apparaît à l'endroit dans le pare-brise quand l'appareil est posé à plat sur le tableau de bord.

## Valeurs constructeur et valeurs personnelles

- **Batteries de voitures électriques** : état de santé, charge, tensions des cellules avec leur écart et températures pour Hyundai Kona et Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf et Tesla Model 3 et Y (par écoute du bus CAN), sur la page **Batterie VE**.
- **Valeurs OBDb** pour environ 640 véhicules de plus (pression des pneus, huile, kilométrage et d'autres), proposées d'elles-mêmes pour la voiture détectée.
- **Session de diagnostic étendue** : certaines valeurs des diesels du groupe Volkswagen, comme la masse de suie mesurée et la distance depuis la dernière régénération, ne sont fournies par le calculateur moteur que dans sa session de diagnostic étendue. En mode expert, Caruspex y fait passer le calculateur tant que ces valeurs sont interrogées, uniquement pour les lire, les marque avec **Session 03** et le remet ensuite en session normale. Cela se désactive dans les réglages, sous **Valeurs constructeur**. Si le calculateur refuse, par exemple en roulant, la valeur en indique la raison.
- **Vos propres valeurs** au format CSV de Torque, très répandu, équations comprises.

![Batterie et recharge](screenshot-battery.png)

## À quelle vitesse ?

Le nombre de valeurs par seconde dépend de la voiture et de l'adaptateur. Les voitures en CAN répondent vite ; les voitures sur K-Line sont lentes par conception. Un OBDLink permet à Caruspex de demander jusqu'à 24 valeurs d'un coup (voir [OBDLink et STN](obdlink-stn.md)) ; une interface CAN brute est le moyen le plus rapide.

## Enregistrement et relecture

Une session entière avec la voiture peut être enregistrée dans un fichier et relue plus tard sans la voiture, pratique pour chercher une panne. Avec **Partager l'enregistrement**, un enregistrement peut être préparé pour le projet sans données personnelles, voir [confidentialité](privacy.md).

La page **Comparer des trajets** superpose deux trajets enregistrés de la même voiture, par exemple avant et après une réparation. Chaque valeur est comparée là où les deux avaient le même régime, la même vitesse ou la même charge, et les différences nettes viennent en premier. Les enregistrements, le CSV des valeurs en direct et le CSV de `caruspex_cli log` conviennent. Les fichiers restent sur votre ordinateur.
