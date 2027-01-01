<!-- en: cfdd6d38 -->
# Ligne de commande

`caruspex_cli` fait sans fenêtre ce que l'application fait avec : pour les scripts, les serveurs et ceux qui aiment le terminal. Il est fourni avec l'installateur Windows et aussi dans une archive à part pour Windows, Linux et macOS.

## Premiers exemples

```bash
# Sans voiture
caruspex_cli read --demo

# Trouver le port, puis lire les défauts et les moniteurs de disponibilité
caruspex_cli ports
caruspex_cli read --port COM5

# Un adaptateur Wi-Fi, et une BMW avec un câble réseau
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Un rapport en PDF, en allemand
caruspex_cli report --port COM5 --lang de report.pdf
```

Sous Linux, un port s'appelle `/dev/ttyUSB0`, sous macOS `/dev/cu.usbserial-...`.

## Autres exemples

```bash
# Valeurs en direct en CSV : régime moteur, vitesse et liquide de refroidissement, deux fois par seconde pendant une minute
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Pour d'autres programmes
caruspex_cli read --port COM5 --json

# Tester un câble KKL sans la voiture, puis analyser une ancienne Volkswagen
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Valeurs constructeur d'un modèle
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Enregistrer une session et la rejouer plus tard
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Transformer un enregistrement en voiture pour la démonstration
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Un rapport de problème, ou le texte d'un ticket qui en contient un
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Un camion
caruspex_cli j1939 --port COM5
```

## Toutes les commandes et options

Voici la sortie de `caruspex_cli help` :

```text
{{cli-usage}}
```

## Bon à savoir

- `clear`, ainsi que `j1939 --clear`, effacent la mémoire de défauts seulement après que vous avez répondu `y`. `--yes` saute la
  question, pour les scripts. Lisez d'abord [ce que fait l'effacement](Faults-and-what-to-do.md#clearing-faults). Toutes les autres commandes ne
  font que lire ; avec `mcp`, l'effacement doit d'abord être autorisé.
- `caruspex_cli mcp` est destiné aux [programmes d'IA](AI-programs.md). Dans un terminal, il ne fait qu'attendre.
- `ecus --json` donne `null` avec une raison pour `status` et `misfires` quand ils n'ont pas pu être lus.
- `-v` masque le VIN, les numéros de série et les adresses, vous pouvez donc publier ses lignes. Avec `--include-vin`, il affiche tout.
- `log` n'écrase jamais un fichier existant.
- Avec `--json` ou du CSV sur la sortie standard, les lignes de `-v` vont sur la sortie d'erreur.
- `--did` nécessite `--ids`, et `--groups` nécessite `--address`.

## Codes de sortie

| Code | Signification |
|---|---|
| 0 | tout a fonctionné |
| 1 | mauvaise commande ou option, ou le fichier pour `log` existe déjà |
| 2 | le port ou la connexion n'a pas pu être ouvert |
| 3 | l'adaptateur ou le calculateur ne répond pas, ou une analyse n'a pas pu interroger tous les calculateurs |
| 4 | la voiture n'a donné aucune réponse à cette question |
| 5 | `log` s'est arrêté parce que la connexion a été perdue, ou le rapport n'a pas pu être écrit |

## Options de l'application

L'application elle-même a aussi des options. `caruspex --help` les liste.

| Option | Ce qu'elle fait |
|---|---|
| `--demo` | se connecter à la voiture de démo |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | se connecter au démarrage |
| `--replay <file.jsonl>` | rejouer un enregistrement |
| `--report <file>` | écrire un rapport après la connexion, puis quitter |
| `--page <name>` | ouvrir cette page, par exemple `faults` ou `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | pour cette exécution seulement |
| `--shot <file.png>`, `--size <WxH>` | enregistrer une image de la fenêtre, puis quitter |
