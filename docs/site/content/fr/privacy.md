# Confidentialité

Caruspex fonctionne sur votre ordinateur. Il n'a ni compte, ni cloud, ni pistage.

## Ce qui est enregistré

Tout reste sur votre ordinateur :

| Quoi | Quand | Où |
|---|---|---|
| Réglages | toujours | le dossier des réglages de votre système (le bouton **Ouvrir l'emplacement de stockage** dans les réglages l'affiche) |
| Garage : VIN, voiture, contrôles, relevés de kilométrage, les dix dernières recherches de tous les calculateurs (numéros de pièce, versions de logiciel, codes défaut), les vingt derniers résultats des tests de composants (mode 06), la dernière connexion qui a fonctionné, ce qui distingue les voitures sans VIN (numéro de série et logiciel des calculateurs), les adaptateurs attribués à une voiture | après la connexion d'une voiture | à côté des réglages, dans le dossier de données de Caruspex |
| Ce que Caruspex a écrit dans une voiture (pour l'instant seulement celle de démonstration) : heure, VIN, numéro de pièce du calculateur, ancienne et nouvelle valeur, codes défaut avant et après | seulement quand vous faites écrire quelque chose | le dossier `writes` à côté du garage |
| Enregistrements et fichiers CSV | seulement quand vous les lancez | là où vous les enregistrez |
| Les dernières minutes des valeurs en direct, dix au plus | pendant que vous mesurez des valeurs en direct | seulement en mémoire, jusqu'à la connexion de la voiture suivante ou la fermeture de Caruspex |
| Fichier calendrier avec les dates d'entretien : nom de la voiture, entretiens avec leurs notes, sans le VIN | seulement quand vous l'enregistrez | là où vous l'enregistrez |
| Fichier journal | seulement si vous l'activez dans les réglages | le chemin que vous choisissez |
| Rapports de plantage | seulement si Caruspex plante | le dossier `crash-reports` à côté du garage |
| Rapports de problème | seulement si un rapport doit attendre internet, ainsi que les numéros des rapports envoyés | le dossier `problem-reports` à côté du garage |
| Valeurs en direct personnelles | seulement si vous importez une liste | `custom_pids.csv`, `kept_values.json`, à côté des réglages |
| Rapports du premier test KKL | seulement quand vous en enregistrez un | le dossier `test-reports` dans le dossier des réglages ; le VIN et le numéro d'antidémarrage sont raccourcis, sauf si vous cochez la case |
| Données de calibrage d'un capteur | seulement si vous ajoutez une courbe dans le garage | le dossier `calibration` à côté de `garage.json`, sans date, position ni VIN |

Vous pouvez supprimer n'importe lequel de ces fichiers à tout moment. Sur le téléphone, la sauvegarde du système (Google, iCloud) peut en contenir une copie.

## Ce qui est envoyé

À chaque installation, y compris après une mise à jour depuis une version plus ancienne, Caruspex demande une fois s'il doit rechercher des mises à jour. Ce n'est qu'après un oui qu'il demande à GitHub s'il existe une version plus récente, au démarrage et toutes les six heures tant qu'il tourne. Rien sur vous ni sur la voiture n'est envoyé avec. Sans un oui, aucune requête n'est envoyée à GitHub. Vous pouvez le modifier à tout moment dans les réglages, sous **Fenêtre et langue**. En dehors de cela, Caruspex ne se connecte à internet que lorsque vous envoyez un rapport de problème ou le fichier d'un contrôle complet (voir plus bas). La communication avec un adaptateur Wi-Fi, un câble ENET ou une voiture DoIP reste dans votre réseau local.

À partir de la version 0.42, il y a une requête de plus, et seulement si vous choisissez un pays pour le prix du carburant dans l'ordinateur de bord. Caruspex charge alors, au plus une fois par jour, un petit fichier avec les prix moyens de tous les pays depuis son site web, hébergé chez GitHub. Le pays choisi n'est pas transmis. GitHub voit votre adresse IP et la version de Caruspex.

Seules les versions publiées sur GitHub cherchent des mises à jour ; une copie que vous compilez vous-même ne le fait jamais. Quand Caruspex cherche ou télécharge une mise à jour, GitHub voit, comme pour tout téléchargement, l'adresse IP de l'ordinateur et la version de Caruspex ; Caruspex n'envoie ni ne conserve rien d'autre, et personne d'autre, le projet compris, ne le voit. La déclaration de confidentialité de GitHub s'applique. Les mises à jour ne sont téléchargées que depuis les versions du dépôt Caruspex. Des boutons comme **Signaler sur GitHub** ouvrent seulement votre navigateur ; ce que vous y publiez dépend de vous. Installé depuis F-Droid, Caruspex ne demande rien et ne cherche jamais de mises à jour : c'est F-Droid qui les apporte.

## iPhone et iPad

Caruspex demande le Bluetooth pour joindre un adaptateur Bluetooth LE et le réseau local pour joindre un adaptateur Wi-Fi. Il ne demande jamais votre position. À partir de la version 0.42, la version de TestFlight demande une fois si elle peut chercher de nouvelles versions sur GitHub, comme décrit plus haut. Sinon, l'application ne se connecte à Internet que lorsque vous envoyez un rapport de problème ou le fichier d'un contrôle complet ; les nouvelles versions passent par Apple. Si vous installez une version de test avec TestFlight, Apple transmet au projet les rapports de plantage, les chiffres d'utilisation et les commentaires que vous envoyez. La politique de confidentialité d'Apple s'y applique.

## Android

Jusqu'à Android 11, le système ne laisse une application trouver des adaptateurs Bluetooth LE qu'avec l'autorisation de localisation. Caruspex la demande uniquement pour cela et ne lit jamais votre position. À partir d'Android 12, il demande à la place l'autorisation Bluetooth, déclarée comme jamais utilisée pour la localisation. Si un adaptateur Bluetooth classique refuse la connexion, Caruspex regarde si l'application Torque est installée, car elle peut occuper l'adaptateur. Cela sert uniquement à afficher une indication à l'écran.

## Rapports de problème seulement sur demande

Si quelque chose ne marche pas ou si Caruspex plante, **Signaler un problème** prépare un rapport sur votre ordinateur : version, système, langue, la page ouverte, l'erreur, le type d'adaptateur et s'il est connecté, le nombre de calculateurs et de codes trouvés, le protocole, la marque, le modèle et l'année de la voiture, et les dernières demandes à la voiture avec leurs réponses. Il indique aussi les pages ouvertes, les boutons pressés et ce que faisait le programme, avec les temps, mais jamais ce que vous avez saisi. En sont retirés les sept derniers caractères du VIN, les numéros de série, le numéro de l'antidémarrage, les adresses, le nom de l'adaptateur, vos notes du garage et votre dossier personnel. **Qu'est-ce qui est envoyé ?** montre le texte exact. Vous pouvez le copier, l'enregistrer ou le signaler sur GitHub, où il est public. Sur Android, l'iPhone et le Mac, il indique aussi si Caruspex peut utiliser le Bluetooth. Pour un appareil Bluetooth LE, il contient aussi les numéros techniques de ses services, sans son nom ni son adresse. Vous pouvez aussi l'envoyer par e-mail ; le projet voit alors votre adresse e-mail. Sur GitHub, le nom de votre compte figure à côté.

**Contrôler toute la voiture** lit tout une fois et note chaque requête à l'adaptateur et à la voiture avec sa réponse et son temps, même si le journal est désactivé. Caruspex en fait un fichier : ce journal et un rapport comme ci-dessus, avec les codes défaut. Les mêmes données en sont retirées. La fenêtre montre son contenu, et il ne part nulle part, sauf si tu appuies sur **Envoyer le fichier** ou si tu l'enregistres et le transmets toi-même. Le journal non nettoyé est supprimé dès que le fichier est prêt, et le fichier à la fermeture de la fenêtre. Sur ton appareil, il ne reste que ce que tu as enregistré.

**Envoyer anonymement** et **Envoyer le fichier** envoient le rapport ou le fichier au serveur du projet, et seulement quand vous appuyez dessus. Le serveur est exploité par le développeur de Caruspex (SenseiIssei, dev@senseiissei.dev) et se trouve chez IONOS SE en Allemagne. Les rapports et les fichiers y restent au plus 30 jours, puis ils sont supprimés. Pour corriger un défaut, une copie peut arriver sur l'ordinateur du projet ; elle aussi est supprimée au plus tard après 180 jours. La transmission est chiffrée. Le serveur voit alors votre adresse IP, la garde quelques minutes en mémoire pour se protéger d'un afflux de requêtes et ne la note nulle part. Si l'envoi ne fonctionne pas sur le moment, un rapport attend au plus 30 jours sur votre appareil et part dès que c'est possible ; d'ici là, vous pouvez le supprimer dans les réglages, sous **Mes rapports**. Un fichier n'attend pas. Votre adresse e-mail ne figure dans le rapport que si vous la saisissez vous-même parce que vous voulez une réponse ; le rapport n'est alors plus anonyme.

Après une réparation, Caruspex demande ce que c'était. La réponse reste sur votre appareil. Si vous appuyez sur **Partager**, la fenêtre montre le texte avant tout envoi : le code défaut, le type de voiture, la pièce et la phrase que vous avez écrite. Vous pouvez l'envoyer anonymement au serveur indiqué ci-dessus, ou ouvrir GitHub dans votre navigateur ou un e-mail ; rien n'est envoyé tout seul.

## Responsable et vos droits

Le responsable des données qui arrivent au projet est :

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex est un projet de loisir d'un particulier, pas une entreprise.

**Base juridique :** Je traite les rapports et les fichiers avec votre consentement (art. 6, par. 1, point a du RGPD), que vous donnez en appuyant sur le bouton. Le fait que le serveur garde brièvement l'adresse IP en mémoire repose sur l'intérêt légitime de le protéger d'un afflux de requêtes (art. 6, par. 1, point f du RGPD). Vous n'êtes pas obligé d'envoyer quoi que ce soit ; Caruspex fonctionne aussi sans cela.

**Vos droits :** Vous pouvez demander l'accès à vos données, les faire rectifier, effacer ou en faire limiter le traitement, les recevoir dans un format courant et vous opposer au traitement. Vous pouvez retirer votre consentement à tout moment pour l'avenir. Pour cela, écrivez à l'adresse ci-dessus et indiquez le numéro de votre rapport. Sans ce numéro, un rapport anonyme ne peut être rattaché à personne.

**Réclamation :** Vous pouvez introduire une réclamation auprès d'une autorité de protection des données, par exemple celle de votre lieu de résidence.

## Programmes d'IA (serveur MCP)

À partir de la version 0.33, l'outil en ligne de commande `caruspex_cli` peut servir de serveur MCP à des programmes d'IA comme Claude Desktop. Il ne tourne que si vous l'y inscrivez vous-même. Caruspex n'envoie toujours rien sur Internet, mais il remet ses réponses au programme d'IA, et la plupart de ces programmes les transmettent au fournisseur de l'IA.

Ces réponses contiennent les codes défaut, les valeurs en direct, la marque, le modèle et l'année de la voiture, des numéros de pièce et un VIN raccourci. Le VIN complet et les numéros de série n'y figurent que si vous lancez le serveur avec `--full-ids`. Le garage n'est jamais lu. Ce que le fournisseur de l'IA fait des réponses est indiqué dans sa propre politique de confidentialité.

L'application peut prêter sa connexion à ce serveur, mais seulement si vous activez **L'IA lit en parallèle** dans les réglages, et seulement jusqu'à ce que vous fermiez Caruspex. Les mêmes réponses vont alors à l'IA, toujours avec un VIN raccourci, même avec `--full-ids`. Un signe dans la barre de titre montre que c'est activé et ce qui est en train d'être lu. Les 20 dernières requêtes ne sont gardées qu'en mémoire vive.

## Partager des enregistrements sans données personnelles

Les enregistrements de vraies voitures aident à améliorer Caruspex pour plus de voitures. **Partager l'enregistrement** prépare une copie et vous montre exactement ce qui reste et ce qui part :

- **Retiré** : les derniers chiffres du VIN (partout dans le fichier), le nom du port et l'adresse Bluetooth ou réseau de l'adaptateur, l'heure, les numéros de série et codes d'atelier, les numéros de l'antidémarrage et de l'adaptateur.
- **Jamais dans un enregistrement** : votre position et vos données d'utilisateur.
- **Reste** : les requêtes et les réponses, le type d'adaptateur, le protocole et la date. Si un constructeur range un numéro de série à un endroit qui lui est propre, il peut encore figurer dans une réponse.

Le fichier reste sur votre ordinateur jusqu'à ce que vous l'enregistriez et le joigniez vous-même à un ticket GitHub. Rien n'est envoyé automatiquement.

## Le programme de test

Le [formulaire de rapport de test](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) demande la voiture, l'année, le moteur et l'adaptateur. Il ne demande qu'un VIN raccourci ; ne publiez jamais le VIN complet, votre plaque d'immatriculation ou votre nom.

## Caruspex Web

Caruspex Web fonctionne entièrement dans le navigateur. La page ne charge que ses propres fichiers depuis GitHub Pages ; comme pour tout site web, GitHub voit l'adresse IP. L'adaptateur ne parle qu'à l'onglet ouvert, les codes défaut ne sont envoyés nulle part et rien n'est conservé après la visite : pas de compte, pas de cookies, pas de comptage. La politique de sécurité de la page bloque les connexions vers toute autre adresse. Les codes défaut ne sont effacés qu'après confirmation.
