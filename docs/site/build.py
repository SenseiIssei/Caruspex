"""Builds the documentation website (GitHub Pages) from docs/site/content.

    py -I docs/site/build.py                 write the site to target/docs-site
    py -I docs/site/build.py --out DIR       somewhere else
    py -I docs/site/build.py --check         build and fail on any problem (CI)

Only the Python standard library. Every language has its own folder in
docs/site/content/<code>/ with one Markdown file per page (the names in
PAGES below) and _site.json with the words of the frame (menu, footer).
English is the reference, the other languages are translations of it.

The Markdown is a small subset, enough for these pages:

    # Page title            (first line, once)
    ## Section              ## Section {#anchor} for a fixed anchor
    ### Subsection
    - list item             1. numbered item (continuation lines indented)
    > note                  shown as a highlighted box
    | table | rows |        the second row is the |---| separator
    ```                     code block
    ![alt](screenshot-faults.png)   on its own line: a screenshot from docs/
    `code`  **bold**  *italic*  [text](faults.md)  [text](https://...)

Links to other pages are written as <page>.md and become .html; the build
checks that they exist. Screenshots come from docs/ (German ones from
docs/de/ for the German pages) and are copied into the site.

The start page is index.md as well: home() takes its sections, in their
order, and lays them out with home.html and home.css. The few words only that
page has are in home.json, the public sponsors come from sponsors.py, the glass car comes from car/ (render.mjs draws it
with the app's own X-ray view). home.js makes the car follow the scrolling;
the page is complete without it.

With Pillow (requirements.txt, as in pages.yml) the screenshots are also
written as WebP in two widths; without it the pages show the PNG files.

Checks (always, --check turns warnings into a failure): every page exists
in every language, every page starts with its title, links and images
resolve, no long dashes (U+2014, U+2013), no placeholders left over.

For search engines every page gets a canonical URL, hreflang alternates
(x-default: the language chooser for the start pages, English otherwise), a
description from its first paragraph, Open Graph tags and, on the start
pages, schema.org SoftwareApplication data with the workspace version. The
build writes sitemap-docs.xml and a sitemap.xml index; dtc_build.py adds
the fault code sitemaps (sitemap-<l>.xml.gz) to that index. All absolute URLs
come from BASE_URL.
"""

from __future__ import annotations

import datetime
import gzip
import html
import json
import os
import re
import shutil
import struct
import sys
import tomllib
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
CONTENT = os.path.join(HERE, "content")
DOCS = os.path.join(ROOT, "docs")
BLOCKS = os.path.join(ROOT, "tools", "readme_blocks.json")
sys.path.insert(0, os.path.join(ROOT, "tools"))

try:
    from PIL import Image
except ImportError:
    Image = None

import tested  # noqa: E402  (the cars Caruspex has been tried with)
from readme_languages import LANGUAGES, tested_text  # noqa: E402  (same list as the READMEs)

sys.path.insert(0, HERE)
import fuel_prices  # noqa: E402  (docs/site/fuel_prices.py)
import sponsors  # noqa: E402  (docs/site/sponsors.py)

REPO = "https://github.com/SenseiIssei/Caruspex"
BASE_URL = "https://senseiissei.github.io/Caruspex/"
SEARCH_CONSOLE = "googled2ceead6818a4b78.html"
RTL = {"ar"}
LOGO_URL = BASE_URL + "img/logo.png"
# og:locale of each language (the variant the texts are written in).
OG_LOCALE = {
    "en": "en_US", "de": "de_DE", "es": "es_ES", "fr": "fr_FR", "pt": "pt_BR", "it": "it_IT",
    "nl": "nl_NL", "pl": "pl_PL", "cs": "cs_CZ", "ru": "ru_RU", "uk": "uk_UA", "tr": "tr_TR",
    "ar": "ar_AR", "zh": "zh_CN", "ja": "ja_JP", "ko": "ko_KR", "hi": "hi_IN", "id": "id_ID",
}
# Limits of one sitemap file (sitemaps.org); a larger list is split.
SITEMAP_URLS = 50000
SITEMAP_BYTES = 50 * 1024 * 1024
DESCRIPTION_WIDTH = 155

# The menu: (group key in _site.json, [pages]). The order is the reading order.
GROUPS = [
    ("group_start", ["index", "install", "iphone", "first-steps", "connect"]),
    (
        "group_interfaces",
        [
            "interfaces",
            "elm327-usb",
            "elm327-bluetooth",
            "elm327-wifi",
            "obdlink-stn",
            "kkl",
            "kdcan",
            "enet",
            "j2534",
            "slcan",
            "socketcan",
            "pcan",
            "kvaser",
            "doip",
        ],
    ),
    ("group_using", ["faults", "live", "xray", "used-car", "tuning-simulator"]),
    ("group_more", ["privacy", "security", "legal", "faq"]),
]
PAGES = [page for _, pages in GROUPS for page in pages]

SITE_KEYS = [
    "language_name",
    "site_title",
    "tagline",
    "group_start",
    "group_interfaces",
    "group_using",
    "group_more",
    "menu",
    "language",
    "skip",
    "download",
    "source",
    "previous",
    "next",
    "improve",
    "footer",
    "paypal",
    "sponsors",
    "kofi",
]

# Quiet links in the footer; the start page thanks the public sponsors.
PAYPAL_URL = "https://paypal.me/DevMercySF"
KOFI_URL = "https://ko-fi.com/senseiissei"

LONG_DASHES = (chr(0x2014), chr(0x2013))


class Problems:
    def __init__(self) -> None:
        self.items: list[str] = []

    def add(self, where: str, message: str) -> None:
        self.items.append(f"{where}: {message}")


def version() -> str:
    """The workspace version from Cargo.toml, the one the release carries."""
    with open(os.path.join(ROOT, "Cargo.toml"), "rb") as f:
        return tomllib.load(f)["workspace"]["package"]["version"]


def char_width(ch: str) -> int:
    """East Asian wide characters take two columns in a search result."""
    return 2 if unicodedata.east_asian_width(ch) in "WF" else 1


def text_width(text: str) -> int:
    return sum(char_width(ch) for ch in text)


def clip(text: str, limit: int) -> str:
    """Cuts text to about `limit` columns (see char_width), at a word
    boundary where the text has spaces, and marks the cut with an ellipsis."""
    if text_width(text) <= limit:
        return text
    total, i = 0, 0
    for i, ch in enumerate(text):
        total += char_width(ch)
        if total > limit - 1:  # one column for the ellipsis
            break
    cut = text[:i]
    if " " in cut[len(cut) // 2 :]:
        cut = cut.rsplit(" ", 1)[0]
    return cut.rstrip(" ,;:.-(") + "\u2026"


def social(lang: str, title: str, description: str, url: str) -> str:
    """Open Graph and Twitter card tags (title and description escaped here)."""
    return (
        f'<meta property="og:type" content="website">'
        f'<meta property="og:title" content="{html.escape(title)}">'
        f'<meta property="og:description" content="{html.escape(description)}">'
        f'<meta property="og:url" content="{url}">'
        f'<meta property="og:image" content="{LOGO_URL}">'
        f'<meta property="og:locale" content="{OG_LOCALE[lang]}">'
        f'<meta name="twitter:card" content="summary">'
    )


def sitemap_entry(loc: str, alternates: list[tuple[str, str]]) -> str:
    links = "".join(f'<xhtml:link rel="alternate" hreflang="{c}" href="{html.escape(h)}"/>' for c, h in alternates)
    return f"<url><loc>{html.escape(loc)}</loc>{links}</url>"


def write_sitemaps(out: str, name: str, entries: list[str], packed: bool = False) -> list[str]:
    """Writes <name>.xml, or <name>-1.xml, <name>-2.xml ... when the entries
    do not fit the limits of one file (counted unpacked, as the protocol
    wants). packed writes .xml.gz instead, which search engines read as
    well: the hreflang alternates repeat almost every byte. Returns the
    file names."""
    head = (
        '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"'
        ' xmlns:xhtml="http://www.w3.org/1999/xhtml">'
    )
    tail = "</urlset>\n"
    chunks: list[list[str]] = [[]]
    size = len(head) + len(tail)
    for entry in entries:
        n = len(entry.encode("utf-8"))
        if chunks[-1] and (len(chunks[-1]) >= SITEMAP_URLS or size + n > SITEMAP_BYTES):
            chunks.append([])
            size = len(head) + len(tail)
        chunks[-1].append(entry)
        size += n
    suffix = ".xml.gz" if packed else ".xml"
    names = [f"{name}{suffix}"] if len(chunks) == 1 else [f"{name}-{i}{suffix}" for i in range(1, len(chunks) + 1)]
    for file, chunk in zip(names, chunks):
        data = (head + "".join(chunk) + tail).encode("utf-8")
        with open(os.path.join(out, file), "wb") as f:
            f.write(gzip.compress(data, 9, mtime=0) if packed else data)
    return names


def write_sitemap_index(out: str, names: list[str]) -> None:
    body = "".join(f"<sitemap><loc>{BASE_URL}{n}</loc></sitemap>" for n in names)
    with open(os.path.join(out, "sitemap.xml"), "w", encoding="utf-8", newline="\n") as f:
        f.write(
            '<?xml version="1.0" encoding="UTF-8"?>\n'
            f'<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">{body}</sitemapindex>\n'
        )


# --- Markdown ------------------------------------------------------------------------------

INLINE = re.compile(
    r"(`[^`]+`)"  # code
    r"|(\*\*[^*]+\*\*)"  # bold
    r"|(\*[^*\s][^*]*\*)"  # italic
    r"|(\[[^\]]+\]\([^)\s]+\))"  # link
)
LINK = re.compile(r"\[([^\]]+)\]\(([^)\s]+)\)")
IMAGE = re.compile(r"^!\[([^\]]*)\]\(([^)\s]+)\)$")
HEADING = re.compile(r"^(#{1,3})\s+(.*?)(?:\s+\{#([a-z0-9-]+)\})?\s*$")
ORDERED = re.compile(r"^\d+\.\s+")


def plain(text: str) -> str:
    """Inline Markdown as plain text (for the meta description)."""
    text = LINK.sub(r"\1", text)
    text = re.sub(r"`([^`]+)`", r"\1", text)
    text = re.sub(r"\*\*([^*]+)\*\*", r"\1", text)
    text = re.sub(r"\*([^*\s][^*]*)\*", r"\1", text)
    return " ".join(text.split())


# The widths of the WebP copies: a phone and a normal window.
WEBP_WIDTHS = (760, 1440)


def png_size(path: str) -> tuple[int, int]:
    with open(path, "rb") as f:
        head = f.read(24)
    return struct.unpack(">II", head[16:24])


def picture(lang: str, name: str, alt: str, sizes: str = "(max-width: 860px) 100vw, 860px") -> str:
    """A screenshot from docs/, in the language of the page where docs/<lang>/ has it."""
    own = os.path.isfile(os.path.join(DOCS, lang, name))
    file = os.path.join(DOCS, lang if own else "", name)
    src = f"../img/{lang}/{name}" if own else f"../img/{name}"
    size = ""
    if os.path.isfile(file):  # a missing one is reported by build()
        size = ' width="{}" height="{}"'.format(*png_size(file))
    img = f'<img src="{html.escape(src)}" alt="{html.escape(alt)}"{size} loading="lazy" decoding="async">'
    if Image is None:
        return img
    base = html.escape(src.removesuffix(".png"))
    files = ", ".join(f"{base}-{w}.webp {w}w" for w in WEBP_WIDTHS)
    return f'<picture><source type="image/webp" srcset="{files}" sizes="{sizes}">{img}</picture>'


def copy_screenshot(source: str, target: str) -> None:
    shutil.copyfile(source, target)
    if Image is None:
        return
    with Image.open(source) as image:
        colours = image.convert("RGB")
        for w in WEBP_WIDTHS:
            small = colours if w >= image.width else colours.resize((w, round(image.height * w / image.width)), Image.LANCZOS)
            small.save(f"{target.removesuffix('.png')}-{w}.webp", quality=80, method=6)


class Page:
    def __init__(self, lang: str, slug: str, problems: Problems) -> None:
        self.lang = lang
        self.slug = slug
        self.problems = problems
        self.where = f"content/{lang}/{slug}.md"
        self.title = ""
        self.links: list[tuple[str, str]] = []  # (page, anchor)
        self.anchors: set[str] = set()
        self.images: list[str] = []
        self.sections: list[tuple[str, str]] = []  # (anchor, text) of ## headings
        self.first_paragraph = ""  # plain text, for the meta description

    # Inline text: escape, then code, bold, italic and links.
    def inline(self, text: str) -> str:
        out = []
        pos = 0
        for m in INLINE.finditer(text):
            out.append(html.escape(text[pos : m.start()], quote=False))
            token = m.group(0)
            if m.group(1):
                out.append("<code>" + html.escape(token[1:-1], quote=False) + "</code>")
            elif m.group(2):
                out.append("<strong>" + self.inline(token[2:-2]) + "</strong>")
            elif m.group(3):
                out.append("<em>" + self.inline(token[1:-1]) + "</em>")
            else:
                link = LINK.match(token)
                assert link
                out.append(f'<a href="{html.escape(self.href(link.group(2)))}">{self.inline(link.group(1))}</a>')
            pos = m.end()
        out.append(html.escape(text[pos:], quote=False))
        return "".join(out)

    def href(self, target: str) -> str:
        if re.match(r"^(https?:|mailto:)", target):
            return target
        if target.startswith("#"):
            self.links.append((self.slug, target[1:]))
            return target
        page, _, anchor = target.partition("#")
        if not page.endswith(".md"):
            self.problems.add(self.where, f"link to '{target}': other pages are linked as <page>.md")
            return target
        page = page[:-3]
        self.links.append((page, anchor))
        return page + ".html" + ("#" + anchor if anchor else "")

    def image(self, alt: str, name: str) -> str:
        self.images.append(name)
        return f"<figure>{picture(self.lang, name, alt)}<figcaption>{self.inline(alt)}</figcaption></figure>"

    def anchor_for(self, text: str, explicit: str | None) -> str:
        if explicit:
            anchor = explicit
        else:
            anchor = re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
            if not anchor or not anchor.isascii():
                anchor = f"s{len(self.anchors) + 1}"
        base, n = anchor, 2
        while anchor in self.anchors:
            anchor = f"{base}-{n}"
            n += 1
        self.anchors.add(anchor)
        return anchor

    def render(self, text: str, nested: bool = False) -> str:
        lines = text.replace("\r\n", "\n").split("\n")
        out: list[str] = []
        i = 0
        paragraph: list[str] = []

        def flush() -> None:
            if paragraph:
                if not nested and not self.first_paragraph:
                    self.first_paragraph = plain(" ".join(s.strip() for s in paragraph))
                parts = [self.inline(s.strip()) for s in " ".join(s.strip() for s in paragraph).split("<br>")]
                # The lines of an address: each keeps its own direction, so that a
                # postcode stays in front of the town on the Arabic page too.
                out.append("<p>" + (parts[0] if len(parts) == 1 else "<br>".join(f"<bdi>{s}</bdi>" for s in parts)) + "</p>")
                paragraph.clear()

        while i < len(lines):
            line = lines[i]
            stripped = line.strip()
            if not stripped:
                flush()
                i += 1
                continue
            if stripped.startswith("```"):
                flush()
                block = []
                i += 1
                while i < len(lines) and not lines[i].strip().startswith("```"):
                    block.append(lines[i])
                    i += 1
                if i >= len(lines):
                    self.problems.add(self.where, "code block is not closed")
                out.append('<pre><code dir="ltr">' + html.escape("\n".join(block), quote=False) + "</code></pre>")
                i += 1
                continue
            heading = HEADING.match(stripped)
            if heading and not line.startswith(" "):
                flush()
                level = len(heading.group(1))
                content = heading.group(2)
                if level == 1:
                    if self.title:
                        self.problems.add(self.where, "more than one '# ' title")
                    self.title = content
                    out.append(f"<h1>{self.inline(content)}</h1>")
                else:
                    anchor = self.anchor_for(content, heading.group(3))
                    if level == 2:
                        self.sections.append((anchor, content))
                    out.append(
                        f'<h{level} id="{anchor}">{self.inline(content)}'
                        f'<a class="anchor" href="#{anchor}" aria-hidden="true" tabindex="-1">#</a></h{level}>'
                    )
                i += 1
                continue
            image = IMAGE.match(stripped)
            if image:
                flush()
                out.append(self.image(image.group(1), image.group(2)))
                i += 1
                continue
            if stripped.startswith(">"):
                flush()
                block = []
                while i < len(lines) and lines[i].strip().startswith(">"):
                    block.append(lines[i].strip()[1:].strip())
                    i += 1
                out.append('<div class="note">' + self.render("\n".join(block), nested=True) + "</div>")
                continue
            if stripped.startswith("|"):
                flush()
                rows = []
                while i < len(lines) and lines[i].strip().startswith("|"):
                    rows.append([c.strip() for c in lines[i].strip().strip("|").split("|")])
                    i += 1
                if len(rows) < 2 or not all(re.fullmatch(r":?-+:?", c) for c in rows[1]):
                    self.problems.add(self.where, "a table needs a |---| line below its head")
                    continue
                head = "".join(f"<th>{self.inline(c)}</th>" for c in rows[0])
                body = "".join(
                    "<tr>"
                    + "".join("<td>" + "<br>".join(self.inline(part) for part in c.split("<br>")) + "</td>" for c in row)
                    + "</tr>"
                    for row in rows[2:]
                )
                out.append(f'<div class="table"><table><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>')
                continue
            if stripped.startswith("- ") or ORDERED.match(stripped):
                flush()
                ordered = not stripped.startswith("- ")
                items: list[str] = []
                while i < len(lines):
                    current = lines[i]
                    s = current.strip()
                    starts = s.startswith("- ") if not ordered else bool(ORDERED.match(s))
                    if starts and not current.startswith(" "):
                        items.append(s[2:] if not ordered else ORDERED.sub("", s, count=1))
                    elif s and current.startswith("  ") and items:
                        items[-1] += " " + s
                    else:
                        break
                    i += 1
                tag = "ol" if ordered else "ul"
                out.append(f"<{tag}>" + "".join(f"<li>{self.inline(item)}</li>" for item in items) + f"</{tag}>")
                continue
            paragraph.append(line)
            i += 1
        flush()
        return "\n".join(out)


# --- Frame ---------------------------------------------------------------------------------

TEMPLATE = os.path.join(HERE, "template.html")
HOME = os.path.join(HERE, "home.html")
HOME_WORDS = os.path.join(HERE, "home.json")
DTC_WORDS = os.path.join(HERE, "dtc", "strings.json")
CAR = os.path.join(HERE, "car")
# From the ground up, as they lie on each other in the page.
CAR_LAYERS = ("wheels", "network", "energy", "drivetrain", "cooling", "electrics", "body")
# What the demo car of the app says: (value, spot in car.json, colour, step it comes in).
CHIPS = (
    ("P0300", "engine", "bad", 2),
    ("64 %", "fuel", "warn", 3),
    ("88 \u00b0C", "cooling", "sky", 3),
    ("12.4 V", "battery", "good", 4),
    ("0x7E0", "network", "accent", 5),
)
# The page with the picture for each point of "What it does", in its order.
FEATURES = (
    ("faults", "screenshot-faults.png"),
    ("live", "screenshot-live.png"),
    ("units", "screenshot-ecus.png"),
    ("used-car", "screenshot-used-car.png"),
    ("xray", None),  # the car at the top
    ("advice", "screenshot-todo.png"),
)


def load_site(lang: str, problems: Problems) -> dict[str, str]:
    path = os.path.join(CONTENT, lang, "_site.json")
    if not os.path.isfile(path):
        problems.add(f"content/{lang}", "_site.json is missing")
        return {}
    data = json.load(open(path, encoding="utf-8"))
    for key in SITE_KEYS:
        if not isinstance(data.get(key), str) or not data[key].strip():
            problems.add(f"content/{lang}/_site.json", f"'{key}' is missing")
    for key in data:
        if key not in SITE_KEYS:
            problems.add(f"content/{lang}/_site.json", f"unknown key '{key}'")
    return data


def nav_html(lang: str, site: dict[str, str], titles: dict[str, str], current: str) -> str:
    parts = []
    for group, pages in GROUPS:
        items = []
        for page in pages:
            here = ' aria-current="page"' if page == current else ""
            items.append(f'<li><a href="{page}.html"{here}>{html.escape(titles.get(page, page))}</a></li>')
        parts.append(f'<h2>{html.escape(site.get(group, group))}</h2><ul>{"".join(items)}</ul>')
    return "".join(parts)


def languages_html(current_lang: str, slug: str) -> str:
    items = []
    for code, name in LANGUAGES:
        here = ' aria-current="true"' if code == current_lang else ""
        items.append(f'<li><a href="../{code}/{slug}.html" lang="{code}" hreflang="{code}"{here}>{html.escape(name)}</a></li>')
    return "<ul>" + "".join(items) + "</ul>"


def alternates_of(slug: str) -> list[tuple[str, str]]:
    """hreflang -> URL of a page in every language. x-default is the
    language chooser for the start page (it sends each visitor to their
    language) and English for every other page."""
    pairs = [(code, f"{BASE_URL}{code}/{slug}.html") for code, _ in LANGUAGES]
    pairs.append(("x-default", BASE_URL if slug == "index" else f"{BASE_URL}en/{slug}.html"))
    return pairs


def json_ld(data: dict) -> str:
    text = json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
    return f'<script type="application/ld+json">{text}</script>'


def software_ld(site: dict[str, str], url: str, release: str) -> str:
    """schema.org SoftwareApplication for the start pages: only facts, no ratings."""
    return json_ld({
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "Caruspex",
        "description": site["tagline"],
        "url": url,
        "image": LOGO_URL,
        "applicationCategory": "UtilitiesApplication",
        "operatingSystem": "Windows, Linux, macOS, Android",
        "softwareVersion": release,
        "downloadUrl": f"{REPO}/releases/latest",
        "license": f"{REPO}/blob/main/LICENSE",
        "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
    })


def page_description(page: Page, site: dict[str, str]) -> str:
    """The first paragraph of the page, cut to the length a search result
    shows; the tagline of the language when a page has no real paragraph."""
    text = page.first_paragraph
    return clip(text, DESCRIPTION_WIDTH) if len(text) >= 40 else site["tagline"]


def load_json(path: str) -> dict:
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def header_html(lang: str, site: dict[str, str], slug: str) -> str:
    words = load_json(DTC_WORDS)[lang]
    return (
        '<header class="top"><a class="brand" href="index.html">'
        '<img src="../img/logo-64.png" alt="" width="32" height="32"><span>Caruspex</span></a>'
        '<nav class="top-links">'
        f'<a class="wide" href="first-steps.html">{html.escape(words["docs"])}</a>'
        f'<a class="wide" href="dtc/index.html">{html.escape(words["index_title"])}</a>'
        f'<a class="wide" href="{REPO}">{html.escape(site["source"])}</a>'
        f'<details class="languages"><summary aria-label="{html.escape(site["language"])}: {html.escape(site["language_name"])}">'
        f'{html.escape(site["language_name"])}</summary>{languages_html(lang, slug)}</details>'
        # Three steps with one link per system, not GitHub's long file list.
        f'<a class="button" href="index.html#start">{html.escape(site["download"])}</a></nav></header>'
    )


def catalogue() -> tuple[int, int]:
    """Makes and models of the catalogue, from docs/coverage.md (tools/coverage.py)."""
    text = open(os.path.join(DOCS, "coverage.md"), encoding="utf-8").read()
    rows = [re.search(rf"^\| {name}[^|]*\| ([\d,]+) \|$", text, re.M) for name in ("Makes in the catalog", "Models")]
    if not all(rows):
        raise ValueError("docs/coverage.md has no line for the makes or the models")
    return tuple(int(m.group(1).replace(",", "")) for m in rows)  # type: ignore[return-value]


def home(
    lang: str, site: dict[str, str], titles: dict[str, str], body: str, iphone: str, thanked: list[sponsors.Sponsor],
    problems: Problems,
) -> dict[str, str]:
    """The parts of home.html from the rendered index.md. The page must have
    its five sections and, under "What it does", one point per FEATURES."""
    where = f"content/{lang}/index.md"
    words = load_json(HOME_WORDS)[lang]
    codes = load_json(DTC_WORDS)[lang]
    first, *sections = re.split(r"(?=<h2 )", body)
    if len(sections) != 5:
        problems.add(where, f"{len(sections)} sections instead of five, the start page needs them in the order of the English one")
        return {}
    start, what, begin, without, honest = sections
    about = re.search(r"<p>.*?</p>", first, re.S)
    shown = re.search(r"<figure>(.*?)<figcaption>", first, re.S)
    points = re.findall(r"<li>(.*?)</li>", what, re.S)
    steps = re.split(r"<p><strong>(\d)\. (.*?)</strong></p>", start)
    ways = re.findall(r"<li>(.*?)</li>", without, re.S)
    if not about or not shown or len(points) != len(FEATURES) or len(steps) != 10 or len(ways) != 2:
        problems.add(where, "the start page needs a paragraph, a picture, "
                            f"{len(FEATURES)} points under the second heading, three steps and two ways without installing")
        return {}

    about_car = load_json(os.path.join(CAR, "car.json"))
    layers = "".join(
        f'<img class="{name}" src="../car/{name}.webp" alt="" width="{about_car["width"]}" height="{about_car["height"]}">'
        for name in CAR_LAYERS
    )
    chips = "".join(
        f'<span class="chip c{step}" style="--x:{about_car["spots"][spot][0]}%;--y:{about_car["spots"][spot][1]}%;--tone:var(--{tone})">{text}</span>'
        for text, spot, tone, step in CHIPS
    )
    texts = [(f'<a href="xray.html">{html.escape(titles["xray"])}</a>', points[4])] + [
        (html.escape(words[f"{key}_t"]), html.escape(words[key])) for key in ("drive", "fuel", "power", "units")
    ]
    stories = "".join(
        f'<div class="step" data-step="{i}"><div><h2>{title}</h2><p>{text}</p></div></div>' for i, (title, text) in enumerate(texts, 1)
    )

    rows = []
    for (page, image), text in zip(FEATURES, points):
        if image is None:
            continue
        title = {"units": words["units_t"], "advice": words["advice"]}.get(page)
        heading = html.escape(title) if title else f'<a href="{page}.html">{html.escape(titles[page])}</a>'
        shot = picture(lang, image, title or titles[page], "(max-width: 860px) 120vw, 900px")
        rows.append(f'<div class="row"><div class="words"><h3>{heading}</h3><p>{text}</p></div><div class="shot cut">{shot}</div></div>')

    panels = []
    for number, title, text in zip(steps[1::3], steps[2::3], steps[3::3]):
        # The paragraph that is nothing but downloads becomes buttons.
        text = "\n".join(
            '<p class="downloads">' + line[3:].replace(" \u00b7 ", " ")
            if line.startswith("<p><a ") and "/releases/latest" in line and " \u00b7 " in line else line
            for line in text.split("\n")
        )
        panels.append(f'<div class="panel"><h3><span>{number}</span>{title}</h3>{text}</div>')

    # The part for iPhone and iPad: the first paragraph and the button of iphone.md.
    apple = re.search(r'(<p>.*?</p>)\s*<p class="go">(.*?)</p>', iphone, re.S)
    how = re.search(r"<h2 [^>]*>(.*?)(?:<a |</h2>)", iphone, re.S)
    if not apple or not how:
        problems.add(f"content/{lang}/iphone.md", "the page needs a paragraph, the TestFlight link and a heading below them")
        return {}

    makes, models = catalogue()
    known = len(set(re.findall(r"3[ .,\u00a0\u202f']?400", ways[1])))
    if not known:
        problems.add(where, "the number of codes (3,400) is missing in the line about the fault code database")
    separator = {"en": ",", "zh": ",", "ja": ",", "ko": ",", "hi": ",", "ar": ","}.get(lang, "\u202f")
    numbers = [(str(makes), words["makes"]), (f"{models:,}".replace(",", separator), words["models"]),
               (f"{3400:,}".replace(",", separator) + "+", words["codes"])]

    groups = "".join(
        f"<div><h2>{html.escape(site[group])}</h2><ul>"
        + "".join(f'<li><a href="{p}.html">{html.escape(titles[p])}</a></li>' for p in pages if p != "index")
        + "</ul></div>"
        for group, pages in GROUPS
    )
    heading = r"^(<h2 .*?</h2>)\s*"
    begin_heading, begin_text = re.split(heading, begin, maxsplit=1)[1:]
    honest_heading, honest_text = re.split(heading, honest, maxsplit=1)[1:]
    begin_list, _, begin_note = begin_text.partition('<div class="note">')
    return {
        "hero": html.escape(words["hero"]),
        "tagline": html.escape(site["tagline"]),
        "web_url": f"../web/index.html?lang={lang}",
        "ratio": f'{about_car["width"]}/{about_car["height"]}',
        "layers": layers,
        "chips": chips,
        "demo": html.escape(words["demo"]),
        "stories": stories,
        "what_heading": re.match(heading, what).group(1),  # type: ignore[union-attr]
        "about": about.group(0),
        "overview": shown.group(1).replace("(max-width: 860px) 100vw, 860px", "(max-width: 1240px) 100vw, 1240px"),
        "rows": "".join(rows),
        "start_heading": re.match(heading, start).group(1),  # type: ignore[union-attr]
        "panels": "".join(panels),
        "iphone": f"<h2>{html.escape(titles['iphone'])}</h2>{apple.group(1)}"
                  f'<p class="go">{apple.group(2)}<a class="button quiet" href="iphone.html">{how.group(1).strip()}</a></p>',
        "begin": begin_heading + begin_list,
        "note": '<div class="note">' + begin_note,
        "without_heading": re.match(heading, without).group(1),  # type: ignore[union-attr]
        "web": ways[0],
        "codes": ways[1],
        "search_label": html.escape(codes["search_label"]),
        "search_placeholder": html.escape(codes["search_placeholder"]),
        "search_button": html.escape(codes["search_button"]),
        "unknown_code": html.escape(codes["unknown_code"]),
        "cover": html.escape(words["cover"]),
        "cover_text": html.escape(words["cover_text"]),
        "numbers": "".join(f"<div><dt>{html.escape(label)}</dt><dd>{n}</dd></div>" for n, label in numbers),
        "honest_heading": honest_heading,
        "honest": honest_text,
        "join": html.escape(words["join"]),
        "join_text": html.escape(words["join_text"]),
        "report": html.escape(words["report"]),
        "thanks": sponsors.section(thanked, html.escape(words["thanks"]), html.escape(words["thanks_text"])),
        "groups": groups,
    }


def page_html(
    template: str, lang: str, slug: str, site: dict[str, str], titles: dict[str, str], body: str,
    description: str, release: str, more: dict[str, str] | None = None,
) -> str:
    index = PAGES.index(slug)
    prev_link = next_link = ""
    if index > 0:
        p = PAGES[index - 1]
        prev_link = f'<a class="prev" href="{p}.html"><span>{html.escape(site["previous"])}</span>{html.escape(titles[p])}</a>'
    if index + 1 < len(PAGES):
        n = PAGES[index + 1]
        next_link = f'<a class="next" href="{n}.html"><span>{html.escape(site["next"])}</span>{html.escape(titles[n])}</a>'
    alternates = "\n".join(
        f'<link rel="alternate" hreflang="{code}" href="{url}">' for code, url in alternates_of(slug)
    )
    # The start page says what the program is, in the words before the colon.
    first = re.split(r"\s*[:\uff1a]", site["tagline"])[0]
    full_title = f"{titles[slug]} | {site['site_title']}" if slug != "index" else f"Caruspex: {first}"
    canonical = f"{BASE_URL}{lang}/{slug}.html"
    meta = social(lang, full_title, description, canonical)
    if slug == "index":
        meta += "\n" + software_ld(site, canonical, release)
    values = {
        "lang": {"zh": "zh-Hans"}.get(lang, lang),  # simplified characters: the browser picks the font by it
        "dir": "rtl" if lang in RTL else "ltr",
        "title": html.escape(full_title),
        "description": html.escape(description),
        "canonical": canonical,
        "alternates": alternates,
        "meta": meta,
        "site_title": html.escape(site["site_title"]),
        "skip": html.escape(site["skip"]),
        "menu": html.escape(site["menu"]),
        "language": html.escape(site["language"]),
        "language_name": html.escape(site["language_name"]),
        "header": header_html(lang, site, slug),
        "nav": nav_html(lang, site, titles, slug),
        "body": body,
        "prev": prev_link,
        "next": next_link,
        "improve": html.escape(site["improve"]),
        "edit_url": f"{REPO}/edit/main/docs/site/content/{lang}/{slug}.md",
        "download": html.escape(site["download"]),
        "source": html.escape(site["source"]),
        "repo": REPO,
        "footer": html.escape(site["footer"]),
        "paypal": html.escape(site["paypal"]),
        "paypal_url": PAYPAL_URL,
        "sponsors": html.escape(site["sponsors"]),
        "sponsors_url": sponsors.URL,
        "kofi": html.escape(site["kofi"]),
        "kofi_url": KOFI_URL,
        **(more or {}),
    }
    out = template
    for key, value in values.items():
        out = out.replace("{{" + key + "}}", value)
    return out


def root_index(base: str = "", redirect: bool = True, description: str = "") -> str:
    """The entry page: picks the language of the browser, else lists them.
    The 404 page uses it with absolute paths and without the redirect (and
    without canonical and alternates: it is no page of its own)."""
    seo = ""
    if redirect:
        seo = (
            f'<meta name="description" content="{html.escape(description)}">\n'
            f'<link rel="canonical" href="{BASE_URL}">\n'
            + "\n".join(f'<link rel="alternate" hreflang="{c}" href="{u}">' for c, u in alternates_of("index"))
            + "\n"
        )
    links = "".join(
        f'<li><a href="{base}{code}/index.html" lang="{code}" hreflang="{code}">{html.escape(name)}</a></li>'
        for code, name in LANGUAGES
    )
    codes = json.dumps([code for code, _ in LANGUAGES])
    script = f"""<script>
(function () {{
  var codes = {codes};
  var wanted = (navigator.languages || [navigator.language || "en"]);
  for (var i = 0; i < wanted.length; i++) {{
    var code = String(wanted[i]).toLowerCase().split("-")[0];
    if (codes.indexOf(code) >= 0) {{ location.replace(code + "/index.html"); return; }}
  }}
  location.replace("en/index.html");
}})();
</script>
""" if redirect else ""
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Caruspex</title>
{seo}<link rel="icon" href="{base}img/logo-64.png">
<link rel="stylesheet" href="{base}style.css">
{script}</head>
<body class="chooser">
<main>
<img src="{base}img/logo.png" alt="" width="96" height="96">
<h1>Caruspex</h1>
<ul class="language-list">{links}</ul>
</main>
</body>
</html>
"""


def security_txt(now: datetime.datetime) -> str:
    """RFC 9116. The project site lives below /Caruspex/ on github.io, not at
    the root of the origin where the RFC wants the file, so scanners that
    only look at the root miss it; it still names the contact and the policy
    for anyone who looks here. Expires is half a year after the build (the
    RFC asks for less than a year); pages.yml rebuilds the site every month."""
    expires = (now + datetime.timedelta(days=183)).strftime("%Y-%m-%dT00:00:00Z")
    return (
        f"Contact: {REPO}/security/advisories/new\n"
        f"Expires: {expires}\n"
        f"Policy: {REPO}/blob/main/SECURITY.md\n"
        "Preferred-Languages: en, de\n"
        f"Canonical: {BASE_URL}.well-known/security.txt\n"
    )


# --- Build ---------------------------------------------------------------------------------


def app_language_count() -> int:
    """Languages with every text of the app: German and English in the code, the
    others in translations/: a folder each, or a table such as zh-Hant.txt, from
    which the build makes traditional Chinese. The site has fewer, so its own
    count says nothing. A folder with a language.json is a later language whose
    missing texts show in English, and does not count."""
    folder = os.path.join(ROOT, "translations")
    return 2 + sum(name != "source" and (name.endswith(".txt") or os.path.isdir(os.path.join(folder, name)))
                   and not os.path.exists(os.path.join(folder, name, "language.json"))
                   for name in os.listdir(folder))


def reach_problems(where: str, text: str, languages: int, problems: Problems, systems: bool = True) -> None:
    """The lines that say how many languages the app speaks and where it runs."""
    if not re.search(rf"(?<!\d){languages}(?!\d)", text):
        problems.add(where, f"the number of languages of the app ({languages}) is missing or out of date")
    for system in ("Windows", "Linux", "macOS", "Android"):
        if systems and system not in text:
            problems.add(where, f"{system} is missing in the line about where the app runs")


def text_problems(where: str, text: str, problems: Problems) -> None:
    for dash in LONG_DASHES:
        if dash in text:
            problems.add(where, f"long dash U+{ord(dash):04X}, use a comma, a colon or a hyphen")
    for word in ("TODO", "FIXME", "XXX"):
        if re.search(rf"\b{word}\b", text):
            problems.add(where, f"placeholder '{word}' left over")


# Pages with a text from tools/readme_blocks.json, and the marker for it.
MARKERS = {"index": ("start", "tested-cars"), "faq": ("tested-cars",), "interfaces": ("tested",)}


def shared_text(lang: str, marker: str) -> str:
    """The text for a {{marker}} in the content of one language."""
    if marker == "start":
        return start_steps(lang)
    with open(BLOCKS, encoding="utf-8") as f:
        texts = json.load(f)[lang]
    if marker == "tested-cars":
        return tested.sentence(texts["tested_words"])
    heading, rest = tested_text(texts).split("\n", 1)
    return heading + " {#tested}\n" + rest


def start_steps(lang: str) -> str:
    """The three steps for a new visitor, the same text as in the READMEs
    (tools/readme_blocks.json). The button at the top leads there."""
    with open(BLOCKS, encoding="utf-8") as f:
        text = json.load(f)[lang]["start"]
    heading, rest = text.split("\n", 1)
    return heading + " {#start}\n" + re.sub(r"\{site\}/([a-z0-9-]+)\.html", r"\1.md", rest)


def build(out: str) -> Problems:
    problems = Problems()
    template = open(TEMPLATE, encoding="utf-8").read()
    home_template = open(HOME, encoding="utf-8").read()
    home_words = load_json(HOME_WORDS)
    text_problems("home.json", json.dumps(home_words, ensure_ascii=False), problems)
    for code, _ in LANGUAGES:
        for key in home_words["en"]:
            if not home_words.get(code, {}).get(key, "").strip():
                problems.add(f"home.json [{code}]", f"'{key}' is missing")
    release = version()
    thanked = sponsors.load()
    app_languages = app_language_count()
    built: list[str] = []  # languages whose pages were written
    root_description = ""
    if os.path.isdir(out):
        shutil.rmtree(out)
    os.makedirs(out)

    expected = {f"{slug}.md" for slug in PAGES} | {"_site.json"}
    for code, _ in LANGUAGES:
        folder = os.path.join(CONTENT, code)
        if not os.path.isdir(folder):
            problems.add(f"content/{code}", "the language is missing")
            continue
        for name in sorted(set(os.listdir(folder)) - expected):
            problems.add(f"content/{code}/{name}", "not a page of the site (see PAGES in build.py)")

    for code, _ in LANGUAGES:
        folder = os.path.join(CONTENT, code)
        if not os.path.isdir(folder):
            continue
        site = load_site(code, problems)
        text_problems(f"content/{code}/_site.json", json.dumps(site, ensure_ascii=False), problems)
        reach_problems(f"content/{code}/_site.json, 'tagline'", site.get("tagline", ""), app_languages, problems)
        rendered: dict[str, Page] = {}
        bodies: dict[str, str] = {}
        for slug in PAGES:
            path = os.path.join(folder, f"{slug}.md")
            if not os.path.isfile(path):
                problems.add(f"content/{code}/{slug}.md", "the page is missing")
                continue
            text = open(path, encoding="utf-8").read()
            for marker in MARKERS.get(slug, ()):
                token = "{{" + marker + "}}"
                if token not in text:
                    problems.add(f"content/{code}/{slug}.md", f"the marker {token} is missing")
                text = text.replace(token, shared_text(code, marker))
            page = Page(code, slug, problems)
            if not text.startswith("# "):
                problems.add(page.where, "must start with '# ' and the page title")
            text_problems(page.where, text, problems)
            if slug == "index":
                # The first paragraph says it, not a mention further down.
                reach_problems(page.where, text.split("\n\n")[1], app_languages, problems)
            elif slug == "first-steps":
                reach_problems(page.where, text, app_languages, problems, systems=False)
            bodies[slug] = page.render(text)
            if slug == "iphone":
                # The line that is nothing but the invitation becomes a button.
                bodies[slug] = re.sub(r'<p><a (href="https://testflight\.apple\.com/[^>]*)>([^<]*)</a></p>',
                                      r'<p class="go"><a class="button" \1>\2</a></p>', bodies[slug])
            rendered[slug] = page
        if len(rendered) != len(PAGES) or any(not site.get(k) for k in SITE_KEYS):
            continue
        titles = {slug: page.title for slug, page in rendered.items()}
        for slug, page in rendered.items():
            for target, anchor in page.links:
                if target not in rendered:
                    problems.add(page.where, f"link to the unknown page '{target}.md'")
                elif anchor and anchor not in rendered[target].anchors:
                    problems.add(page.where, f"link to '{target}.md#{anchor}', the anchor does not exist")
            for image in page.images:
                if not os.path.isfile(os.path.join(DOCS, image)):
                    problems.add(page.where, f"image '{image}' is not in docs/")
        os.makedirs(os.path.join(out, code))
        for slug in PAGES:
            description = page_description(rendered[slug], site)
            with open(os.path.join(out, code, f"{slug}.html"), "w", encoding="utf-8", newline="\n") as f:
                if slug == "index":
                    more = home(code, site, titles, bodies[slug], bodies["iphone"], thanked, problems)
                    f.write(page_html(home_template, code, slug, site, titles, "", description, release, more))
                else:
                    f.write(page_html(template, code, slug, site, titles, bodies[slug], description, release))
        built.append(code)
        if code == "en":
            root_description = page_description(rendered["index"], site)

    # Screenshots (English in img/, other languages in img/<code>/ where docs/<code>/ has them).
    os.makedirs(os.path.join(out, "img"))
    for name in sorted(os.listdir(DOCS)):
        source = os.path.join(DOCS, name)
        if name.endswith(".png") and os.path.isfile(source):
            copy_screenshot(source, os.path.join(out, "img", name))
        elif os.path.isdir(source) and name in dict(LANGUAGES):
            os.makedirs(os.path.join(out, "img", name))
            for image in sorted(os.listdir(source)):
                if image.endswith(".png"):
                    copy_screenshot(os.path.join(source, image), os.path.join(out, "img", name, image))
    shutil.copyfile(os.path.join(ROOT, "resources", "icons", "caruspex.png"), os.path.join(out, "img", "logo.png"))
    shutil.copyfile(os.path.join(HERE, "logo-64.png"), os.path.join(out, "img", "logo-64.png"))
    for name in ("style.css", "home.css", "home.js"):
        shutil.copyfile(os.path.join(HERE, name), os.path.join(out, name))
    os.makedirs(os.path.join(out, "fonts"))
    for name in ("PlusJakartaSans-ExtraBold.ttf", "OFL-PlusJakartaSans.txt"):
        shutil.copyfile(os.path.join(ROOT, "resources", "fonts", name), os.path.join(out, "fonts", name))
    sponsors.write(out, thanked)
    fuel_prices.test()
    if os.environ.get("FUEL_PRICES"):
        with open(os.path.join(out, fuel_prices.NAME), "w", encoding="utf-8", newline="\n") as f:
            f.write(fuel_prices.text(fuel_prices.load()))
    os.makedirs(os.path.join(out, "car"))
    for name in CAR_LAYERS:
        shutil.copyfile(os.path.join(CAR, f"{name}.webp"), os.path.join(out, "car", f"{name}.webp"))
    with open(os.path.join(out, "index.html"), "w", encoding="utf-8", newline="\n") as f:
        f.write(root_index(description=root_description))
    with open(os.path.join(out, "404.html"), "w", encoding="utf-8", newline="\n") as f:
        f.write(root_index("/Caruspex/", redirect=False))
    # No Jekyll on GitHub Pages: the files are served as they are.
    open(os.path.join(out, ".nojekyll"), "w").close()
    os.makedirs(os.path.join(out, ".well-known"))
    with open(os.path.join(out, ".well-known", "security.txt"), "w", encoding="utf-8", newline="\n") as f:
        f.write(security_txt(datetime.datetime.now(datetime.timezone.utc)))
    # Proves to Google Search Console that this site belongs to the project, so
    # the sitemap can be submitted there. It must stay, or the proof lapses.
    with open(os.path.join(out, SEARCH_CONSOLE), "w", encoding="utf-8", newline="\n") as f:
        f.write(f"google-site-verification: {SEARCH_CONSOLE}")
    # The documentation pages for search engines; dtc_build.py adds its
    # sitemaps to the index. robots.txt is left out on purpose: crawlers only
    # read it at the root of the host (senseiissei.github.io/robots.txt),
    # which this project site does not control.
    entries = [sitemap_entry(BASE_URL, alternates_of("index"))]
    for slug in PAGES:
        alternates = alternates_of(slug)
        entries += [sitemap_entry(f"{BASE_URL}{code}/{slug}.html", alternates) for code in built]
    write_sitemap_index(out, write_sitemaps(out, "sitemap-docs", entries))
    return problems


def main() -> int:
    arguments = sys.argv[1:]
    check = "--check" in arguments
    out = os.path.join(ROOT, "target", "docs-site")
    if "--out" in arguments:
        out = os.path.abspath(arguments[arguments.index("--out") + 1])
    problems = build(out)
    for item in problems.items:
        print(item, file=sys.stderr)
    files = sum(len(names) for _, _, names in os.walk(out))
    if problems.items:
        print(f"{len(problems.items)} problem(s) in the documentation", file=sys.stderr)
        if check:
            return 1
    print(f"documentation written to {out} ({files} files, {len(LANGUAGES)} languages, {len(PAGES)} pages each)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
