<!-- en: bbd42c89 -->
# Données et générateurs

Le savoir de Caruspex se trouve dans des fichiers texte. Des scripts Python les transforment en tables Rust, intégrées au programme. **Ne modifiez jamais un fichier dans un dossier `generated`** : changez sa source et lancez le générateur. La CI compare les deux.

| Données | Source | Générateur |
|---|---|---|
| Codes défaut, causes, vérifications | `tools/dtc/` | `tools/gen_dtc.py` |
| Véhicules, emplacements de la prise | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Adresses des calculateurs | `data/ecus/` | `tools/gen_ecus.py` |
| Packs de valeurs constructeur | `data/pids/` | `tools/gen_pids.py` |
| Valeurs d'OBDb et d'opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Codes moteur | `data/engines/` | `tools/gen_engines.py` |
| Codes constructeur du VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Dimensions | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Noms chinois, japonais et coréens des voitures | `data/names/` | `tools/gen_names.py` |
| Formes de carrosserie pour la vue 3D | `data/shapes/` | `tools/gen_shapes.py` |
| Rappels | les autorités | `tools/gen_recalls.py` |
| Voitures testées | `data/tested.json` | `tools/readme_languages.py` |

Les colonnes de chaque fichier sont expliquées en tête de son générateur.

## Règles pour les données

- **Chaque ligne a besoin d'une source**, et la source doit être libre : domaine public, CC0, CC BY, CC BY-SA ou une licence permissive.
- Rien qui vienne de logiciels constructeur, de bases payantes, de normes payantes, de forums, de documents divulgués ou de projets GPL.
- Reprenez le fait, pas la formulation. Les textes sont propres à Caruspex.
- Les données sous CC BY-SA restent dans un dossier à part avec leur licence.
- Une formule fausse est pire que pas de formule. Si la source n'est pas sûre, laissez la valeur de côté.

Toutes les sources qui ont été examinées, y compris les inutilisables, sont dans [docs/code-sources.md](../code-sources.md).

## Réseau

Les générateurs fonctionnent hors ligne. Seuls ceux avec `--fetch` téléchargent depuis leur source, dans le dossier `.cache`. Une fois par mois, un workflow cherche des nouveautés aux sources et ouvre une issue.
