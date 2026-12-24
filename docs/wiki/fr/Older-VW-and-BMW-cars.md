<!-- en: 9d8f9f58 -->
# Anciennes VW et BMW

Ces pages sont pour les voitures plus anciennes que le diagnostic CAN. Elles se trouvent en mode Expert sous **Voitures anciennes (K-Line)** et utilisent un câble avec une puce série au lieu d'un ELM327. Elles fonctionnent sur un ordinateur, pas sur un téléphone.

## VW, Audi, Seat et Skoda avec un câble KKL

Un câble KKL (VAG 409.1) atteint tous les calculateurs des voitures d'environ 1990 à 2004. Caruspex parle KWP1281 et KWP2000 et découvre tout seul lequel le calculateur utilise.

| Page | Ce qu'elle fait |
|---|---|
| Premier test sur la voiture | vérifie le câble et la voiture étape par étape, ne fait que lire, le meilleur point de départ |
| Calculateurs via KKL | recherche, défauts, blocs de valeurs |
| Boîtier papillon | réglage de base du papillon |
| Adaptation et tests des sorties | lit les canaux d'adaptation, lance le test des sorties |

### Préparer le câble

1. Prenez si possible un câble avec une vraie puce FTDI. Les clones les moins chers perdent des octets.
2. Sous Windows, réglez le **temps de latence** du port sur 1 ms : Gestionnaire de périphériques, Ports, votre câble, Paramètres du port, Avancé.
3. Branchez-le directement sur l'ordinateur, sans concentrateur USB, et fermez les autres logiciels de diagnostic.
4. Testez-le sans la voiture : `caruspex_cli kklcheck --port COM3`

### Ce qui est limité, et pourquoi

- **Réglage de base** du papillon : seulement en KWP1281, seulement pour le moteur, seulement les blocs 060 et 098. En KWP2000 et TP 2.0, il est fermé, parce qu'aucune méthode sûre n'est documentée. Ne l'utilisez pas avec ces protocoles dans les versions antérieures à la 0.32.
- **Test des sorties** : seulement pour le moteur (01), la climatisation (08) et l'électronique centrale (09). Il actionne de vraies pièces, il reste donc fermé pour l'airbag, les freins, la direction et tout le reste.
- **Les canaux d'adaptation** sont en lecture seule. Une mauvaise valeur dans le mauvais canal peut immobiliser une voiture.

Tout ce qui met une pièce en mouvement demande d'abord. Garez la voiture, moteur coupé, les mains hors du compartiment moteur.

## BMW série E via la ligne K

Avec un **câble K+DCAN** en position ligne K, la page **BMW via K-Line** interroge les calculateurs des E36 à E90, jusqu'à mars 2007 environ, en DS2, KWP2000 et BMW-FAST. Une recherche prend environ une demi-minute.

- Les calculateurs sont affichés avec leur identification et leurs défauts. BMW ne publie aucun texte pour ces codes, la plupart ne sont donc que des numéros.
- L'effacement est possible après une question. Le codage, l'adaptation et les tests des sorties n'existent pas ici.
- La position D-CAN du câble n'est pas prise en charge.

> Cette partie n'a été testée jusqu'ici qu'avec des voitures simulées, pas sur une vraie BMW. Un [rapport](Reporting-a-problem.md) aide.

Pour les BMW et Mini à partir de la série F, utilisez un câble ENET ou un ELM327, voir [Calculateurs](Control-units.md).

Plus d'informations sur les câbles : [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
