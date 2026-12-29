<!-- en: 92619711 -->
# Programmes d'IA

Un programme d'IA sur votre ordinateur peut lire la voiture à travers Caruspex. Vous demandez avec vos propres mots, par exemple
« Qu'est-ce qui ne va pas avec ma voiture ? », l'IA choisit la demande et Caruspex fait la lecture. Cela fonctionne avec tous les
programmes qui parlent le *Model Context Protocol* (MCP).

**Jusqu'ici, cela n'a été testé qu'avec la voiture de démo, avec des enregistrements et avec des adaptateurs simulés, pas sur une vraie voiture.**

## Avant de commencer

- **Les réponses vont à l'IA que vous avez choisie**, avec la plupart des programmes aux serveurs de son fabricant. C'est pourquoi
  le VIN est raccourci et les numéros de série sont omis. Le garage n'est jamais lu.
- **Uniquement avec la voiture garée**, jamais en roulant.
- **Une IA peut se tromper.** Caruspex dit ce qui a été mesuré. Ce que l'IA en fait lui appartient. Un code défaut désigne un
  circuit, pas la pièce à acheter.

## La mise en place

1. Il vous faut l'[outil en ligne de commande](Command-line.md) `caruspex_cli`. L'installateur Windows l'apporte avec lui.
2. Déclarez-le dans votre programme d'IA comme serveur local : le chemin complet de `caruspex_cli` comme commande et `mcp` comme
   argument. L'entrée exacte pour chaque programme se trouve dans [docs/mcp.md](../mcp.md#setting-it-up).
3. Essayez sans voiture : demandez à l'IA de se connecter à la voiture de démo.

Le programme d'IA démarre Caruspex de lui-même et l'arrête ensuite. Aucun port réseau n'est ouvert.

## Ce que l'IA peut faire

| Elle peut | Voiture nécessaire |
|---|---|
| expliquer un code défaut, trouver un modèle et sa prise, lister les adaptateurs | non |
| lire les défauts, les valeurs en direct, l'état des moniteurs, les calculateurs et le bilan de santé | oui |
| effacer les défauts du moteur et de la boîte, seulement si vous l'avez autorisé au démarrage | oui |

Il n'y a ni codage, ni test d'actionneurs, ni commande tapée à la main. Ces outils n'y existent pas.

## La laisser lire en même temps que l'application

Quand Caruspex est ouvert et connecté, l'IA peut utiliser cette connexion, aussi avec les adaptateurs Bluetooth LE, qu'elle ne
peut pas ouvrir elle-même. Activez-le dans les [réglages](Settings.md) sous **L'IA lit en parallèle**. Cela s'arrête quand vous fermez Caruspex.

- L'IA ne peut y faire que lire. L'effacement n'est pas possible par ce chemin.
- Ce sur quoi vous cliquez passe en premier. Vous pouvez réduire Caruspex ou travailler dans une autre fenêtre, l'IA continue de lire.
- Pour une voiture sans VIN, le modèle que vous avez choisi dans Caruspex vaut aussi pour l'IA.
- La barre de titre montre que c'est activé et ce qui est en train d'être lu. **Ce que l'IA a lu** liste les dernières demandes.

## L'autoriser à effacer les défauts

Sans l'argument `--allow-clear` et un dossier, l'IA ne peut rien effacer. Avec eux, Caruspex enregistre d'abord les codes dans ce
dossier. Ensuite, votre programme d'IA affiche une question de Caruspex avec les codes. Seul votre oui à cet endroit compte, et
une seule fois. Lisez d'abord [ce que fait l'effacement](Faults-and-what-to-do.md#clearing-faults).

## Bon à savoir

- Un adaptateur sert un seul programme à la fois. Déconnectez d'abord l'application, ou laissez l'IA lire en parallèle.
- Un adaptateur Wi-Fi à une autre adresse que `192.168.0.10:35000` doit être autorisé avec `--wifi`.
- **Toyota 4Runner de 2003 et 2004 :** ajoutez `--no-can`, voir
  [Protocoles](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Tous les arguments et l'aide en cas de problème se trouvent dans [docs/mcp.md](../mcp.md).
