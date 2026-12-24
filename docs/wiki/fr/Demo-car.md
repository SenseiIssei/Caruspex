<!-- en: 78ec6ef8 -->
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
