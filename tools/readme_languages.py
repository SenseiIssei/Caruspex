"""Keeps the parts that every README shares the same.

    py -I tools/readme_languages.py           update every README that exists
    py -I tools/readme_languages.py --check   only check (CI)

1. The language bar between <!-- languages --> and <!-- /languages --> right
   below the title; the current language is bold, the others are links.
2. The link to the documentation website (docs/site, GitHub Pages) in the
   reader's language, and below it the links to Caruspex Web and the fault
   code database, between <!-- docs --> and <!-- /docs --> below the bar.
3. The honest list of what has been tested, between <!-- tested --> and
   <!-- /tested -->, put right before the download section the first time.
   The table comes from data/tested.json (tools/tested.py).
4. The pointer to CONTRIBUTING.md in the reader's language, between
   <!-- contrib --> and <!-- /contrib --> below the documentation link.
5. What others can help with (test reports, recordings, free sources,
   translations), between <!-- help --> and <!-- /help -->, right after the
   list of what has been tested. Below it a picture of the public sponsors,
   which every build of the website draws again (docs/site/sponsors.py).
6. Safety and liability, trademarks, licence and data credits at the end,
   between <!-- legal --> and <!-- /legal -->. The first time it replaces
   everything from the heading `legal_from` (the old disclaimer or licence
   section) to the end of the file.

7. The three steps for a new visitor (adapter, download, connect), between
   <!-- start --> and <!-- /start --> below the first picture. The front page
   of the website shows the same text (docs/site/build.py).

8. Where to write with a question or a problem, between <!-- ask --> and
   <!-- /ask --> below the pointer to CONTRIBUTING.md.

9. Everybody who took part, between <!-- people --> and <!-- /people -->
   above the legal part. The names are here (CONTRIBUTORS, REPORTERS) and not
   taken from GitHub: it counts a commit for the account that owns the mail
   address in it, which is not always the person who did the work.

The texts of 2 to 9 are in tools/readme_blocks.json, one entry per language.
The English README.md is the reference, the other files are translations of it.
When a localized entry is missing, the generator falls back to the matching
English entry instead of omitting or failing the README section.
"""

from __future__ import annotations

import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tested  # noqa: E402  (the table of the cars, data/tested.json)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Same order and names as the language list of the app.
LANGUAGES = [
    ("en", "English"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("fr", "Français"),
    ("pt", "Português"),
    ("it", "Italiano"),
    ("nl", "Nederlands"),
    ("pl", "Polski"),
    ("cs", "Čeština"),
    ("ru", "Русский"),
    ("uk", "Українська"),
    ("tr", "Türkçe"),
    ("ar", "العربية"),
    ("zh", "中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("hi", "हिन्दी"),
    ("id", "Bahasa Indonesia"),
]
BAR = re.compile(r"<!-- languages -->.*?<!-- /languages -->\n?", re.S)
SITE_URL = "https://senseiissei.github.io/Caruspex/{code}"
DOCS_URL = SITE_URL + "/index.html"
FORM_URL = "https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml"
# Empty as long as nobody sponsors.
SPONSORS = "[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)"
# GitHub names in the order of their first commit.
CONTRIBUTORS = ["SenseiIssei", "lkusinski", "davidelang", "a0548499477", "iceyy-y", "mhdwasi", "matt2005", "peter9811", "MauroKinjuk", "janokary", "pgibertini"]
# Whose report led to a fix, in the order of the issues.
REPORTERS = ["harrifi", "FranzBranntvino", "rb9b45n62s-spec", "San0M", "tolgakurtuluss", "xiaolong100", "Frosty-Teh-Snowman", "pgibertini"]
# Caruspex Web and the fault code database (docs/site/dtc_build.py), in the reader's language.
WEB_URL = "https://senseiissei.github.io/Caruspex/web/index.html?lang={code}"
DTC_URL = "https://senseiissei.github.io/Caruspex/{code}/dtc/index.html"


def set_block(text: str, name: str, body: str, after: str = "", before: str = "") -> str:
    """Replaces the block, or puts it the first time right after the line
    `after` (with a blank line) or right before the line `before`."""
    pattern = re.compile(rf"<!-- {name} -->.*?<!-- /{name} -->\n", re.S)
    new = f"<!-- {name} -->\n{body.strip()}\n<!-- /{name} -->\n"
    if pattern.search(text):
        return pattern.sub(lambda _m: new, text, count=1)
    if after:
        at = text.find(after + "\n")
        if at >= 0:
            end = at + len(after) + 1
            return text[:end] + "\n" + new + text[end:]
    else:
        at = text.find("\n" + before + "\n")
        if at >= 0:
            return text[: at + 1] + new + "\n" + text[at + 1 :]
    raise SystemExit(f"cannot place the {name} block: line '{after or before}' not found")


def set_tail(text: str, name: str, body: str, start: str) -> str:
    """Replaces the block, or the first time everything from the line
    `start` to the end of the file."""
    pattern = re.compile(rf"<!-- {name} -->.*?<!-- /{name} -->\n", re.S)
    new = f"<!-- {name} -->\n{body.strip()}\n<!-- /{name} -->\n"
    if pattern.search(text):
        return pattern.sub(lambda _m: new, text, count=1)
    at = text.find("\n" + start + "\n")
    if at < 0:
        raise SystemExit(f"cannot place the {name} block: line '{start}' not found")
    return text[: at + 1] + new


def file_of(code: str) -> str:
    return "README.md" if code == "en" else f"README.{code}.md"


def bar_for(current: str) -> str:
    present = [(c, n) for c, n in LANGUAGES if os.path.exists(os.path.join(ROOT, file_of(c)))]
    parts = [f"**{n}**" if c == current else f"[{n}]({file_of(c)})" for c, n in present]
    return "<!-- languages -->\n" + " · ".join(parts) + "\n<!-- /languages -->\n"


def tested_text(texts: dict) -> str:
    """The section "Tested with" of one language, also for the website."""
    return texts["tested"].replace("{table}", tested.table(texts["tested_words"])).replace("{form}", FORM_URL)


def people_text(text: str) -> str:
    faces = "\n".join(
        f'<a href="https://github.com/{n}"><img src="https://github.com/{n}.png?size=96" width="48" height="48" alt="{n}" title="{n}"></a>'
        for n in CONTRIBUTORS
    )
    names = " · ".join(f"[{n}](https://github.com/{n})" for n in CONTRIBUTORS)
    reports = ", ".join(f"[{n}](https://github.com/{n})" for n in REPORTERS)
    return text.replace("{code}", faces + "\n\n" + names).replace("{reports}", reports)


def merge_fallback(reference: dict, translated: dict) -> dict:
    """Use each available translation and fall back to the English block."""
    result = dict(reference)
    for key, value in translated.items():
        if isinstance(value, dict) and isinstance(result.get(key), dict):
            result[key] = merge_fallback(result[key], value)
        else:
            result[key] = value
    return result


def missing_paths(reference: dict, translated: dict, prefix: str = "") -> list[str]:
    """List missing nested translation keys without descending into values."""
    missing = []
    for key, value in reference.items():
        path = f"{prefix}.{key}" if prefix else key
        if key not in translated:
            missing.append(path)
        elif isinstance(value, dict) and isinstance(translated[key], dict):
            missing.extend(missing_paths(value, translated[key], path))
    return missing


def main() -> int:
    check = "--check" in sys.argv
    blocks = json.load(open(os.path.join(ROOT, "tools", "readme_blocks.json"), encoding="utf-8"))
    stale = []
    fallbacks = []
    for code, _ in LANGUAGES:
        path = os.path.join(ROOT, file_of(code))
        if not os.path.exists(path):
            continue
        text = open(path, encoding="utf-8").read()
        bar = bar_for(code)
        if BAR.search(text):
            new = BAR.sub(lambda _m: bar, text, count=1)
        else:
            # Right below the first heading.
            first, _, rest = text.partition("\n")
            new = first + "\n\n" + bar + rest
        missing = missing_paths(blocks["en"], blocks.get(code, {}))
        if missing:
            fallbacks.append(f"{code}: " + ", ".join(missing))
        texts = merge_fallback(blocks["en"], blocks.get(code, {}))
        if chr(0x2014) in str(texts) or chr(0x2013) in str(texts):
            raise SystemExit(f"tools/readme_blocks.json ({code}) contains a long dash")
        start = texts["start"].replace("{site}", SITE_URL.format(code=code))
        new = set_block(new, "start", start, before="<!-- docs -->")
        docs = (
            texts["docs"]
            .replace("{docs}", DOCS_URL.format(code=code))
            .replace("{web}", WEB_URL.format(code=code))
            .replace("{dtc}", DTC_URL.format(code=code))
        )
        new = set_block(new, "docs", docs, after="<!-- /languages -->")
        new = set_block(new, "contrib", texts["contrib"], after="<!-- /docs -->")
        new = set_block(new, "tested", tested_text(texts), before=texts["before"])
        # What others can help with, right after the honest test list.
        help_text = texts["help"].replace("{form}", FORM_URL) + "\n\n" + SPONSORS
        new = set_block(new, "help", help_text, before=texts["before"])
        # Where to write with a question, near the top.
        new = set_block(new, "ask", texts["ask"], after="<!-- /contrib -->")
        new = set_block(new, "people", people_text(texts["people"]), before="<!-- legal -->")
        new = set_tail(new, "legal", texts["legal"], texts["legal_from"])
        if new != text:
            stale.append(file_of(code))
            if not check:
                open(path, "w", encoding="utf-8", newline="\n").write(new)
    if check and stale:
        print("Language bar out of date in: " + ", ".join(stale) + ". Run tools/readme_languages.py.")
        return 1
    if fallbacks:
        print("English fallback used in: " + "; ".join(fallbacks))
    print(f"checked {len(LANGUAGES)} file(s)" if check else f"updated {len(stale)} file(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
