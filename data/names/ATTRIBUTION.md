# Chinese, Japanese and Korean names of brands and models

| File | Source | Licence |
|---|---|---|
| `zh.csv`, `ja.csv`, `ko.csv` | [Wikidata](https://www.wikidata.org): labels, other names and the titles of the linked articles, asked for with SPARQL on 2026-12-30. The items stand in every row. | CC0 1.0 |
| `zh_characters.csv` | [Unihan database](https://www.unicode.org/reports/tr38/) of Unicode 17.0.0, `Unihan_Variants.txt`, field `kSimplifiedVariant`, only the characters the Chinese names need | Unicode-3.0, `LICENSE-Unicode-3.0`, Copyright 1991-2026 Unicode, Inc. |
| `zh_skip.csv`, `ja_skip.csv`, `ko_skip.csv` | Own work: names of Wikidata that are wrong here, each with a reason | like Caruspex |

No text of an article was read or copied, only its title as Wikidata holds it.
`tools/gen_names.py` writes the files of the first two rows and says how the names were matched and cleaned.
