"""Finds core texts in the Rust crates that have no translation yet.

    py -I tools/i18n_rust.py            list them
    py -I tools/i18n_rust.py --write    append them to translations/source/core_x2.json
    py -I tools/i18n_rust.py --strict   also fail when a text or a translation is missing (CI)
    py -I tools/i18n_rust.py --write --area used-car
                                        own file core_used-car.json with ids c-used-car-N,
                                        translators fill translations/<code>/core_used-car.json

The Rust core writes texts as l("de", "en"), Text::new("de", "en") or
Text { de: "de", en: "en" }. The other 16 languages are looked up by the
English text, so every English text must be in translations/source/core_*.json.
New ones are appended with fresh ids; translators then fill
translations/<code>/core_x2.json for those ids.
"""

from __future__ import annotations

import glob
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STR = r'"((?:[^"\\]|\\.)*)"'
PATTERNS = [
    # rustfmt adds a trailing comma when a call spans several lines.
    re.compile(r"\bl\(\s*" + STR + r"\s*,\s*" + STR + r"\s*,?\s*\)", re.S),
    re.compile(r"Text::new\(\s*" + STR + r"\s*,\s*" + STR + r"\s*,?\s*\)", re.S),
    re.compile(r"\bde:\s*" + STR + r"\s*,\s*en:\s*" + STR, re.S),
    re.compile(r"\bt\(\s*" + STR + r"\s*,\s*" + STR + r"\s*,?\s*\)", re.S),
    # Fault code records of the generated tables: r("P0301", "German", "English", ...).
    re.compile(r"\br\(\s*\"[PCBU][0-3][0-9A-F]{3}\"\s*,\s*" + STR + r"\s*,\s*" + STR + r"\s*,", re.S),
    # Fault numbers of VAG: e(955, "German", "English").
    re.compile(r"\be\(\s*\d+\s*,\s*" + STR + r"\s*,\s*" + STR + r"\s*,?\s*\)", re.S),
    # Small local helpers that take the German and the English text.
    re.compile(r"\b(?:bi|tr|text|txt|both|de_en|bilingual|fail)\(\s*" + STR + r"\s*,\s*" + STR + r"\s*,?\s*\)", re.S),
    # format("German {}", "English {}", &[...]): the values follow the two texts.
    re.compile(r"\bformat\(\s*" + STR + r"\s*,\s*" + STR + r"\s*,", re.S),
]


# Tests at the end of a file: nobody reads their texts.
TEST_MODULE = re.compile(r"^#\[cfg\(test\)\]\nmod \w+ \{\n.*?^\}", re.S | re.M)


def unescape(text: str) -> str:
    # A backslash at the end of a line continues a Rust string literal and
    # drops the line break and the indentation of the next line.
    text = re.sub(r"\\\r?\n\s*", "", text)
    return json.loads('"' + text + '"')


def rust_texts() -> dict[str, str]:
    out: dict[str, str] = {}
    files = glob.glob(os.path.join(ROOT, "crates", "**", "*.rs"), recursive=True)
    files += glob.glob(os.path.join(ROOT, "app", "src-tauri", "src", "**", "*.rs"), recursive=True)
    for path in files:
        if any(f"{os.sep}{part}{os.sep}" in path for part in ("tests", "target", "caruspex-i18n")):
            continue
        text = TEST_MODULE.sub("", open(path, encoding="utf-8").read())
        for pattern in PATTERNS:
            for de, en in pattern.findall(text):
                try:
                    de, en = unescape(de), unescape(en)
                except json.JSONDecodeError:
                    continue
                # "{} V" and the like read the same in every language.
                if re.search(r"[^\W\d_]{2}", en) or (en.strip() and "{}" not in en):
                    out.setdefault(en, de)
    return out


def main() -> int:
    source_dir = os.path.join(ROOT, "translations", "source")
    known: set[str] = set()
    ids: list[int] = []
    for path in sorted(glob.glob(os.path.join(source_dir, "core_*.json"))):
        for item in json.load(open(path, encoding="utf-8")):
            known.add(item["en"])
            if item["id"][1:].isdigit():
                ids.append(int(item["id"][1:]))
    missing = {en: de for en, de in rust_texts().items() if en not in known}
    for en, de in sorted(missing.items()):
        print(f"{de!r} / {en!r}")
    print(f"{len(missing)} texts without translation", file=sys.stderr)
    if "--write" in sys.argv and missing:
        # --area NAME keeps the new texts of one piece of work apart, with
        # ids like "c-name-3", so parallel branches never hand out the same id.
        area = sys.argv[sys.argv.index("--area") + 1] if "--area" in sys.argv else ""
        path = os.path.join(source_dir, f"core_{area}.json" if area else "core_x2.json")
        items = json.load(open(path, encoding="utf-8")) if os.path.exists(path) else []
        next_id = max(ids) + 1
        for en, de in sorted(missing.items()):
            if area:
                items.append({"id": f"c-{area}-{len(items) + 1}", "de": de, "en": en})
            else:
                items.append({"id": f"c{next_id}", "de": de, "en": en})
                next_id += 1
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            json.dump(items, f, ensure_ascii=False, indent=1)
            f.write("\n")
    if "--strict" in sys.argv:
        gaps = missing_translations()
        for line in gaps:
            print(line)
        if missing or gaps:
            print("Translate the new texts (translations/TRANSLATING.md), see --write.", file=sys.stderr)
            return 1
    return 0


def missing_translations() -> list[str]:
    """Ids of translations/source/core_*.json without a text in some language."""
    source_dir = os.path.join(ROOT, "translations", "source")
    ids: set[str] = set()
    for path in glob.glob(os.path.join(source_dir, "core_*.json")):
        ids |= {item["id"] for item in json.load(open(path, encoding="utf-8"))}
    gaps = []
    for lang_dir in sorted(glob.glob(os.path.join(ROOT, "translations", "*", ""))):
        code = os.path.basename(os.path.dirname(lang_dir))
        if code == "source":
            continue
        have: set[str] = set()
        for path in glob.glob(os.path.join(lang_dir, "core_*.json")):
            texts = json.load(open(path, encoding="utf-8"))
            have |= {k for k, v in texts.items() if v}
            # A group number of a failed search and replace ends up as such a character.
            gaps += [f"{code}: {k} contains a control character" for k, v in texts.items()
                     if isinstance(v, str) and re.search(r"[\x00-\x08\x0b-\x1f]", v)]
        # The later languages may lack a text, it shows in English then.
        extra = os.path.exists(os.path.join(lang_dir, "language.json"))
        lost = set() if extra else ids - have
        if lost:
            gaps.append(f"{code}: {len(lost)} core texts without translation")
    return gaps


if __name__ == "__main__":
    sys.exit(main())
