<!-- en: 26a48e48 -->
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
| `random-drive-car` | CAN, une voiture dont l'itinéraire et la physique sont aléatoires et écrits sous forme de formules |
| `tank-sim-random-van` | J1850 PWM, un fourgon dont le réservoir et les ravitaillements sont aléatoires, avec un bruit réaliste ; niveau de carburant uniquement par 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, le même fourgon avec peu de bruit |

### Lancer un paquet sans passer par la page

| Ligne de commande | Application | Effet |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | charge un paquet intégré ou un fichier |
| `--demo-variant <name>` | | applique une variante nommée du pack (répétable) |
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
- **Notes (`note`)** : chaque objet d'un paquet peut avoir une chaîne `"note"`, un commentaire pour ceux qui lisent le paquet. Elle n'est pas enregistrée, ne change rien pendant l'exécution du paquet, n'est pas affichée dans l'application et n'est pas traduite. Les autres champs inconnus sont toujours signalés.
- Par convention, les signaux intermédiaires qui ne font pas partie de ce que la voiture signale sont nommés `tmp_<partie>_...`, où `<partie>` nomme la partie du paquet à laquelle ils appartiennent, comme `tmp_trip_`, `tmp_tank_` ou `tmp_noise_`, et les signaux de chaque partie sont regroupés dans le fichier. Un signal intermédiaire lu par une seule formule est inséré dans cette formule au chargement du paquet.
- Dans `random-drive-car`, `starts` (démarrages du moteur jusqu'ici) et `litres_used` (carburant utilisé depuis le début de l'exécution) sont là pour être observés pendant les tests ; rien dans le paquet ne les lit.
- **Limites** : un fichier fait au plus 1 MB. Les champs inconnus, les valeurs qui se réfèrent les unes aux autres en boucle et les chaînes de plus de 16
  valeurs sont refusés. Chaque erreur est indiquée avec son emplacement, par exemple `signals.fuel.then[1].clamp`.
