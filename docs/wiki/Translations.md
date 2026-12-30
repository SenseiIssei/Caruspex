# Translations

Caruspex speaks 20 languages: Arabic, Hebrew, Chinese (simplified and traditional), Czech, Dutch, English, French, German, Hindi, Indonesian, Italian, Japanese,
Korean, Polish, Portuguese, Russian, Spanish, Turkish and Ukrainian. If a text sounds wrong in yours, please tell me. You do
not have to be a developer.

## Correcting a text

1. Find it in `translations/<code>/`. The English original with the same id is in `translations/source/`.
2. Newer texts of the interface are in `app/src/i18n/new-texts/`, all languages of a text together.
3. Change only the text, not the id, and open a pull request. Or [open an issue](Reporting-a-problem.md) with the old and the
   better text.

Traditional Chinese has no folder: the build makes it from the simplified texts with the word pairs in
`translations/zh-Hant.txt`. If a word is wrong there, correct the pair.

## Rules

- Keep placeholders such as `%1` and `%n`, line breaks, fault codes and names such as OBD, ELM327 or UDS.
- Use the words a mechanic in your country would use, plain and friendly.
- No long dashes. Use a comma, a colon or a plain hyphen.

The whole guide is [TRANSLATING.md](../../translations/TRANSLATING.md).

## For developers

German and English are written in the code, `l("German", "English")` in Rust. The English text is the key, so changing it drops
its translations.

```bash
python tools/i18n_rust.py              # which texts are missing
python tools/i18n_rust.py --strict     # fails while a language lacks one
```

## Website and wiki

The website is in `docs/site/content/<code>/`, this wiki in `docs/wiki/<code>/`, see
[Editing this wiki](Editing-this-wiki.md). A new language touches many places, so please open an issue first.
