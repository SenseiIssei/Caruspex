<!-- en: 13f59ccb -->
# Véhicules et couverture

## La réponse courte

- **Les données moteur et les défauts** marchent sur toute voiture avec OBD-II ou EOBD : aux États-Unis à partir de 1996, en Europe les essence à partir de 2001 et les diesels à partir de 2004.
- **Tous les calculateurs** dépendent de la marque et de l'année, voir [Calculateurs](Control-units.md#which-way-reaches-what).
- **Les voitures plus anciennes** du groupe VW à partir d'environ 1990 fonctionnent avec un câble KKL.
- **Les motos** à partir d'Euro 5 fonctionnent avec un câble adaptateur pour leur prise, **les camions et les bus** via SAE J1939.
- Les voitures sans prise de diagnostic sont aussi dans le catalogue, et Caruspex dit qu'il n'y a rien à connecter.

La page **Véhicules** en mode Expert vous indique pour chaque modèle quelle prise il possède, où elle se trouve et quelle méthode fonctionne. Elle vérifie aussi un VIN.

<img src="../screenshot-vehicles.png" alt="Catalogue des véhicules" width="800">

## En chiffres

| Quoi | Combien |
|---|---:|
| Marques | {{brands}} |
| Générations de modèles | {{generations}} |
| Générations avec l'emplacement exact de la prise | {{sockets}} |
| Calculateurs connus par leur nom | {{units}} |
| Familles de marques de ces calculateurs | {{unit-families}} |

Les chiffres sont comptés à partir du code source actuel : ils peuvent donc être un peu en avance sur la dernière version publiée.

## Être au catalogue ne veut pas dire avoir été testé

| Niveau | Ce que cela signifie |
|---|---|
| Au catalogue | Caruspex connaît le modèle, sa prise et son protocole. |
| Données disponibles | Il existe pour lui des adresses de calculateurs, des codes constructeur ou des valeurs constructeur, issus de sources libres. |
| Testé | Quelqu'un a essayé Caruspex sur cette voiture et l'a signalé, voir [Voitures testées](Tested-cars.md). |

Une grande partie des données vient des États-Unis. Un constructeur peut utiliser un code différemment sur une voiture destinée à un autre marché.

## Lire la liste de couverture

[docs/coverage.md](../coverage.md) est une liste en allemand pour les mainteneurs, que `tools/coverage.py` écrit tout seul. Elle montre pour quelle part des générations une information existe : modèle d'après le VIN, dimensions, codes moteur, valeurs constructeur, calculateurs, codes constructeur et prise. Les colonnes *pondérées* comptent chaque génération selon sa fréquence sur les routes, une voiture courante pèse donc plus qu'une voiture rare. En dessous se trouve une liste des manques, les plus utiles en premier.

## Il manque quelque chose ou il y a une erreur ?

Dites-le-moi avec un [signalement](Reporting-a-problem.md), ou ajoutez-le vous-même : [Ajouter données et adaptateurs](Adding-data-and-adapters.md).
