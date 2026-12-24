<!-- en: f85ff12c -->
# Glossaire

L'application a aussi un glossaire, sous **Savoir**.

## Défauts

| Terme | Signification |
|---|---|
| DTC | *Diagnostic trouble code* : un code défaut tel que P0301. La première lettre indique le domaine : P chaîne de traction, C châssis, B carrosserie, U réseau. |
| Défaut en attente | Vu une fois et pas encore confirmé. Le voyant est encore éteint. |
| Défaut permanent | Ne peut pas être effacé à la main. La voiture le retire quand son propre test a de nouveau réussi. |
| MIL | *Malfunction indicator lamp* : le voyant moteur. |
| Données figées (freeze frame) | Les valeurs au moment où un défaut est apparu. |
| Moniteurs de disponibilité | Les autotests des éléments antipollution. Après un effacement, ils recommencent et il faut rouler un peu. |
| Cycle de conduite | Un trajet pendant lequel la voiture peut terminer ses autotests. |
| Mode 06 | Les résultats des tests de composants de la voiture elle-même, avec leurs limites. |
| Ratés d'allumage | Le mélange d'un cylindre n'a pas brûlé. Un voyant moteur clignotant le signale, car cela peut détruire le catalyseur. |

## Valeurs

| Terme | Signification |
|---|---|
| PID | *Parameter ID* : le numéro d'une valeur en direct, par exemple 0C pour le régime moteur. |
| STFT, LTFT | *Fuel trim* (correction de carburant) à court et à long terme : de combien le moteur corrige le mélange, en pourcentage. |
| Lambda | Le rapport entre l'air et le carburant. 1 est l'idéal pour un moteur à essence. |
| SOC | *State of charge* : la charge d'une batterie. |
| SOH | *State of health* : ce qu'il reste de la capacité d'origine de la batterie, selon l'estimation de la voiture. |

## Voiture et réseau

| Terme | Signification |
|---|---|
| ECU | *Electronic control unit* : un calculateur, l'un des nombreux petits ordinateurs d'une voiture. |
| VIN | *Vehicle identification number*, le numéro d'identification du véhicule, 17 caractères. |
| OBD-II, EOBD | La norme de diagnostic que toute voiture récente doit respecter, et sa version européenne. |
| CAN | Le réseau qui relie les calculateurs. |
| CAN FD | Un CAN plus rapide avec des messages plus longs. |
| Ligne K | Un fil unique et lent pour le diagnostic des voitures anciennes. |
| Passerelle | Le calculateur placé entre la prise de diagnostic et les autres réseaux. |
| UDS | *Unified Diagnostic Services* : le langage des calculateurs modernes. |
| KWP1281, KWP2000 | Des langages de diagnostic plus anciens, surtout du groupe VW. |
| J1939 | La norme de réseau des camions et des bus. |
| DoIP | Le diagnostic par câble réseau. |

## Adaptateurs

| Terme | Signification |
|---|---|
| ELM327 | La puce, ou ses nombreuses copies, de la plupart des adaptateurs bon marché. |
| STN | La puce des adaptateurs OBDLink, qui comprend plus de choses qu'un ELM327. |
| Câble KKL | Un câble USB avec une liaison directe à la ligne K, aussi appelé VAG 409.1. |
| Câble ENET | Un câble réseau pour BMW et Mini. |
| J2534, PassThru | Une norme pour les pilotes des interfaces professionnelles sous Windows. |
| Bluetooth LE | *Low Energy* : le Bluetooth plus récent, sans appairage, et le seul qu'un iPhone ouvre à toutes les applications. |

## Atelier

| Terme | Signification |
|---|---|
| Réglage de base | Le calculateur apprend les butées d'une pièce, par exemple du papillon. |
| Adaptation | Une valeur de correction mémorisée dans un calculateur. Cette version de Caruspex ne fait que la lire. |
| Test des sorties | Le calculateur actionne ses éléments l'un après l'autre, pour que vous puissiez les entendre ou les voir. |
| Codage, reprogrammation | Modifier la configuration ou le programme d'un calculateur. Cette version ne sait pas coder, et Caruspex ne reprogramme jamais. |
