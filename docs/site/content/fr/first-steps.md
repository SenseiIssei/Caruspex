# Premiers pas

## 1. Essayez la voiture de démo

Pas besoin de voiture pour faire un tour. Sur la page **Connecter**, choisissez **Voiture de démo** : elle roule, chauffe, a quelques défauts enregistrés et répond comme un vrai ELM327. Toutes les pages fonctionnent avec elle.

## 2. Choisissez votre langue et votre mode

Caruspex suit la langue de votre système. Dans les **Réglages**, vous pouvez choisir l'une des 18 langues et l'apparence claire ou sombre ; les deux changent au prochain démarrage.

Le **mode débutant** affiche les pages du quotidien. Le **mode expert** ajoute les outils d'atelier : les pages KKL, l'adaptation, les commandes brutes de l'adaptateur et les adresses des calculateurs.

## 3. Connectez votre voiture

1. Trouvez la prise de diagnostic : l'[assistant de connexion](connect.md) montre où elle se trouve dans votre voiture.
2. Branchez l'adaptateur et mettez le contact. Le moteur peut tourner, mais ce n'est pas obligatoire.
3. Sur la page **Connecter**, choisissez le type de connexion, ou laissez Caruspex chercher tout seul sur tous les ports.

Au premier démarrage, l'assistant de connexion s'ouvre tout seul. Chaque étape peut être sautée, et l'assistant reste accessible depuis les réglages et la page Connecter.

![La page Connecter](screenshot-connect.png)

## 4. Un premier regard sur la voiture

Après la connexion, Caruspex lit le VIN et vous dit de quelle voiture il s'agit. Bons points de départ :

- **Bilan de santé** : un bouton, une demi-minute, une note de 0 à 100 avec chaque point perdu expliqué.
- **Que dois-je faire maintenant ?** : tout ce qui a été trouvé, classé en trois niveaux.
- La [mémoire de défauts](faults.md) et les [valeurs en direct](live.md).

![Bilan de santé](screenshot-health.png)

## 5. Garage et rapports

Chaque voiture est reconnue par son VIN et a sa propre fiche dans le garage, avec l'historique de ses contrôles et de ses relevés de kilométrage. Le rapport d'inspection peut être enregistré en PDF pour le garage.

Le garage conserve aussi les recherches de tous les calculateurs et montre ce qui a changé entre deux d'entre elles : codes défaut nouveaux ou disparus, autre logiciel, autre calculateur. Pratique avant et après un passage à l'atelier.

Le garage garde aussi les résultats des tests de composants (mode 06), les autotests du catalyseur, des sondes lambda et autres. Dès le troisième résultat, on voit si une valeur se dirige vers sa limite, bien avant que le voyant s'allume.
