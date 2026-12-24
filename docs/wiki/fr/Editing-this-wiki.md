<!-- en: c79a2a32 -->
# Modifier ce wiki

Ce wiki est généré à partir du dossier [docs/wiki](../wiki) du dépôt. **Ne le modifiez pas dans l'interface web** : la mise à jour suivante écraserait vos changements. Ouvrez plutôt une pull request, ou [dites-moi](Reporting-a-problem.md) ce qui ne va pas.

## Comment une page est écrite

- Le nom du fichier est le titre : `Health-check.md` devient « Health check ». La première ligne le répète comme titre.
- Les liens sont relatifs : `Glossary.md#adapters` pour une page, `../ARCHITECTURE.md` pour un document, `../screenshot-live.png` pour une image.
- Les chiffres qui existent ailleurs ne sont pas saisis à la main. Un marqueur entre doubles accolades les prend à la source, voir `FACTS` dans [tools/wiki.py](../../tools/wiki.py).
- Chaque page figure dans `_Sidebar.md`.
- Décrivez la version publiée, seulement ce qui est vrai, et dites ce qui n'a pas été testé.

## Autres langues

Chaque langue a un dossier avec les mêmes noms de fichiers, par exemple `docs/wiki/de/Health-check.md`. Ses pages ont les mêmes titres dans le même ordre, et leurs liens restent exactement comme dans la page anglaise, ancres comprises. La première ligne contient l'empreinte de la page anglaise qui a été traduite :

```bash
python tools/wiki.py --stamp de/Health-check.md
```

Quand la page anglaise change ensuite, la traduction reçoit une note en haut jusqu'à ce que quelqu'un la mette à jour.

## Vérifier

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

La première commande trouve les liens morts, les pages manquantes et les mauvais noms. La seconde écrit les pages terminées pour y jeter un œil. Après la fusion, le workflow [wiki.yml](../../.github/workflows/wiki.yml) les copie ici.
