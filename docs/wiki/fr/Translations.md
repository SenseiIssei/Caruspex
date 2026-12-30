<!-- en: 0da638ac -->
# Traductions

Caruspex parle 20 langues : arabe, hébreu, chinois (simplifié et traditionnel), tchèque, néerlandais, anglais, français, allemand, hindi, indonésien, italien, japonais, coréen, polonais, portugais, russe, espagnol, turc et ukrainien. Si un texte sonne faux dans la vôtre, dites-le-moi. Pas besoin d'être développeur.

## Corriger un texte

1. Trouvez-le dans `translations/<code>/`. L'original anglais avec le même identifiant est dans `translations/source/`.
2. Les textes plus récents de l'interface sont dans `app/src/i18n/new-texts/`, toutes les langues d'un texte ensemble.
3. Changez seulement le texte, pas l'identifiant, et ouvrez une pull request. Ou [ouvrez une issue](Reporting-a-problem.md) avec l'ancien texte et le meilleur.

Le chinois traditionnel n'a pas de dossier : il est créé à la compilation à partir des textes simplifiés, avec les paires de mots de `translations/zh-Hant.txt`. Si un mot est faux, corrigez la paire à cet endroit.

## Règles

- Conservez les marqueurs tels que `%1` et `%n`, les sauts de ligne, les codes défaut et les noms tels que OBD, ELM327 ou UDS.
- Utilisez les mots qu'emploierait un mécanicien de votre pays, simples et aimables.
- Pas de tirets longs. Utilisez une virgule, deux-points ou un trait d'union simple.

Le guide complet est [TRANSLATING.md](../../translations/TRANSLATING.md).

## Pour les développeurs

L'allemand et l'anglais sont écrits dans le code, `l("German", "English")` en Rust. Le texte anglais est la clé : le modifier fait perdre ses traductions.

```bash
python tools/i18n_rust.py              # quels textes manquent
python tools/i18n_rust.py --strict     # échoue tant qu'il en manque un dans une langue
```

## Site web et wiki

Le site est dans `docs/site/content/<code>/`, ce wiki dans `docs/wiki/<code>/`, voir [Modifier ce wiki](Editing-this-wiki.md). Une nouvelle langue touche de nombreux endroits, ouvrez donc d'abord une issue.
