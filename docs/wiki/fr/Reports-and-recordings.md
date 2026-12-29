<!-- en: beef3d2d -->
# Rapports et enregistrements

## Rapport de diagnostic

Le rapport met sur papier le véhicule, le bilan de santé, les défauts, les moniteurs de disponibilité, les données figées et les tests des composants, pour vous ou pour le garage.

- Dans l'application : depuis le garage tant que la voiture est connectée, ou à la fin d'un contrôle. Sur un ordinateur c'est un PDF, sur un téléphone une page HTML que tout navigateur peut afficher et imprimer.
- Depuis un terminal : `caruspex_cli report --port COM5 report.pdf`
- Un code QR peut transmettre une version courte à un autre téléphone. Du VIN, elle ne montre que la marque, le modèle et l'année.

Le rapport contient le VIN, parce qu'un garage en a besoin. Regardez-le avant de le transmettre.

## Rapport d'essai

**Tout lire** sur la page d'accueil se termine par **Créer un rapport d'essai**. Il est destiné au projet et laisse de côté le VIN et la plaque d'immatriculation. Vous voyez d'abord le texte et décidez de le copier, de l'enregistrer, de l'envoyer par e-mail ou de le publier.

## Enregistrements

Un enregistrement contient chaque commande et chaque réponse d'une session. Il aide à trouver un défaut dans Caruspex sans avoir votre voiture.

1. Ouvrez le journal en bas et appuyez sur **Enregistrer**.
2. Faites ce que vous voulez enregistrer, puis **Arrêter l'enregistrement**.
3. **Partager l'enregistrement** crée une copie pour les autres et montre ce qui y reste.

| Retiré de la copie | Reste dedans |
|---|---|
| les derniers chiffres du VIN, le port et l'adresse de l'adaptateur, l'heure, numéros de série et codes d'atelier | requêtes et réponses, type d'adaptateur, protocole, date |

Un enregistrement peut être rejoué sur la page **Connecter** ou avec `--replay <file>`, dans l'application et en ligne de commande.

## Le journal

Le journal montre ce que Caruspex et la voiture se disent. Le VIN, les numéros de série et les adresses y sont masqués, une
capture d'écran ne les révèle donc pas. **Copier** emporte tout le texte, par exemple pour une question sur GitHub, et laisse aussi de côté
le nom de l'adaptateur. Du VIN, il reste au plus le constructeur, le modèle et l'année.

Un fichier journal, que vous pouvez activer dans les [réglages](Settings.md), contient tout. Ne le publiez pas.

## Valeurs en CSV

**Valeurs en direct** enregistre des fichiers CSV, tout comme `caruspex_cli log`. **Comparer des trajets** lit les deux.
