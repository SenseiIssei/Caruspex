# Editing this wiki

This wiki is made from the folder [docs/wiki](../wiki) of the repository. **Do not edit it in the web interface**: the next
update would overwrite it. Open a pull request instead, or [tell me](Reporting-a-problem.md) what is wrong.

## How a page is written

- The file name is the title: `Health-check.md` becomes "Health check". The first line repeats it as a heading.
- Links are relative: `Glossary.md#adapters` for a page, `../ARCHITECTURE.md` for a document, `../screenshot-live.png` for a
  picture.
- Numbers that exist elsewhere are not typed in. A placeholder in double curly braces takes them from the source, see `FACTS`
  in [tools/wiki.py](../../tools/wiki.py).
- Every page stands in `_Sidebar.md`.
- Describe the published version, only what is true, and say what was not tested.

## Other languages

Each language has a folder with the same file names, for example `docs/wiki/de/Health-check.md`. Its pages have the same
headings in the same order, and their links stay exactly as in the English page, anchors included. The first line holds the
fingerprint of the English page that was translated:

```bash
python tools/wiki.py --stamp de/Health-check.md
```

When the English page changes later, the translation gets a note at the top until somebody updates it.

## Checking

```bash
python tools/wiki.py --check
python tools/wiki.py --out target/wiki
```

The first command finds dead links, missing pages and wrong names. The second writes the finished pages for a look. After the
merge, the workflow [wiki.yml](../../.github/workflows/wiki.yml) copies them here.
