<!-- en: dc3e4280 -->
# Ajouter données et adaptateurs

La version courte des modifications les plus fréquentes. La version longue est dans [CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Pas encore de code ? Un [signalement](Reporting-a-problem.md) avec une source aide aussi.

## Un véhicule

1. Ajoutez une ligne dans le fichier correspondant de `data/vehicles/`, une par génération de modèle, avec sa source dans la dernière colonne. Une nouvelle marque va d'abord dans `brands.csv`.
2. Si vous connaissez l'emplacement exact de la prise, ajoutez-le à `data/obd_sockets.csv`.
3. Lancez les générateurs et les tests :

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Un code défaut

1. Les codes génériques sont dans `tools/dtc/generic.py` et `extended.csv`, les codes constructeur dans `brand_codes.csv` et `brands.py`.
2. Indiquez la source. Un code compte comme *confirmé* avec deux sources indépendantes, sinon comme *unique*, et l'application le dit.
3. Lancez `python tools/gen_dtc.py`. Les nouveaux textes ont besoin de toutes les langues, voir [Traductions](Translations.md).

## Un calculateur

Ajoutez une ligne dans le fichier de la marque dans `data/ecus/` avec l'adresse, les noms en allemand et en anglais et la source. Lancez `python tools/gen_ecus.py`. Si interroger le calculateur peut déclencher l'alarme de la voiture, indiquez-le dans la colonne `alarm`.

## Valeurs constructeur

Un fichier CSV dans `data/pids/` au format de l'application Torque, avec quelques colonnes en plus. Chaque valeur indique sa source. Lancez `python tools/gen_pids.py`, puis essayez le pack sur un enregistrement :

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Les valeurs de `data/obdb/` et `data/opendbc/` viennent d'autres projets. Corrigez-les là-bas.

## Un adaptateur

1. Une nouvelle voie vers un ELM327 implémente `Transport` dans `caruspex-link`. Un câble ligne K implémente `ByteStream`. Une interface réseau ou CAN va dans `caruspex-net` et aboutit à quelque chose qui répond comme un ELM327.
2. Testez-le avec une imitation de l'appareil.
3. Ajoutez une tâche dans le worker, une commande et le choix sur la page Connecter.
4. Documentez-le sur le site et dans ce wiki, et ajoutez-le au formulaire de rapport d'essai.

## Une voiture testée

Une entrée dans `data/tested.json` avec le numéro du rapport public. Lancez ensuite `python tools/readme_languages.py`.
