<!-- en: 54cb7eb3 -->
# Protocoles

Vous n'avez pas besoin de cette page pour utiliser Caruspex : il trouve le protocole tout seul. Elle est pour les curieux et pour les cas difficiles.

| Protocole | Utilisé par | Comment Caruspex le parle |
|---|---|---|
| OBD-II sur CAN (ISO 15765-4) | presque toutes les voitures à partir de 2008 | n'importe quel adaptateur |
| ISO 9141-2, ISO 14230-4 (ligne K) | beaucoup de voitures européennes et asiatiques d'avant 2008 | ELM327, OBDLink |
| SAE J1850 PWM et VPW | anciennes Ford et GM | ELM327, OBDLink |
| UDS (ISO 14229) | calculateurs des voitures modernes | toute méthode CAN, ENET, DoIP |
| KWP1281 | groupe VW, environ 1990 à 2004 | câble KKL |
| KWP2000 (ISO 14230) | groupe VW et d'autres, environ 2000 à 2008 | câble KKL |
| VW TP 2.0 | groupe VW sur CAN, environ 2004 à 2012 | ELM327, OBDLink, interface CAN |
| DS2, BMW-FAST | BMW série E | câble K+DCAN en position ligne K |
| HSFZ | BMW et Mini à partir de la série F | câble ENET |
| DoIP (ISO 13400) | beaucoup de voitures à partir de 2016 environ | câble réseau |
| SAE J1939 | camions et bus | ELM327 avec ce protocole, interface CAN |

## Pourquoi certains sont lents

La ligne K transmet environ 10 000 bits par seconde, le CAN 500 000. Le KWP1281 attend même une réponse à chaque octet. C'est la voiture, pas l'adaptateur.

## Une voiture qu'il ne faut pas interroger sur CAN

Sur un Toyota 4Runner de 2003 ou 2004, même une simple tentative sur CAN peut perturber le contrôle de stabilité. Dans l'application, choisissez d'abord la voiture sur la page **Connecter**, Caruspex laisse alors le CAN de côté. En ligne de commande, utilisez toujours `--no-can` pour elle.

La façon dont les protocoles sont construits dans le code est décrite dans [Architecture](Architecture.md).
