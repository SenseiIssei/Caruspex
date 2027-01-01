<!-- en: cf380211 -->
# Voiture de démo

La voiture de démo est intégrée à Caruspex. C'est un adaptateur simulé avec une voiture simulée derrière, si bien que chaque page peut être essayée sans voiture, sans adaptateur et sans internet.

## La démarrer

- Dans l'application : **Connecter**, puis **Voiture de démo**.
- Depuis un terminal : `caruspex --demo`, ou avec l'outil en ligne de commande `caruspex_cli read --demo`.

## Ce qu'elle simule

- Une voiture à essence moderne sur CAN qui démarre, chauffe au ralenti puis répète un trajet : accélérer, rouler, freiner, s'arrêter.
- Un calculateur moteur et un calculateur de boîte avec des défauts enregistrés et en attente, des données figées (freeze frame), des moniteurs de disponibilité et des tests de composants.
- ABS, airbag, combiné d'instruments et climatisation, qui ne répondent qu'en UDS, comme dans une vraie voiture.
- L'effacement : les défauts disparaissent et les moniteurs de disponibilité repartent de zéro, comme en réalité.
- Un camion avec cinq calculateurs sur SAE J1939.
- Pour les pages KKL et BMW, il y a des voitures simulées dans la liste des ports : une Audi A2, une BMW E46 et une BMW E60.

La voiture est inventée. Ses défauts et ses valeurs ne disent rien d'un modèle réel.

## Pour les développeurs

| Interrupteur | Ce qu'il fait |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` ou `obdlink-ex` | l'adaptateur de démo répond comme un OBDLink avec ses réseaux supplémentaires |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | débranche le câble après ce délai, pour voir à quoi ressemble une connexion perdue |

Une vraie session peut être rejouée de la même façon, voir les [enregistrements](Reports-and-recordings.md#recordings).

## L'horloge de la voiture de démonstration

Lancée avec `--demo-clock`, l'application fait tourner la voiture de démonstration ou un enregistrement sur une horloge
que vous pouvez contrôler. Sans l'option, l'application fonctionne comme avant. Une instance lancée ainsi ne propose ni
adaptateur réel ni connexion réseau.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Le véhicule ou l'enregistrement se choisit avec `--demo-vehicle`, `--demo`, `--demo-pack` ou `--replay`, ou dans un
fichier de configuration de démarrage donné avec `--demo-config`. Seul celui-là est proposé sur la page **Connexion**.
Il reste en mémoire lors de la déconnexion, donc une nouvelle connexion poursuit la même exécution à l'heure actuelle.

La barre de titre affiche le temps d'exécution. Elle ouvre le panneau de contrôle du temps, qui met l'horloge en pause
tant qu'il est ouvert. Le panneau affiche le préréglage et les réglages de temps et propose :

- la vitesse : un champ numérique, les boutons 0.25, 0.5, 1, 2 et 10, et **Aussi vite que possible** ;
- **Mettre en pause** et **Reprendre** ;
- l'avance rapide d'un nombre de secondes ou jusqu'à un temps d'exécution, qui exécute chaque événement en chemin ;
- le saut d'un nombre de secondes, qui avance sans exécuter les événements intermédiaires et fausse la simulation.

| Option | Ce qu'elle fait |
|---|---|
| `--demo-rate <r>` ou `--demo-rate max` | la vitesse de départ, ou aussi vite que possible |
| `--demo-preset <name>` | l'un de `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | comment le simulateur horodate ses réponses |
| `--demo-app-processing real\|encoded\|zero` | temps mesuré, fixe ou nul pour le traitement dans l'application |
| `--demo-idle paced\|skip` | attendre le temps d'inactivité, ou passer directement à l'événement suivant |
| `--demo-start-date <date>` | la date du temps d'exécution 0 |
| `--demo-script <file>` | exécuter des commandes du banc de test à des temps d'exécution donnés |
| `--demo-record-costs <file>` | écrire les temps de traitement mesurés dans un fichier, avec le traitement réel |
| `--demo-log-scheduling` | écrire le journal de planification du simulateur |
| `--demo-debug-clock-events` | uniquement pour déboguer l'horloge de l'application : envoyer chaque événement de l'horloge. Très verbeux et génère beaucoup de données ; désactivé par défaut |
| `--replay-pacing realtime\|fast` | la lecture de départ d'un enregistrement |

L'outil en ligne de commande exécute les mêmes scripts du banc de test avec `caruspex_cli log --demo-clock --demo-script <file>` et enregistre les coûts avec `--demo-record-costs <file>`. Il n'a pas de fenêtre et refuse les commandes de script qui contrôlent le panneau de commande du temps. Si une commande de script échoue, l'outil en ligne de commande s'arrête avec une erreur.

Normalement, l'application n'envoie aucun événement `demo_clock`. L'interface lit l'état actuel de l'horloge cinq
fois par seconde. Utilisez `--demo-debug-clock-events`, ou `"debug_clock_events": true` dans le fichier de
configuration de démarrage de `--demo-config`, uniquement pour comprendre pourquoi l'horloge fonctionne mal. Ce
mode de débogage est très verbeux et génère beaucoup de données. Il est désactivé par défaut. L'outil en ligne de
commande accepte le même champ de configuration, mais n'écrit aucun événement d'horloge.

Pendant la lecture d'un enregistrement, le même panneau affiche le numéro du passage. La lecture en temps réel se fait à
la vitesse 1, la lecture rapide aussi vite que possible, et toute autre vitesse peut être choisie. L'enregistrement ne
règle pas l'horloge : ses réponses sont planifiées sur le temps d'exécution, et quand un passage se termine, le suivant
commence.

## Paquets de véhicule

À la place de la voiture intégrée, la démonstration peut charger un paquet de véhicule. C'est un fichier JSON qui décrit une
voiture : protocole, calculateurs, valeurs, VIN et défauts. Il est destiné à ceux qui testent Caruspex ou développent à partir de lui.

Sur la page **Connecter**, choisissez la voiture de démonstration, puis le paquet dans la liste en dessous. Le champ **Graine** accepte un nombre ou `random`.
La même graine reproduit un déroulement.

| Paquet intégré | Ce que c'est |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, sans VIN, niveau de carburant seulement par la requête propre au constructeur |
| `j1850-vpw` | J1850 VPW avec VIN et niveau de carburant |
| `iso9141-no-vin` | ISO 9141-2, sans VIN, seulement quelques valeurs |
| `can29-two-units` | CAN sur 29 bits, deux calculateurs répondent à la même requête |
| `kwp-fast` | KWP2000 avec initialisation rapide |
| `multi-ecu-legacy` | J1850 VPW, les réponses de deux calculateurs entrent en collision |
| `refuel-and-disconnect` | le réservoir est rempli et la connexion se coupe, à un moment fixe |
| `intermittent-faults` | des défauts et des silences qui surviennent au hasard |
| `wrong-fuel-sender` | CAN, une jauge de carburant qui indique 75 % pour un niveau réel de 50 %, avec ballottement, et le débit de carburant en 015E |

### Lancer un paquet sans passer par la page

| Ligne de commande | Application | Effet |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | charge un paquet intégré ou un fichier |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | fixe la graine |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | répare les petites erreurs du paquet et les énumère |

### Un paquet à partir de votre propre enregistrement

`caruspex_cli pack-from-recording <recording> -o <pack.json>` transforme un [enregistrement](Reports-and-recordings.md#recordings) en un
paquet qui répond comme la voiture enregistrée.

- Le VIN, les numéros de série, les codes d'atelier et les adresses sont remplacés par des valeurs inventées. Avec `--include-vin`, ils restent.
- Le résumé affiche chaque valeur remplacée à côté de l'originale. Gardez-le pour vous.
- Un fichier existant n'est remplacé qu'avec `--force`. L'enregistrement n'est jamais modifié.

### Écrire un paquet

- Les **valeurs** peuvent être fixes, suivre le trajet intégré, ou être une rampe, une courbe, des paliers, une séquence ou du bruit. Une `sequence` avance
  à chaque lecture ; avec `repeat` à false, elle reste sur sa dernière valeur.
- Les **événements** surviennent à un moment fixe (`at_s`), après un nombre de requêtes (`at_request`) ou au hasard (`chance_per_request`,
  `rate_per_minute`, limités par `cooldown_s`, `max_times`, `after_s` et `before_s`). Ils coupent la connexion, rendent un
  calculateur muet ou modifient ses défauts.
- **Collisions** : `collision` fait arriver une réponse en `data_error`, `garbled` ou `duplicate`.
- **Après une coupure** causée par un événement, une nouvelle connexion poursuit le même déroulement. Si vous vous déconnectez vous-même ou choisissez un autre
  paquet ou une autre graine, il recommence.
- **Reproduire un déroulement** : les événements réglés sur le temps peuvent tomber sur une autre requête sur un ordinateur plus lent.
- **Limites** : un fichier fait au plus 1 MB. Les champs inconnus, les valeurs qui se réfèrent les unes aux autres en boucle et les chaînes de plus de 16
  valeurs sont refusés. Chaque erreur est indiquée avec son emplacement, par exemple `signals.fuel.then[1].clamp`.
