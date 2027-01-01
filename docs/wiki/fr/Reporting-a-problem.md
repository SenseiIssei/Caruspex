<!-- en: c2b7611d -->
# Signaler un problème

## La façon simple

Appuyez sur **Signaler un problème** dans la barre de titre ou dans les réglages. Caruspex crée un rapport sur votre appareil et vous montre le **texte exact** avant qu'il se passe quoi que ce soit. Ajoutez une phrase si vous voulez, puis choisissez :

| Voie | Qui voit quoi |
|---|---|
| **Signaler sur GitHub** | le rapport est public, avec le nom de votre compte |
| **Envoyer par e-mail** | je suis seul à le recevoir, avec votre adresse e-mail |
| **Envoyer anonymement** | je suis seul à le recevoir, sans votre nom ; le serveur voit votre adresse IP et ne l'enregistre pas |

Vous pouvez aussi le copier ou l'enregistrer. Si le serveur est injoignable, le rapport attend sur votre appareil et part plus tard. Un long rapport est joint sous forme compressée, comme un seul long mot à la fin. S'il est trop long même ainsi, Caruspex le copie et indique où le coller.

| Dans le rapport | Jamais dans le rapport |
|---|---|
| version, système, langue | les sept derniers caractères du VIN |
| le message d'erreur | numéros de série et numéro d'antidémarrage |
| type d'adaptateur et protocole | les adresses et le nom de l'adaptateur |
| marque, modèle et année de la voiture | vos notes dans le garage |
| les dernières requêtes à la voiture avec leurs réponses | votre dossier personnel |
| les dernières pages et boutons, et ce que faisait le programme | ce que vous avez saisi ailleurs |

## Il manque des calculateurs, ou la connexion échoue

Appuie sur **Contrôler toute la voiture**. Le bouton est à côté de l'erreur quand la connexion échoue, sur la page de démarrage quand des calculateurs n'ont pas été trouvés, dans la fenêtre pour signaler un problème et dans les réglages. Mets le contact, reste à l'arrêt et attends quelques minutes. Caruspex ne fait que lire : l'adaptateur, la voiture, chaque valeur une fois, les défauts et chaque calculateur.

À la fin, il y a **un fichier** avec tout ce que l'adaptateur et la voiture ont dit, avec les temps. Tu peux tout regarder avant ; ce qui n'est jamais dans un rapport n'y est pas non plus. **Envoyer le fichier** l'envoie à mon serveur et affiche un numéro que tu peux indiquer sur GitHub. Si cela ne marche pas : **Enregistrer et ouvrir un mail** enregistre le fichier, le montre dans son dossier et ouvre un mail pour moi : fais-y glisser le fichier. Ne le publie pas sur GitHub, où tout le monde peut le lire.

## Quelle voie

| Quoi | Où |
|---|---|
| quelque chose ne marche pas | [signalement de bug](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| ça marche, ou pas, sur ma voiture | [rapport d'essai](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| il me manque quelque chose | [demande de fonction](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| j'ai une question | [discussions](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| une faille de sécurité | en privé, voir [Sécurité](Security.md) |
| une question, ou pas de compte GitHub | un e-mail à [dev@senseiissei.dev](mailto:dev@senseiissei.dev) |

L'allemand et l'anglais conviennent tous les deux.

## Ce qui aide le plus

1. La version de Caruspex et de votre système.
2. La marque, le modèle, l'année et le moteur de la voiture.
3. L'adaptateur, avec le nom imprimé dessus.
4. Ce que vous avez fait, ce que vous attendiez et ce qui s'est passé.
5. Un [enregistrement](Reports-and-recordings.md#recordings) créé avec **Partager l'enregistrement**.

**Tout ce qui est sur GitHub est public.** Ne publiez pas votre VIN complet, votre plaque d'immatriculation ou votre nom.

Je m'occupe seul de Caruspex, sur mon temps libre. Je lis chaque rapport, mais je ne peux pas promettre quand je pourrai m'en occuper.
