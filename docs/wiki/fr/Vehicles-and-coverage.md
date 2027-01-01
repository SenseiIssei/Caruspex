<!-- en: 5168727b -->
# Véhicules et couverture

## La réponse courte

- **Les données moteur et les défauts** marchent sur toute voiture avec OBD-II ou EOBD : aux États-Unis à partir de 1996, en Europe les essence à partir de 2001 et les diesels à partir de 2004.
  Pour les autres pays, voir [Japon, Chine et Corée](#japan-china-and-korea).
- **Tous les calculateurs** dépendent de la marque et de l'année, voir [Calculateurs](Control-units.md#which-way-reaches-what).
- **Les voitures plus anciennes** du groupe VW à partir d'environ 1990 fonctionnent avec un câble KKL.
- **Les motos** à partir d'Euro 5 fonctionnent avec un câble adaptateur pour leur prise, **les camions et les bus** via SAE J1939.
- Les voitures sans prise de diagnostic sont aussi dans le catalogue, et Caruspex dit qu'il n'y a rien à connecter.

La page **Véhicules** en mode Expert vous indique pour chaque modèle quelle prise il possède, où elle se trouve et quelle méthode fonctionne. Elle vérifie aussi un VIN.

<img src="../screenshot-vehicles.png" alt="Catalogue des véhicules" width="800">

## Japon, Chine et Corée

| Construite pour | Diagnostic standard des données moteur et des défauts |
|---|---|
| Japon | Nouveaux modèles depuis octobre 2008, anciens modèles encore en production et véhicules importés depuis septembre 2010. Il s'appelle là-bas J-OBD II et utilise la même prise et les mêmes protocoles. |
| Chine | Obligatoire depuis 2008, pour toutes les voitures à essence vendues depuis le milieu de 2009. |
| Corée | Voitures à essence par étapes à partir de 2005 et toutes à partir de 2007, comme le ministère de l'environnement l'avait prévu en 2004. |

- **Les voitures plus anciennes** peuvent avoir la même prise et pourtant ne pas répondre. Essayer ne coûte rien : la lecture ne change rien dans la voiture.
- **Les voitures construites pour le Japon** ont un numéro de châssis comme `NHP10-1234567` au lieu d'un VIN à 17 caractères. La vérification
  du VIN sur la page **Véhicules** en connaît beaucoup et donne la marque et le modèle. L'année-modèle ne figure pas dans le numéro.
- **Les voitures électriques** ne sont pas obligées de fournir des valeurs standard. Ce qui marche avec elles est décrit sur
  [Batterie et voitures électriques](Battery-and-electric-cars.md).
- **Le contrôle technique officiel** utilise ses propres appareils, au Japon depuis octobre 2024 aussi par cette prise. Caruspex ne le
  remplace pas. Le [bilan de santé](Health-check.md) montre à l'avance si des défauts sont enregistrés. Débranchez votre adaptateur avant le contrôle.
- Pour l'instant, personne n'a signalé d'essai avec une voiture construite pour l'un de ces pays. Votre
  [rapport de test](Tested-cars.md#add-your-car) serait le premier.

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

[docs/coverage.md](../coverage.md) est une liste en anglais pour les mainteneurs, que `tools/coverage.py` écrit tout seul. Elle montre pour quelle part des générations une information existe : modèle d'après le VIN, dimensions, codes moteur, valeurs constructeur, calculateurs, codes constructeur et prise. Les colonnes *pondérées* comptent chaque génération selon sa fréquence sur les routes, une voiture courante pèse donc plus qu'une voiture rare. En dessous se trouve une liste des manques, les plus utiles en premier.

## Il manque quelque chose ou il y a une erreur ?

Dites-le-moi avec un [signalement](Reporting-a-problem.md), ou ajoutez-le vous-même : [Ajouter données et adaptateurs](Adding-data-and-adapters.md).
