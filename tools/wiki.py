"""Builds and checks the GitHub wiki, whose source is docs/wiki.

    py -I tools/wiki.py --check            only check (CI)
    py -I tools/wiki.py --out DIR          check, then write the finished pages to DIR
    py -I tools/wiki.py --stamp de fr/FAQ.md
                                           note that these translations (a language or
                                           single pages) match the English page of today

.github/workflows/wiki.yml copies the finished pages to the wiki whenever
their source changes on main. Edit them in docs/wiki, never in the wiki itself:
the next run would overwrite it.

How a page is written:

- The file name is the title: Fault-memory.md becomes "Fault memory". GitHub
  shows the title above the page, so the "# Fault memory" that every English
  page starts with (for reading it in the repository) is taken out again.
- Links are relative, as in any other document of the repository: another page
  is `Glossary.md#adapters`, a document `../ARCHITECTURE.md`, a picture
  `../screenshot-live.png`. They become full addresses here, because the wiki
  is a repository of its own.
- Numbers, the version and tables that exist elsewhere are not typed in. They
  come from the source: `{{version}}`, `{{brands}}` and so on, see FACTS.

Translations are in docs/wiki/<code>/ under the English file name. They have
the same headings in the same order and keep every link exactly as the English
page has it, anchors included; the way to the page of the same language is
found here. In the wiki they are called "Glossary-de", because all names there
share one list. The first line is the fingerprint of the English page they
were made from. When that page changes, the translation says at its top that
it is older, until somebody updates it. _words.json holds what the menu needs.

Checked: file names, titles, every link inside the wiki, into the repository
and to the documentation website (with the heading it points to), that
_Sidebar.md lists every page, that a translation has every heading, link,
table row and code block of the English page, and the characters the texts do
without. Pages that are missing in a language or older than the English one
are only listed; until they are there, links lead to the English page.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
import unicodedata
from collections import Counter
from collections.abc import Callable, Iterator
from functools import cache
from urllib.parse import unquote

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))

import tested  # noqa: E402
from readme_languages import LANGUAGES  # noqa: E402

WIKI = os.path.join(ROOT, "docs", "wiki")
REPO = "https://github.com/SenseiIssei/Caruspex"
RAW = "https://raw.githubusercontent.com/SenseiIssei/Caruspex/main"
SITE = "https://senseiissei.github.io/Caruspex/"
SPECIAL = ("_Sidebar.md", "_Footer.md")
PICTURES = (".png", ".jpg", ".svg", ".gif")
CODES = tuple(code for code, _ in LANGUAGES)
OUTDATED = "This translation is older than the English page."

FENCE = re.compile(r"^\s*(```|~~~)")
CODE = re.compile(r"`[^`]*`")
LINK = re.compile(r"(\]\(|<img [^>]*?src=\")([^)\"\s]+)")
FACT = re.compile(r"\{\{([a-z-]+)\}\}")
HEADING = re.compile(r"(#{1,6}) +(.+?)(?: +\{#([\w-]+)\})?\s*$")
STAMP = re.compile(r"<!-- en: ([0-9a-f]{8}) -->[ \t]*(?:\n|$)")


@cache
def text_of(path: str) -> str:
    with open(path, encoding="utf-8") as f:
        return f.read()


def lines_in(path: str) -> Iterator[str]:
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        yield from f


# ---- what the pages take from the source ----


def number(n: int, lang: str) -> str:
    mark = "." if lang in ("de", "es", "it", "pt", "nl", "id", "tr") else "\u00a0" if lang in ("fr", "pl", "cs", "ru", "uk") else ","
    return f"{n:,}".replace(",", mark)


@cache
def count(path: str, pattern: str) -> int:
    match = re.compile(pattern).match
    return sum(1 for line in lines_in(path) if match(line))


@cache
def first(path: str, pattern: str) -> str:
    for line in lines_in(path):
        if found := re.search(pattern, line):
            return found.group(1)
    raise SystemExit(f"{path}: nothing matches {pattern}")


CATALOG = "crates/caruspex-vehicles/src/generated/catalog.rs"
UNITS = "crates/caruspex-data/src/generated/ecu_rows.rs"


def tested_table(lang: str) -> str:
    return tested.table(json.loads(text_of(os.path.join(ROOT, "tools", "readme_blocks.json")))[lang]["tested_words"])


def page_map(lang: str) -> str:
    """The menu as one paragraph per group, for the first page."""
    out: list[str] = []
    for line in text_of(os.path.join(WIKI, "_Sidebar.md")).splitlines():
        if group := re.fullmatch(r"\*\*([^\[\]]+)\*\*", line):
            out.append(f"\n**{word(group.group(1), lang)}**: ")
        elif item := re.fullmatch(r"- \[.+\]\((.+\.md)\)", line):
            page = item.group(1)
            out.append(("" if out[-1].endswith(": ") else " · ") + f"[{title_in(page, lang)}]({address(page, lang)})")
    return "".join(out).strip().replace("\n**", "\n\n**")


FACTS: dict[str, Callable[[str], str]] = {
    "version": lambda _: first("Cargo.toml", r'^version = "([^"]+)"'),
    "rust": lambda _: first("Cargo.toml", r'^rust-version = "([^"]+)"'),
    "brands": lambda lang: number(count(CATALOG, r"    BrandInfo \{"), lang),
    "generations": lambda lang: number(count(CATALOG, r"    VehicleGeneration \{"), lang),
    "sockets": lambda lang: number(count("data/obd_sockets.csv", r"(?!#|brand,)\S"), lang),
    "unit-families": lambda _: first(UNITS, r"// (\d+) families"),
    "units": lambda _: first(UNITS, r"families, (\d+) control units"),
    "tested": tested_table,
    "map": page_map,
    "cli-usage": lambda _: text_of(os.path.join(ROOT, "crates", "caruspex-cli", "src", "usage.txt")).rstrip(),
}


# ---- names and addresses ----


def file_of(page: str, lang: str) -> str:
    return os.path.join(WIKI, page) if lang == "en" else os.path.join(WIKI, lang, page)


@cache
def exists(page: str, lang: str) -> bool:
    return os.path.isfile(file_of(page, lang))


def address(page: str, lang: str) -> str:
    """Where a page is in the wiki, in English if it is not translated."""
    name = page.removesuffix(".md")
    return f"{REPO}/wiki/{name}" + (f"-{lang}" if lang != "en" and exists(page, lang) else "")


def title_of(page: str) -> str:
    return "Caruspex" if page == "Home.md" else page.removesuffix(".md").replace("-", " ")


@cache
def words(lang: str) -> dict[str, str]:
    path = file_of("_words.json", lang)
    return json.loads(text_of(path)) if lang != "en" and os.path.isfile(path) else {}


def word(text: str, lang: str) -> str:
    return words(lang).get(text, text)


def title_in(page: str, lang: str) -> str:
    if page == "Home.md":
        return word("Home", lang)
    if lang != "en" and exists(page, lang):
        for level, title, _ in headings(file_of(page, lang)):
            if level == 1:
                return title
    return title_of(page)


def slug(heading: str) -> str:
    """The anchor GitHub gives a heading: letters with their marks, digits, _ and -."""
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading).strip().lower()
    kept = (c for c in text if c in " -_" or unicodedata.category(c)[0] in "LMN")
    return "".join(kept).replace(" ", "-")


@cache
def headings(path: str) -> tuple[tuple[int, str, str], ...]:
    """Level, text and anchor of every heading of a Markdown file."""
    found: list[tuple[int, str, str]] = []
    seen: Counter[str] = Counter()
    fenced = False
    for line in text_of(path).splitlines():
        if FENCE.match(line):
            fenced = not fenced
        elif not fenced and (heading := HEADING.match(line)):
            # The website names its anchors itself: "## Heading {#name}".
            base = heading.group(3) or slug(heading.group(2))
            found.append((len(heading.group(1)), heading.group(2), f"{base}-{seen[base]}" if seen[base] else base))
            seen[base] += 1
    return tuple(found)


def anchors(path: str) -> list[str]:
    return [anchor for _, _, anchor in headings(path)]


def site_link(url: str, lang: str) -> tuple[str, str | None]:
    """A link to the documentation website in this language, and what is wrong with it."""
    page, _, anchor = url.removeprefix(SITE).partition("#")
    if page == "web/index.html":
        return f"{SITE}{page}?lang={lang}", None
    if not (found := re.fullmatch(r"en/([\w/-]+)\.html", page)):
        return url, f"{url}: link to a page in /en/"
    there = f"{SITE}{lang}/{found.group(1)}.html" + (f"#{anchor}" if anchor else "")
    if found.group(1) == "dtc/index":
        return there, None
    source = os.path.join(ROOT, "docs", "site", "content", lang, found.group(1) + ".md")
    if not os.path.isfile(source):
        return url, f"{url}: the website has no such page in '{lang}'"
    if anchor and anchor not in anchors(source):
        return url, f"{url}: the page has no heading #{anchor}"
    return there, None


def resolve(target: str, page: str, lang: str) -> tuple[str, str | None]:
    """The address of a link in the finished wiki and what is wrong with it."""
    if target.startswith(SITE):
        return site_link(target, lang)
    if target.startswith((f"{REPO}/wiki", f"{REPO}/blob/", f"{REPO}/tree/", RAW)):
        return target, f"{target}: link to the file instead, relative to docs/wiki"
    if re.match(r"https://|mailto:", target):
        return target, None
    if re.match(r"\w+:", target):
        return target, f"{target}: only https and mailto"
    path, _, anchor = target.partition("#")
    file = os.path.normpath(os.path.join(WIKI, unquote(path) or page))
    inside = os.path.relpath(file, ROOT).replace(os.sep, "/")
    if inside.startswith("..") or not os.path.exists(file):
        return target, f"{target}: no such file"
    if anchor and (not file.endswith(".md") or anchor not in anchors(file)):
        return target, f"{target}: no such heading"
    if re.fullmatch(r"docs/wiki/[^/]+\.md", inside):
        name = os.path.basename(file)
        if anchor and lang != "en" and exists(name, lang):
            # The heading at the same place in the translation.
            there = anchors(file_of(name, lang))
            at = anchors(file).index(anchor)
            anchor = there[at] if len(there) == len(anchors(file)) else ""
        tail = f"#{anchor}" if anchor else ""
        return (tail or "#") if not path else address(name, lang) + tail, None
    if inside.endswith(PICTURES):
        return f"{RAW}/{inside}", None
    tail = f"#{anchor}" if anchor else ""
    return f"{REPO}/{'tree' if os.path.isdir(file) else 'blob'}/main/{inside}{tail}", None


# ---- the pages ----


def fingerprint(page: str) -> str:
    return hashlib.sha256(text_of(file_of(page, "en")).encode()).hexdigest()[:8]


def shape(path: str) -> dict[str, Counter | list]:
    """What a translation has to share with the English page."""
    text = STAMP.sub("", text_of(path), count=1)
    prose: list[str] = []
    code: list[str] = []
    fenced = False
    for line in text.splitlines():
        if FENCE.match(line):
            fenced = not fenced
        elif not fenced:
            prose.append(line)
        elif not line.lstrip().startswith("#"):
            # Comments in a code block are translated.
            code.append(line.partition(" # ")[0].rstrip())
    body = "\n".join(prose)
    return {
        "headings": [level for level, _, _ in headings(path)],
        "links": Counter(target for _, target in LINK.findall(CODE.sub("", body))),
        "placeholders": Counter(FACT.findall(body)),
        "table columns": [line.count("|") - line.count("\\|") for line in prose if line.startswith("|")],
        "list items": sum(1 for line in prose if re.match(r"\s*(-|\d+\.) ", line)),
        "code blocks": [] if "```mermaid" in text else code,
    }


def language_bar(page: str, lang: str) -> str:
    return " · ".join(
        f"**{name}**" if code == lang else f"[{name}]({address(page, code)})"
        for code, name in LANGUAGES
        if code == "en" or exists(page, code)
    )


def build(page: str, lang: str) -> tuple[str, list[str], set[str]]:
    """One finished page, its problems and the English pages it links to."""
    out: list[str] = []
    bad: list[str] = []
    linked: set[str] = set()
    fenced = False
    started = page in SPECIAL
    outdated = False
    where = page if lang == "en" else f"{lang}/{page}"

    def link(found: re.Match[str]) -> str:
        url, problem = resolve(found.group(2), page, lang)
        if problem:
            bad.append(f"{at}: {problem}")
        if re.fullmatch(r"[\w-]+\.md", target := found.group(2).partition("#")[0]):
            linked.add(target)
        return found.group(1) + url

    def fill(found: re.Match[str]) -> str:
        if found.group(1) not in FACTS:
            bad.append(f"{at}: nothing is called {found.group(0)}")
            return found.group(0)
        return FACTS[found.group(1)](lang)

    for n, line in enumerate(text_of(file_of(page, lang)).splitlines(keepends=True), 1):
        at = f"{where}:{n}"
        if n == 1 and lang != "en":
            if not (stamp := STAMP.match(line)):
                bad.append(f"{at}: the first line must be the fingerprint (tools/wiki.py --stamp {where})")
            else:
                outdated = stamp.group(1) != fingerprint(page)
                continue
        if not started and line.strip():
            started = True
            if not line.startswith("# ") or (lang == "en" and line.rstrip() != f"# {title_of(page)}"):
                bad.append(f"{at}: must be '# {title_of(page)}'" + ("" if lang == "en" else " in this language"))
            if lang == "en":
                continue
        if re.search("[\u2013\u2014]", line):
            bad.append(f"{at}: a long dash")
        if FENCE.match(line):
            fenced = not fenced
        elif not fenced:
            # Links in `code` are examples: cover them, rewrite, uncover.
            kept: list[str] = []
            line = CODE.sub(lambda c: kept.append(c.group(0)) or f"\0{len(kept) - 1}\0", line)
            line = LINK.sub(link, line)
            line = re.sub("\0(\\d+)\0", lambda c: kept[int(c.group(1))], line)
        out.append(FACT.sub(fill, line))
    if fenced:
        bad.append(f"{where}: a code block is not closed")
    if lang != "en" and not outdated:
        ours, theirs = shape(file_of(page, lang)), shape(file_of(page, "en"))
        for part, want in theirs.items():
            if (have := ours[part]) == want:
                continue
            if isinstance(want, Counter):
                lost, extra = sorted((want - have).elements()), sorted((have - want).elements())
                bad.append(f"{where}: {part} differ from the English page, missing {lost}, too many {extra}")
            else:
                bad.append(f"{where}: {part} differ from the English page: {have} instead of {want}")
    text = "".join(out).strip("\n") + "\n"
    if page not in SPECIAL:
        if outdated:
            text = f"> {word(OUTDATED, lang)} [English]({address(page, 'en')})\n\n{text}"
        text = f"{language_bar(page, lang)}\n\n{text}"
    if lang == "ar":
        text = f'<div dir="rtl">\n\n{text}\n</div>\n'
    return text, bad, linked


def sidebar(lang: str) -> str:
    """_Sidebar.md in another language, from the titles of its pages."""
    text = re.sub(r"\[[^\]]+\]\(([\w-]+\.md)\)", lambda m: f"[{title_in(m[1], lang)}]({address(m[1], lang)})", text_of(os.path.join(WIKI, "_Sidebar.md")))
    text = re.sub(r"^\*\*([^\[\]]+)\*\*$", lambda m: f"**{word(m[1], lang)}**", text, flags=re.M)
    return f'<div dir="rtl">\n\n{text}\n</div>\n' if lang == "ar" else text


def stamp(targets: list[str]) -> None:
    for target in targets:
        lang, _, page = target.replace("\\", "/").partition("/")
        folder = os.path.join(WIKI, lang)
        for name in [page] if page else sorted(n for n in os.listdir(folder) if n.endswith(".md")):
            path = os.path.join(folder, name)
            with open(path, encoding="utf-8") as f:
                text = f.read()
            body = STAMP.sub("", text, count=1) if text.startswith("<!-- en:") else text
            with open(path, "w", encoding="utf-8", newline="\n") as f:
                f.write(f"<!-- en: {fingerprint(name)} -->\n{body.lstrip()}")


def write(folder: str, name: str, text: str) -> None:
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, name), "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def main() -> int:
    parser = argparse.ArgumentParser(description="Builds and checks the GitHub wiki (docs/wiki).")
    what = parser.add_mutually_exclusive_group(required=True)
    what.add_argument("--check", action="store_true", help="only check")
    what.add_argument("--out", metavar="DIR", help="write the finished pages into this folder")
    what.add_argument("--stamp", nargs="+", metavar="PAGE", help="mark translations as made from the English page of today")
    parser.add_argument("--lang", metavar="CODE", help="only this language")
    args = parser.parse_args()
    if args.stamp:
        stamp(args.stamp)
        return 0

    pages = sorted(n for n in os.listdir(WIKI) if n.endswith(".md"))
    bad = [f"{n}: neither a page nor a language" for n in os.listdir(WIKI) if n not in pages and n not in CODES[1:]]
    bad += [f"{n}: not a name for a page" for n in pages if n not in SPECIAL and not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9-]*\.md", n)]
    # The wiki does not tell upper and lower case apart.
    if len({n.lower() for n in pages}) != len(pages):
        bad.append("two pages differ only in upper and lower case")
    bad += [f"{n} is missing" for n in ("Home.md", *SPECIAL) if n not in pages]
    groups = re.findall(r"^\*\*([^\[\]]+)\*\*$", text_of(os.path.join(WIKI, "_Sidebar.md")), flags=re.M)
    notes: list[str] = []
    done = 0
    for lang in CODES:
        folder = WIKI if lang == "en" else os.path.join(WIKI, lang)
        if (args.lang and lang not in ("en", args.lang)) or not os.path.isdir(folder):
            if not args.lang:
                notes.append(f"{lang}: not translated yet")
            continue
        target = "" if not args.out else args.out if lang == "en" else os.path.join(args.out, lang)
        if lang != "en":
            bad += [f"{lang}/{n}: there is no such English page" for n in sorted(os.listdir(folder)) if n not in (*pages, "_words.json") or n == "_Sidebar.md"]
            if set(words(lang)) != {"Home", OUTDATED, *groups}:
                bad.append(f"{lang}/_words.json: needs exactly {['Home', *groups, OUTDATED]}")
            if target:
                write(target, "_Sidebar.md", sidebar(lang))
        missing = [n for n in pages if n != "_Sidebar.md" and not exists(n, lang)]
        if missing:
            notes.append(f"{lang}: {len(missing)} pages are missing: {', '.join(missing)}")
        old = []
        for page in pages:
            if not exists(page, lang):
                continue
            text, problems, linked = build(page, lang)
            bad += problems
            done += page not in SPECIAL
            if lang != "en" and not text_of(file_of(page, lang)).startswith(f"<!-- en: {fingerprint(page)} -->"):
                old.append(page)
            if lang == "en" and page == "_Sidebar.md":
                bad += [f"_Sidebar.md: {n} is missing" for n in pages if n not in SPECIAL and n not in linked]
            if target:
                write(target, page if lang == "en" or page in SPECIAL else f"{page.removesuffix('.md')}-{lang}.md", text)
        if old:
            notes.append(f"{lang}: older than the English page: {', '.join(old)}")
    for note in notes:
        print("Note:", note)
    if bad:
        print("docs/wiki:\n  " + "\n  ".join(bad), file=sys.stderr)
        return 1
    print(f"Wiki: {done} pages checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
