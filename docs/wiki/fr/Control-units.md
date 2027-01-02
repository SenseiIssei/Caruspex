<!-- en: 8d2e8137 -->
# Calculateurs

Une voiture a beaucoup de petits ordinateurs. Un lecteur simple n'interroge que le moteur. La page **Tous les calculateurs** (mode Expert) interroge tous ceux qu'elle peut atteindre : ABS, airbag, combiné d'instruments, climatisation et d'autres.

<img src="../screenshot-ecus.png" alt="Liste des calculateurs avec leurs défauts" width="800">

## Une recherche

1. Connectez-vous avec le contact mis et ouvrez **Tous les calculateurs**.
2. Lancez la recherche. Elle ne fait que lire.
3. Chaque calculateur affiche son nom, sa référence, sa version logicielle et ses défauts avec le type de panne, par exemple un court-circuit.

Caruspex prend la liste d'adresses de la marque détectée. Vous pouvez aussi chercher sur toutes les adresses habituelles, ce qui est plus long. Chaque recherche complète est conservée dans le [garage](Garage-and-backup.md) et comparée à la précédente.

## Bon à savoir

- **Un calculateur qui ne répond pas** n'est peut-être tout simplement pas monté, ou bien il est en veille. Certains calculateurs restent muets environ cinq
  secondes après une question adressée à tous les calculateurs. S'il en manque un qui devrait être là, Caruspex attend et l'interroge encore une fois.
- **Temps de réponse et silence** : quand un calculateur n'a répondu qu'après avoir été interrogé une nouvelle fois, ses détails
  peuvent indiquer combien de temps il est resté muet et à quelle vitesse il répond, temps de l'adaptateur compris. Ce silence
  n'est pas un défaut.
- **Un calculateur qui refuse** est affiché comme « illisible », jamais comme « aucun défaut ». Le résultat nomme les calculateurs qui n'ont pas pu être lus.
- **Quand la connexion se coupe** pendant une analyse, les calculateurs suivants sont affichés comme « non interrogés », et non comme « non montés ».
- Sur les **voitures sans CAN**, un ELM327 n'atteint souvent que le moteur. Les défauts moteur, les valeurs en direct et l'état de préparation y fonctionnent quand même.
- **Alarme** : quelques voitures peuvent déclencher leur alarme quand on interroge un certain calculateur. Caruspex le laisse de côté et le signale. Il n'est interrogé que si vous appuyez sur **Interroger quand même**.
- **Réseaux supplémentaires** : avec un adaptateur OBDLink adapté, les calculateurs de carrosserie de Ford (MS-CAN) et General Motors (SW-CAN) peuvent aussi être interrogés.
- **L'effacement** se fait calculateur par calculateur et seulement pour ceux que la dernière recherche a trouvés. Caruspex demande d'abord.

## Quelle méthode atteint quoi

| Voiture | Méthode |
|---|---|
| la plupart des voitures à partir de 2008 environ | ELM327 ou OBDLink sur CAN (UDS) |
| VW, Audi, Seat, Skoda, environ 2004 à 2012 | VW TP 2.0 via un adaptateur ou une interface CAN |
| VW, Audi, Seat, Skoda, environ 1990 à 2004 | OBDLink, câble KKL, voir [Anciennes VW et BMW](Older-VW-and-BMW-cars.md) |
| BMW et Mini à partir de la série F | câble ENET ou ELM327 |
| voitures avec DoIP, à partir de 2016 environ | câble réseau ; les listes d'adresses sont encore courtes |
| camions et bus | SAE J1939 |

{{units}} calculateurs répartis en {{unit-families}} familles de marques sont connus par leur nom et leur adresse. Certaines voitures récentes ne laissent passer par leur passerelle que les outils du constructeur. Caruspex n'essaie pas de contourner cela.
