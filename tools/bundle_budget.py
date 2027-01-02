"""Checks the size of the built interface against a budget.

    py -I tools/bundle_budget.py              after npm --prefix app run build
    py -I tools/bundle_budget.py --dist DIR   another build directory
    py -I tools/bundle_budget.py --demo --dist app/dist-demo   after npm --prefix app run build:demo

The interface loads one entry chunk at start (app/dist/index.html names it);
everything else comes later or never: three.js with the X-ray page, the
catalog of a language when it is chosen. The app build has no demo backend
at all: its fault code table and the core catalogs it needs are for a plain
browser only (`npm run dev`, `npm run build:demo`), inside the app the Rust
backend translates every fault code. The budgets below catch a big dependency
or a data file that slipped into the start or into the app, not a few
kilobytes. How to look at what is in a chunk is in docs/performance.md.
"""

from __future__ import annotations

import argparse
import glob
import gzip
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KB = 1024

# (what, raw bytes, gzip bytes). Measured on 20 November 2026 after the
# demo backend left the app build: the entry chunk 729 KB (232 KB gzip), its
# style sheet 89 KB, the largest lazy chunk (the X-ray scene with three.js)
# 651 KB, the largest language catalog (hi) 174 KB (48 KB gzip), en 90 KB.
# 754 KB (253 KB gzip) on 28 December 2026: it was 883 KB until the pages built
# when they are opened (`onDemand`, pages.tsx) also loaded their code then. A
# new page or dialog that the start does not need belongs into its own chunk.
# 783 KB on 31 December 2026, then 740 KB (249 KB gzip): the first-start assistant,
# the report preview and the share window load when they open.
# 612 KB (204 KB gzip) on 1 January 2027: the X-ray view loads when its page opens.
# 617 KB (207 KB gzip) the same day: fuel prices by country in the trip computer.
# 605.3 KB (203 KB gzip) on 1 January 2027 with main and the Garage backup loading when used;
# the limit leaves about 4 KB of room.
# Later on 1 January 2027, after merging main: 604 KB (203 KB gzip); the limit is 606 KB,
# about 2 KB of room.
# 621 KB (208 KB gzip) the same day: saved stand-ins and detected fuel sources
# of older versions are converted to chain stages when the Garage or a backup loads.
# 621 KB (209 KB gzip) the same day: the worker re-reads chained standard PIDs after a Garage chain change,
# and the Home tiles and gauges show a removed or switched-off value as missing.
# 600 KB (202 KB gzip) on 2 January 2027 with 54 more languages in the list: the page of all control units
# and the service, fill-up and manual car dialogs of the Garage load when they are opened.
# 603.1 KB (203 KB gzip) on 2 January 2027: #726 keeps imported definitions first in a chain and shows a stage off when its definition is off.
ENTRY_JS = ("the entry chunk", 605 * KB, 204 * KB)
ENTRY_CSS = ("the style sheet", 140 * KB, 30 * KB)
LAZY = ("a chunk loaded later", 900 * KB, 260 * KB)
# The demo build keeps its own larger chunks: the vehicle catalog 2098 KB, the
# demo backend 1168 KB and the core catalog of a language up to 1088 KB (hi),
# never part of the app.
LAZY_DEMO = ("a chunk of the demo build", 2400 * KB, 640 * KB)
# The interface catalog of one language, loaded at start and on a language
# switch. Core texts such as the fault code descriptions do not belong here,
# the backend translates them. 253 KB (68 KB gzip) for hi on 25 December 2026,
# after the pages of 0.33; its letters take three bytes each, and only the one
# chosen language is ever loaded. On 29 December 2026 the keys moved into the
# English catalog, once for all: 277 KB (75 KB gzip) became 239 KB (45 KB gzip)
# for hi, en is 123 KB (48 KB gzip).
# 290 KB (54 KB gzip) for hi on 2 January 2027, with the menu bar of macOS: the next
# page would not have fitted, and scripts of three bytes a letter should not be
# squeezed (Telugu had words run together for it). Only the chosen language is loaded.
# 339 KB for my later that day; written out in full it would have been 354 KB.
LANGUAGE = ("a language catalog", 400 * KB, 80 * KB)
# Every file of the build together, fonts and the language catalogs included;
# the app carries all of it inside its program file. 5082 KB (fonts 1166 KB,
# licences 502 KB); it was 19041 KB while the demo backend was part of it.
# 7185 KB on 24 December 2026: the texts of 17 languages (2600 KB) grew with
# every new page, only one of them is ever loaded. 7693 KB on 26 December, with
# Hebrew and what a fault was in the end. 6671 KB on 29 December, down from
# 7867 KB: catalogs without keys, and a smaller font for codes and values.
# 7428 KB on 1 January 2027: the new pages since then, last the names of the
# frequent manufacturer values in every language.
# 7488 KB on 2 January 2027: the menu bar of macOS, mostly its words in every language.
# 7519 KB later that day, without the later languages: the list of them and the
# small chunks of pages that load when they are opened.
TOTAL = ("the whole build", 7600 * KB, None)
# The demo build for a plain browser (build:demo) with the demo backend and a
# core catalog per language: 21837 KB, down from 29.4 MB since the English texts
# are in it once.
TOTAL_DEMO = ("the whole demo build", 24 * 1024 * KB, None)

# Modules that must never be part of the start: three.js, the catalogs and,
# in the demo build, the demo backend with its fault code table.
NOT_AT_START = re.compile(r"/assets/(mock|dtc|catalog|scene|core-)[-.]")
# Chunks of the demo backend, which the app build must not contain at all.
DEMO_ONLY = re.compile(r"^assets/(mock|dtc-brands|catalog|core-[A-Za-z]{2,4})-")
LANGUAGE_CHUNK = re.compile(r"^assets/[a-z]{2}-[\w-]+\.js$")
# The later languages (translations/<code>/language.json) are counted apart
# from the whole build: each one only has to keep to LANGUAGE, and no more than
# the chosen one is ever loaded.
EXTRA = sorted(os.path.basename(os.path.dirname(p)) for p in glob.glob(os.path.join(ROOT, "translations", "*", "language.json")))
EXTRA_CHUNK = re.compile(rf"^assets/(core-)?(?:{'|'.join(map(re.escape, EXTRA)) or '-'})-[\w-]{{8}}\.js$")


def gzipped(data: bytes) -> int:
    return len(gzip.compress(data, compresslevel=9))


def human(n: int) -> str:
    return f"{n / KB:.0f} KB"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dist", default=os.path.join(ROOT, "app", "dist"))
    parser.add_argument("--demo", action="store_true", help="the build of npm run build:demo")
    args = parser.parse_args()
    total_budget = TOTAL_DEMO if args.demo else TOTAL

    index = os.path.join(args.dist, "index.html")
    if not os.path.exists(index):
        print(f"bundle budget: {index} is missing, run `npm --prefix app run build` first.")
        return 1
    with open(index, encoding="utf-8") as f:
        html = f.read()
    entry = set(re.findall(r'(?:src|href)="/(assets/[^"]+\.(?:js|css))"', html))

    problems: list[str] = []
    for preloaded in re.findall(r'href="(/assets/[^"]+)"', html) + re.findall(r'src="(/assets/[^"]+)"', html):
        if NOT_AT_START.search(preloaded):
            problems.append(f"{preloaded} is loaded at start; it belongs in a chunk of its own (a dynamic import).")

    rows = []
    total = extra = 0
    for folder, _dirs, files in os.walk(args.dist):
        for name in files:
            path = os.path.join(folder, name)
            rel = os.path.relpath(path, args.dist).replace(os.sep, "/")
            if rel.endswith(".map"):
                continue  # source maps of a local analysis build are not shipped
            size = os.path.getsize(path)
            later = EXTRA_CHUNK.match(rel)
            if later:
                extra += size
            else:
                total += size
            if not args.demo and DEMO_ONLY.search(rel):
                problems.append(
                    f"{rel} belongs to the demo backend; the app build must not contain it (see app/src/api/index.ts)."
                )
            if not rel.endswith((".js", ".css")):
                continue
            with open(path, "rb") as f:
                data = f.read()
            if rel in entry:
                what = ENTRY_JS if rel.endswith(".js") else ENTRY_CSS
            elif LANGUAGE_CHUNK.match(rel) or (later and not later[1]):
                what = LANGUAGE
            else:
                what = LAZY_DEMO if args.demo else LAZY
            rows.append((rel, size, gzipped(data), what))

    for rel, size, packed, (what, raw_max, gzip_max) in sorted(rows, key=lambda r: -r[1]):
        if size > raw_max or (gzip_max is not None and packed > gzip_max):
            limit = human(raw_max) + (f" ({human(gzip_max)} gzip)" if gzip_max else "")
            problems.append(f"{rel} is {human(size)} ({human(packed)} gzip), {what} may have {limit}.")
    if total > total_budget[1]:
        problems.append(f"{total_budget[0]} is {human(total)}, the budget is {human(total_budget[1])}.")

    start = [r for r in rows if r[0] in entry]
    print("bundle budget: at start " + ", ".join(f"{r[0]} {human(r[1])} ({human(r[2])} gzip)" for r in start))
    largest = max((r for r in rows if r[0] not in entry), key=lambda r: r[1], default=None)
    if largest:
        print(f"bundle budget: largest later chunk {largest[0]} {human(largest[1])}, whole build {human(total)}")
    if extra:
        print(f"bundle budget: {len(EXTRA)} later languages {human(extra)}, counted apart")
    languages = [r for r in rows if r[3] is LANGUAGE]
    if languages:
        biggest = max(languages, key=lambda r: r[1])
        print(f"bundle budget: largest language catalog {biggest[0]} {human(biggest[1])} ({human(biggest[2])} gzip)")
    if problems:
        print("bundle budget exceeded:")
        for p in problems:
            print(f"  - {p}")
        print("If the growth is intended, raise the budget in tools/bundle_budget.py and say why in the pull request;")
        print("docs/performance.md describes how to see what a chunk contains.")
        return 1
    print("bundle budget: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
