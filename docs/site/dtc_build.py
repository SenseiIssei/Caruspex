"""Builds the open fault code database pages and Caruspex Web into the site.

    cargo run --release -p caruspex-dtc -- --export target/dtc-json
    cargo rustc -p caruspex-web --lib --crate-type cdylib --target wasm32-unknown-unknown --profile wasm -- -C link-arg=-zstack-size=65536
    py -I docs/site/build.py
    py -I docs/site/dtc_build.py                    adds to target/docs-site
    py -I docs/site/dtc_build.py --out DIR          another site folder
    py -I docs/site/dtc_build.py --codes all        a page for every code (default: only
                                                    codes with two sources, see WEB-PLAN.md)
    py -I docs/site/dtc_build.py --langs en,de      only these languages
    py -I docs/site/dtc_build.py --check            fail on any problem (CI)

Only the Python standard library, like build.py. Run it after build.py: it
writes into the same folder and leaves the documentation pages alone.

What it writes, per language <l>:
    <l>/dtc/index.html          all blocks (P00, P01, ...) with their codes
    <l>/dtc/<block>.html        the codes of one block, for crawlers and people
    <l>/dtc/<code>.html         one page per code: meaning, urgency, may I keep
                                driving, causes, checks, cost, read it yourself
    dtc-data/<l>.json           the whole database of the language (download)
    dtc-data/<l>/<block>.json   small pieces for Caruspex Web
    sitemap-<l>.xml.gz          code pages of the language, with hreflang
                                alternates, gzipped (split into
                                sitemap-<l>-1.xml.gz ... if it outgrows the
                                limits of one file)
and once:
    sitemap.xml                 index of sitemap-docs.xml (build.py) and the
                                language sitemaps
    dtc.css                     the few rules the code pages add to style.css
    web/                        Caruspex Web (docs/site/web plus the wasm core)

The frame texts come from docs/site/content/<l>/_site.json (shared with the
documentation) and docs/site/dtc/strings.json (only for these pages and the
web app). The code texts come from the export of `dtc --export`: generic SAE
J2012 / ISO 15031-6 codes with the project's own texts, nothing else.
"""

from __future__ import annotations

import glob
import html
import json
import math
import os
import re
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(ROOT, "tools"))

from build import (  # noqa: E402
    BASE_URL,
    DESCRIPTION_WIDTH,
    LONG_DASHES,
    REPO,
    RTL,
    clip,
    social,
    sitemap_entry,
    text_width,
    write_sitemap_index,
    write_sitemaps,
)
from readme_languages import LANGUAGES  # noqa: E402

STRINGS = os.path.join(HERE, "dtc", "strings.json")
CSS = os.path.join(HERE, "dtc", "dtc.css")
WEB = os.path.join(HERE, "web")
WASM = os.path.join(ROOT, "target", "wasm32-unknown-unknown", "wasm", "caruspex_web.wasm")
PAYPAL = "https://paypal.me/DevMercySF"
KOFI = "https://ko-fi.com/senseiissei"
SPONSORS = "https://github.com/sponsors/SenseiIssei"

# Keys every language needs in strings.json.
KEYS = [
    "index_title", "index_intro", "search_label", "search_placeholder", "search_button",
    "not_found", "group_P", "group_C", "group_B", "group_U", "block", "count", "check_yourself",
    "cost", "generic_note", "read_title", "read_app", "read_web", "download_db", "all_codes",
    "kofi", "paypal_link", "kofi_link", "docs", "meaning",
    "web_title", "web_intro", "web_unsupported", "web_4runner", "connect_usb", "connect_ble", "connecting",
    "connected", "read", "reading", "clear_confirm", "cleared", "clear_failed", "no_adapter",
    "no_car", "mil_on", "mil_off", "faults_found", "ecu_other", "log", "privacy", "prototype",
    "more_app", "details", "unknown_code", "kind",
    "causes", "keep_driving", "urgency", "area", "clear", "disconnect", "demo", "demo_connected",
    "code_title", "related",
]

# How many related codes a code page links to.
RELATED = 6


class Problems:
    def __init__(self) -> None:
        self.items: list[str] = []

    def add(self, where: str, message: str) -> None:
        self.items.append(f"{where}: {message}")


def esc(text: str) -> str:
    return html.escape(text, quote=True)


def fill(template: str, **values: object) -> str:
    for key, value in values.items():
        template = template.replace("{" + key + "}", str(value))
    return template


def block_of(code: str) -> str:
    return code[:3]


def description(code: str, text: str, causes_label: str, causes: list[str], urgency: str, level: str,
                advice: str) -> str:
    """Meta description: code and meaning, as many causes as fit, the
    urgency, then advice, all in about DESCRIPTION_WIDTH columns."""
    out = f"{code}: {text.rstrip('.')}."
    picked: list[str] = []
    for cause in causes:
        trial = f"{out} {causes_label}: {'; '.join(picked + [cause.rstrip('.')])}."
        if text_width(trial) > DESCRIPTION_WIDTH:
            break
        picked.append(cause.rstrip("."))
    if picked:
        out = f"{out} {causes_label}: {'; '.join(picked)}."
    if text_width(f"{out} {urgency}: {level}.") <= DESCRIPTION_WIDTH:
        out = f"{out} {urgency}: {level}."
    rest = DESCRIPTION_WIDTH - text_width(out) - 1
    if rest > 20 and advice:
        out = f"{out} {clip(advice, rest)}"
    return clip(out, DESCRIPTION_WIDTH)


class Lang:
    """Everything one language needs: frame words, labels and the codes."""

    def __init__(self, code: str, name: str, data: dict, strings: dict, site: dict) -> None:
        self.code = code
        self.name = name
        self.s = strings
        self.site = site
        self.labels = data["labels"]
        self.severity = data["severity"]
        self.cost_hint = data["cost"]
        self.one_source = data["oneSource"]
        self.causes_note = data["causesNote"]
        table = data["strings"]
        self.table = table
        self.raw = {row[0]: row for row in data["codes"]}
        self.rows: list[dict] = []
        for c, text, sev, area, advice, causes, checks, cost, flags in data["codes"]:
            self.rows.append({
                "code": c, "text": text, "sev": sev, "area": table[area], "advice": table[advice],
                "causes": [table[i] for i in causes], "checks": [table[i] for i in checks],
                "cost": cost, "single": bool(flags & 1), "kind": bool(flags & 4),
            })

    @property
    def dir(self) -> str:
        return "rtl" if self.code in RTL else "ltr"


def head(lang: Lang, title: str, desc: str, path: str, depth: str, langs: list[str], extra: str = "") -> str:
    alternates = "".join(
        f'<link rel="alternate" hreflang="{c}" href="{BASE_URL}{c}/{path}">' for c in langs
    )
    if "en" in langs:
        alternates += f'<link rel="alternate" hreflang="x-default" href="{BASE_URL}en/{path}">'
    url = f"{BASE_URL}{lang.code}/{path}"
    html_lang = "zh-Hans" if lang.code == "zh" else lang.code  # as in build.py
    return (
        f'<!doctype html><html lang="{html_lang}" dir="{lang.dir}"><head><meta charset="utf-8">'
        f'<meta name="viewport" content="width=device-width, initial-scale=1">'
        f"<title>{esc(title)}</title>"
        f'<meta name="description" content="{esc(desc)}">'
        f'<link rel="canonical" href="{url}">{alternates}{social(lang.code, title, desc, url)}'
        f'<link rel="icon" href="{depth}img/logo-64.png">'
        f'<link rel="stylesheet" href="{depth}style.css"><link rel="stylesheet" href="{depth}dtc.css">'
        f"{extra}</head><body>"
    )


def top(lang: Lang, depth: str) -> str:
    s, site = lang.s, lang.site
    return (
        f'<header class="top"><a class="brand" href="../index.html">'
        f'<img src="{depth}img/logo-64.png" alt="" width="32" height="32"><span>Caruspex</span></a>'
        f'<nav class="top-links"><a class="wide" href="../first-steps.html">{esc(s["docs"])}</a>'
        f'<a href="index.html">{esc(s["index_title"])}</a>'
        f'<a class="button" href="../index.html#start">{esc(site["download"])}</a></nav></header>'
    )


def bottom(lang: Lang, depth: str) -> str:
    s = lang.s
    return (
        f'<aside class="kofi"><p>{esc(s["kofi"])} '
        f'<a href="{PAYPAL}" rel="noopener">{esc(s["paypal_link"])}</a> \u00b7 '
        f'<a href="{SPONSORS}" rel="noopener">{esc(lang.site["sponsors"])}</a> \u00b7 '
        f'<a href="{KOFI}" rel="noopener">{esc(s["kofi_link"])}</a></p></aside>'
        f'</main><footer>{esc(lang.site["footer"])} '
        f'<a href="{depth}dtc-data/{lang.code}.json">{esc(s["download_db"])}</a></footer></body></html>'
    )


def related_codes(english: list[dict], paged: set[str]) -> dict[str, list[str]]:
    """For every code with a page, up to RELATED other codes with a page that
    mean nearly the same: P0420 (catalyst, bank 1) leads to P0430 (bank 2) and
    P0422. Scored on the English texts, so every language links the same codes:
    shared words weighted by how rare they are (numbers dropped, so "bank 1"
    and "bank 2" match), a little extra for the same area, the nearer code
    first on a tie. The previous and next code are left out, the pager has them.
    Gaps are filled with the nearest codes of the same area."""
    rows = [r for r in english if r["code"] in paged]
    words = []
    for r in rows:
        w = "".join(c.lower() if c.isalpha() else " " for c in r["text"]).split()
        words.append(set(w))
    df: dict[str, int] = {}
    for ws in words:
        for w in ws:
            df[w] = df.get(w, 0) + 1
    n = len(rows)
    idf = {w: math.log(n / c) for w, c in df.items()}
    rare: dict[str, list[int]] = {}
    for i, ws in enumerate(words):
        for w in ws:
            if df[w] <= n // 10:
                rare.setdefault(w, []).append(i)
    by_area: dict[str, list[int]] = {}
    for i, r in enumerate(rows):
        by_area.setdefault(r["area"], []).append(i)
    pos = {i: k for idx in by_area.values() for k, i in enumerate(idx)}
    out: dict[str, list[str]] = {}
    for i, r in enumerate(rows):
        cands = {j for w in words[i] if w in rare for j in rare[w]} - {i - 1, i, i + 1}
        scored = []
        for j in cands:
            shared = words[i] & words[j]
            score = sum(idf[w] for w in shared) / (sum(idf[w] for w in words[i] | words[j]) or 1)
            if rows[j]["area"] == r["area"]:
                score += 0.1
            scored.append((-score, abs(j - i), j))
        scored.sort()
        pick = [j for neg, _, j in scored if -neg >= 0.35][:RELATED]
        idx, k = by_area[r["area"]], pos[i]
        step = 1
        while len(pick) < RELATED and (k - step >= 0 or k + step < len(idx)):
            for kk in (k - step, k + step):
                if 0 <= kk < len(idx):
                    j = idx[kk]
                    if abs(j - i) > 1 and j not in pick and len(pick) < RELATED:
                        pick.append(j)
            step += 1
        out[r["code"]] = [rows[j]["code"] for j in sorted(pick)]
    return out


def code_page(lang: Lang, row: dict, prev: dict | None, nxt: dict | None, langs: list[str],
              related: list[dict] | None = None) -> str:
    s, labels = lang.s, lang.labels
    code, text = row["code"], row["text"]
    level = lang.severity[row["sev"]]
    # The words people search with: "P0420 code", "Fehlercode P0420", ...
    title = fill(s["code_title"], code=code, text=text)
    desc = description(code, text, s["causes"], row["causes"], s["urgency"], level, row["advice"])
    ld = json.dumps({
        "@context": "https://schema.org", "@type": "DefinedTerm", "name": code, "description": text,
        "inDefinedTermSet": f"{BASE_URL}{lang.code}/dtc/index.html", "inLanguage": lang.code,
    }, ensure_ascii=False).replace("</", "<\\/")
    out = [head(lang, title, desc, f"dtc/{code}.html", "../../", langs,
                f'<script type="application/ld+json">{ld}</script>')]
    out.append(top(lang, "../../"))
    out.append('<main id="content" class="dtc">')
    out.append(
        f'<nav class="crumbs"><a href="index.html">{esc(s["all_codes"])}</a> / '
        f'<a href="{block_of(code)}.html">{esc(fill(s["block"], first=block_of(code) + "00", last=block_of(code) + "FF"))}</a></nav>'
    )
    out.append(f'<h1><span class="code">{code}</span> {esc(text)}</h1>')
    out.append(
        f'<p class="facts"><span class="sev sev{row["sev"]}">{esc(s["urgency"])}: {esc(level)}</span>'
        f'<span>{esc(s["area"])}: {esc(row["area"])}</span></p>'
    )
    if row["single"]:
        out.append(f'<p class="note">{esc(lang.one_source)}</p>')
    out.append(f'<h2>{esc(s["keep_driving"])}</h2><p>{esc(row["advice"])}</p>')
    if row["causes"]:
        out.append(f'<h2>{esc(s["causes"])}</h2><ol>')
        out.extend(f"<li>{esc(c)}</li>" for c in row["causes"])
        out.append("</ol>")
        if row["kind"]:
            out.append(f'<p class="note">{esc(lang.causes_note)}</p>')
    if row["checks"]:
        out.append(f'<h2>{esc(s["check_yourself"])}</h2><ul>')
        out.extend(f"<li>{esc(c)}</li>" for c in row["checks"])
        out.append("</ul>")
    hint = lang.cost_hint[row["cost"]]
    if hint:
        out.append(f'<h2>{esc(s["cost"])}</h2><p>{esc(hint)}</p>')
    out.append(f'<p class="muted">{esc(s["generic_note"])}</p>')
    out.append(
        f'<section class="read"><h2>{esc(s["read_title"])}</h2><ul>'
        f'<li><a href="../../web/index.html?lang={lang.code}">{esc(s["read_web"])}</a></li>'
        f'<li><a href="{REPO}/releases/latest">{esc(s["read_app"])}</a></li></ul></section>'
    )
    if related:
        out.append(f'<section class="related"><h2>{esc(s["related"])}</h2><ul class="codes">')
        out.extend(
            f'<li><a href="{r["code"]}.html"><span class="code">{r["code"]}</span> {esc(r["text"])}</a></li>'
            for r in related
        )
        out.append("</ul></section>")
    pager = []
    if prev:
        pager.append(f'<a class="prev" href="{prev["code"]}.html"><span>{esc(lang.site["previous"])}</span>{prev["code"]}</a>')
    if nxt:
        pager.append(f'<a class="next" href="{nxt["code"]}.html"><span>{esc(lang.site["next"])}</span>{nxt["code"]}</a>')
    out.append(f'<nav class="pager">{"".join(pager)}</nav>')
    out.append(bottom(lang, "../../"))
    return "".join(out)


def search_form(lang: Lang) -> str:
    s = lang.s
    # The page of a code is <code>.html next to this one; a code that is not
    # in the database ends on the 404 page, so the form needs no list.
    return (
        f'<form class="search" onsubmit="var c=this.c.value.replace(/\\s+/g,\'\').toUpperCase();'
        f'if(/^[PCBU][0-3][0-9A-F]{{3}}$/.test(c)){{location.href=c+\'.html\'}}else{{this.querySelector(\'.miss\').hidden=false}}return false">'
        f'<label for="c">{esc(s["search_label"])}</label>'
        f'<input id="c" name="c" placeholder="{esc(s["search_placeholder"])}" autocomplete="off" maxlength="8" dir="ltr">'
        f'<button>{esc(s["search_button"])}</button><p class="miss" hidden>{esc(s["unknown_code"])}</p></form>'
    )


def index_page(lang: Lang, blocks: dict[str, list[dict]], langs: list[str]) -> str:
    s = lang.s
    total = sum(len(v) for v in blocks.values())
    title = f'{s["index_title"]} | Caruspex'
    intro = fill(s["index_intro"], n=f"{total:,}".replace(",", " "))
    out = [head(lang, title, intro, "dtc/index.html", "../../", langs), top(lang, "../../")]
    out.append(f'<main id="content" class="dtc"><h1>{esc(s["index_title"])}</h1><p>{esc(intro)}</p>')
    out.append(search_form(lang))
    for letter in "PCBU":
        names = [b for b in blocks if b[0] == letter]
        if not names:
            continue
        out.append(f'<h2>{esc(s["group_" + letter])}</h2><ul class="blocks">')
        for b in names:
            label = fill(s["block"], first=b + "00", last=b + "FF")
            out.append(
                f'<li><a href="{b}.html">{esc(label)}</a> <span class="muted">{esc(fill(s["count"], n=len(blocks[b])))}</span></li>'
            )
        out.append("</ul>")
    out.append(
        f'<section class="read"><h2>{esc(s["read_title"])}</h2><ul>'
        f'<li><a href="../../web/index.html?lang={lang.code}">{esc(s["read_web"])}</a></li>'
        f'<li><a href="{REPO}/releases/latest">{esc(s["read_app"])}</a></li>'
        f'<li><a href="../../dtc-data/{lang.code}.json">{esc(s["download_db"])}</a></li></ul></section>'
    )
    out.append(bottom(lang, "../../"))
    return "".join(out)


def block_page(lang: Lang, block: str, rows: list[dict], langs: list[str]) -> str:
    s = lang.s
    label = fill(s["block"], first=block + "00", last=block + "FF")
    title = f'{label} | {s["index_title"]}'
    desc = f'{s["index_title"]}: {label}. ' + ", ".join(r["code"] for r in rows[:12])
    out = [head(lang, title, desc, f"dtc/{block}.html", "../../", langs), top(lang, "../../")]
    out.append(
        f'<main id="content" class="dtc"><nav class="crumbs"><a href="index.html">{esc(s["all_codes"])}</a></nav>'
        f"<h1>{esc(label)}</h1><ul class=\"codes\">"
    )
    for r in rows:
        out.append(f'<li><a href="{r["code"]}.html"><span class="code">{r["code"]}</span> {esc(r["text"])}</a></li>')
    out.append("</ul>")
    out.append(bottom(lang, "../../"))
    return "".join(out)


def shard(lang: Lang, rows: list[dict], paged: set[str]) -> str:
    """One block for the web app: code -> [text, severity, area, advice,
    causes, checks, cost, flags], the texts of area, advice, causes and
    checks as numbers into strings.json of the language. Flags: 1 meaning
    from one source, 2 the code has a page of its own."""
    data = {}
    for r in rows:
        raw = list(lang.raw[r["code"]][1:])
        raw[-1] = (raw[-1] & 1) | (2 if r["code"] in paged else 0)
        data[r["code"]] = raw
    return json.dumps(data, ensure_ascii=False, separators=(",", ":"))


def write(path: str, text: str) -> int:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    data = text.encode("utf-8")
    with open(path, "wb") as f:
        f.write(data)
    return len(data)


def alternates_of(path: str, langs: list[str]) -> list[tuple[str, str]]:
    """hreflang -> URL of a code page in every built language, x-default English (as in head())."""
    pairs = [(c, f"{BASE_URL}{c}/{path}") for c in langs]
    if "en" in langs:
        pairs.append(("x-default", f"{BASE_URL}en/{path}"))
    return pairs


def web_head(index: str) -> str:
    """Canonical URL and Open Graph tags for Caruspex Web (one page, its
    language comes from ?lang=, so English is the canonical one)."""
    url = f"{BASE_URL}web/index.html"
    title = "Caruspex Web"
    found = re.search(r'<meta name="description" content="([^"]*)">', index)
    desc = html.unescape(found.group(1)) if found else title
    return index.replace("</head>", f'<link rel="canonical" href="{url}">{social("en", title, desc, url)}\n</head>', 1)


def web_app(out: str, problems: Problems, strings: dict, langs: list[str], labels: dict) -> int:
    """Copies Caruspex Web and its wasm core, with the texts it needs per language."""
    target = os.path.join(out, "web")
    if os.path.isdir(target):
        shutil.rmtree(target)
    shutil.copytree(WEB, target)
    index = os.path.join(target, "index.html")
    write(index, web_head(open(index, encoding="utf-8").read()))
    if os.path.isfile(WASM):
        shutil.copyfile(WASM, os.path.join(target, "caruspex_web.wasm"))
    else:
        problems.add("web", f"{os.path.relpath(WASM, ROOT)} is missing, build the wasm core first")
    names = dict(LANGUAGES)
    for code in langs:
        entry = {k: v for k, v in strings[code].items()}
        entry.update({"L:" + k: v for k, v in labels.get(code, {}).items()})
        entry["_name"] = names[code]
        write(os.path.join(target, "i18n", f"{code}.json"), json.dumps(entry, ensure_ascii=False, separators=(",", ":")))
    write(os.path.join(target, "i18n", "languages.json"),
          json.dumps([[c, names[c]] for c in langs], ensure_ascii=False, separators=(",", ":")))
    return sum(len(f) for _, _, f in os.walk(target))


def build(out: str, json_dir: str, only_confirmed: bool, wanted: list[str] | None) -> tuple[Problems, dict]:
    problems = Problems()
    strings = json.load(open(STRINGS, encoding="utf-8"))
    names = dict(LANGUAGES)
    langs = [c for c, _ in LANGUAGES if wanted is None or c in wanted]
    stats = {"pages": 0, "bytes": 0, "codes": 0, "shard_bytes": 0, "db_bytes": 0}
    labels_by_lang = {}
    sitemaps: list[str] = []
    for code in langs:
        missing = [k for k in KEYS if not strings.get(code, {}).get(k)]
        if missing:
            problems.add(f"dtc/strings.json [{code}]", "missing " + ", ".join(missing))
        for key, value in strings.get(code, {}).items():
            if any(d in value for d in LONG_DASHES):
                problems.add(f"dtc/strings.json [{code}] {key}", "long dash, use a comma, a colon or a hyphen")
            if key not in KEYS:
                problems.add(f"dtc/strings.json [{code}] {key}", "unknown key")
    if problems.items:
        return problems, stats

    related: dict[str, list[str]] = {}
    en_path = os.path.join(json_dir, "en.json")
    if os.path.isfile(en_path):
        en = Lang("en", "English", json.load(open(en_path, encoding="utf-8")), strings.get("en", {}), {})
        related = related_codes(en.rows, {r["code"] for r in en.rows if not (only_confirmed and r["single"])})
    else:
        problems.add(en_path, "missing, the related codes are chosen from the English texts")

    if os.path.isdir(os.path.join(out, "dtc-data")):
        shutil.rmtree(os.path.join(out, "dtc-data"))
    for code in langs:
        path = os.path.join(json_dir, f"{code}.json")
        if not os.path.isfile(path):
            problems.add(path, "missing, run `dtc --export` first")
            continue
        data = json.load(open(path, encoding="utf-8"))
        site = json.load(open(os.path.join(HERE, "content", code, "_site.json"), encoding="utf-8"))
        lang = Lang(code, names[code], data, strings[code], site)
        labels_by_lang[code] = lang.labels
        rows = [r for r in lang.rows if not (only_confirmed and r["single"])]
        paged = {r["code"] for r in rows}
        stats["codes"] = len(rows)
        blocks: dict[str, list[dict]] = {}
        for r in rows:
            blocks.setdefault(block_of(r["code"]), []).append(r)
        # The web app gets every code, also those without a page.
        every: dict[str, list[dict]] = {}
        for r in lang.rows:
            every.setdefault(block_of(r["code"]), []).append(r)
        for b, brows in every.items():
            stats["shard_bytes"] += write(os.path.join(out, "dtc-data", code, f"{b}.json"), shard(lang, brows, paged))
        stats["shard_bytes"] += write(
            os.path.join(out, "dtc-data", code, "strings.json"),
            json.dumps({"strings": lang.table, "severity": lang.severity, "cost": lang.cost_hint,
                        "oneSource": lang.one_source, "causes": lang.s["causes"],
                        "causesNote": lang.causes_note}, ensure_ascii=False, separators=(",", ":")),
        )
        base = os.path.join(out, code, "dtc")
        if os.path.isdir(base):
            shutil.rmtree(base)
        by_code = {r["code"]: r for r in rows}
        for i, r in enumerate(rows):
            prev = rows[i - 1] if i > 0 else None
            nxt = rows[i + 1] if i + 1 < len(rows) else None
            stats["bytes"] += write(os.path.join(base, f'{r["code"]}.html'),
                                    code_page(lang, r, prev, nxt, langs,
                                              [by_code[c] for c in related.get(r["code"], []) if c in by_code]))
        for b, brows in blocks.items():
            stats["bytes"] += write(os.path.join(base, f"{b}.html"), block_page(lang, b, brows, langs))
        stats["bytes"] += write(os.path.join(base, "index.html"), index_page(lang, blocks, langs))
        stats["pages"] += len(rows) + len(blocks) + 1
        stats["db_bytes"] += os.path.getsize(path)
        shutil.copyfile(path, os.path.join(out, "dtc-data", f"{code}.json"))
        # The documentation pages are in sitemap-docs.xml (build.py).
        paths = ["dtc/index.html"] + [f"dtc/{b}.html" for b in blocks] + [f'dtc/{r["code"]}.html' for r in rows]
        entries = [sitemap_entry(f"{BASE_URL}{code}/{p}", alternates_of(p, langs)) for p in paths]
        if code == "en":
            entries.append(sitemap_entry(f"{BASE_URL}web/index.html", []))
        for name in glob.glob(os.path.join(out, f"sitemap-{code}.xml*")) + glob.glob(os.path.join(out, f"sitemap-{code}-*.xml*")):
            os.remove(name)
        sitemaps += write_sitemaps(out, f"sitemap-{code}", entries, packed=True)

    docs = sorted(os.path.basename(p) for p in glob.glob(os.path.join(out, "sitemap-docs*.xml")))
    if not docs:
        problems.add("sitemap-docs.xml", "missing, run docs/site/build.py first")
    write_sitemap_index(out, docs + sitemaps)
    shutil.copyfile(CSS, os.path.join(out, "dtc.css"))
    stats["web_files"] = web_app(out, problems, strings, langs, labels_by_lang)
    return problems, stats


def main() -> int:
    args = sys.argv[1:]

    def value(flag: str, default: str) -> str:
        return args[args.index(flag) + 1] if flag in args else default

    out = os.path.abspath(value("--out", os.path.join(ROOT, "target", "docs-site")))
    json_dir = os.path.abspath(value("--json", os.path.join(ROOT, "target", "dtc-json")))
    only_confirmed = value("--codes", "confirmed") == "confirmed"
    wanted = value("--langs", "").split(",") if "--langs" in args else None
    if not os.path.isdir(out):
        print(f"{out} does not exist, run docs/site/build.py first", file=sys.stderr)
        return 1
    problems, stats = build(out, json_dir, only_confirmed, wanted)
    for item in problems.items:
        print(item, file=sys.stderr)
    if problems.items and "--check" in args:
        return 1
    mb = 1024 * 1024
    print(
        f"fault code pages: {stats['pages']} pages ({stats['codes']} codes per language), "
        f"{stats['bytes'] / mb:.1f} MB; web app pieces {stats['shard_bytes'] / mb:.1f} MB; "
        f"database downloads {stats['db_bytes'] / mb:.1f} MB; written to {out}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
