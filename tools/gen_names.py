"""Chinese names of car models for the vehicle search, from Wikidata (CC0).

In China a car is called by its Chinese name: the Golf is 高尔夫, the BYD Qin
is 秦. The catalogue (data/vehicles/) keeps the Latin names, so the search
translates a query with the table this tool makes.

    py -I tools/gen_names.py --fetch      query Wikidata and Unicode, keep the answers in .cache/wikidata/
    py -I tools/gen_names.py --match      match the cache to the catalogue, write data/names/zh.csv
                                          and data/names/zh_characters.csv
    py -I tools/gen_names.py --report     what the cache has for Japanese and Korean, writes nothing
    py -I tools/gen_names.py              write the Rust table from data/names/

--fetch needs the network and asks the same SPARQL endpoint as
tools/gen_dimensions.py, five queries in all, and loads one file from
unicode.org. The cache is not committed. The default run works offline; the CI
runs it (the Rust table follows the committed CSV files).

Matching. An item of Wikidata belongs to a model of the catalogue when
data/wikidata/dimensions.csv already ties it to one of its generations, when
its English article is the one the catalogue row names as its source, or when
its English name is brand and model as the catalogue writes them.

Characters. The search compares in simplified characters. Which traditional
character stands for which simplified one says the Unihan database of Unicode
(kSimplifiedVariant, licence Unicode-3.0, see data/names/ATTRIBUTION.md).

Cleaning. The brand in front of a name is taken off ("大众高尔夫" is 高尔夫),
because the brand is a name of its own in the table. What a brand is called in
Chinese comes from its own item, and from the names of its models that are the
brand in Chinese and the model in Latin letters ("林宝坚尼Countach"). A name
with a brand in front leads to the cars of that brand alone. Left out are names
without a Chinese character behind the brand, names of a single year or concept
car, and the ones data/names/zh_skip.csv names with a reason.

Output: data/names/zh.csv (name, what it stands for, the items it comes from)
and data/names/zh_characters.csv, committed, and from them
crates/caruspex-vehicles/src/generated/names_zh.rs.
"""

from __future__ import annotations

import collections
import csv
import glob
import io
import json
import os
import re
import sys
import time
import unicodedata
import urllib.request
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from gen_dimensions import CACHE, CLASSES, ROOT, USER_AGENT, rust_str, sparql  # noqa: E402

NAMES = os.path.join(ROOT, "data", "names")
TABLE = os.path.join(NAMES, "zh.csv")
CHARACTERS = os.path.join(NAMES, "zh_characters.csv")
SKIP = os.path.join(NAMES, "zh_skip.csv")
VEHICLES = os.path.join(ROOT, "data", "vehicles")
DIMENSIONS = os.path.join(ROOT, "data", "wikidata", "dimensions.csv")
TARGET_RS = os.path.join(ROOT, "crates", "caruspex-vehicles", "src", "generated", "names_zh.rs")

UNIHAN = "Unihan_Variants.txt"
UNIHAN_ZIP = "https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip"

LANGUAGES = '"zh", "zh-hans", "zh-cn", "zh-hant", "zh-tw", "zh-hk", "ja", "ko"'
HAN = re.compile("[\u3400-\u4dbf\u4e00-\u9fff]")
# Between the words of a name; the search leaves them out as well.
GAPS = re.compile("[ \u00b7\u30fb\u2022\uff65.\\-\uff0d\u2013_\"'\u201c\u201d\u300c\u300d]+")
# Endings of a brand's item that nobody types with the model.
COMPANY = re.compile("(汽车)?(股份)?(有限)?(责任)?(公司|集团|制造厂|控股|厂)?$|(?<=..)牌$")
# Not a name of a model: one year, one generation, a concept, a poll.
NOT_A_NAME = re.compile("年|第.{1,3}代|概念|简介|标签|演进史|平台|调查")


def queries() -> dict[str, str]:
    names = """
  { ?item rdfs:label ?name } UNION { ?item skos:altLabel ?name }
  BIND(LANG(?name) AS ?lang) FILTER(?lang IN (%s))""" % LANGUAGES
    return {
        "names_models": f"""
SELECT ?item ?name ?lang WHERE {{
  VALUES ?cls {{ {CLASSES} }}
  ?item wdt:P31 ?cls .{names}
}}""",
        "names_articles": f"""
SELECT ?item ?name WHERE {{
  VALUES ?cls {{ {CLASSES} }}
  ?item wdt:P31 ?cls .
  ?a schema:about ?item ; schema:isPartOf <https://en.wikipedia.org/> ; schema:name ?name .
}}""",
        # The titles of the Chinese, Japanese and Korean articles, which
        # Wikidata holds as links; many items have no name of their own there.
        "names_titles": f"""
SELECT ?item ?name ?lang WHERE {{
  VALUES ?cls {{ {CLASSES} }}
  VALUES (?wiki ?lang) {{
    (<https://zh.wikipedia.org/> "zh") (<https://ja.wikipedia.org/> "ja") (<https://ko.wikipedia.org/> "ko")
  }}
  ?item wdt:P31 ?cls .
  ?a schema:about ?item ; schema:isPartOf ?wiki ; schema:name ?name .
}}""",
        "names_english": f"""
SELECT ?item ?name WHERE {{
  VALUES ?cls {{ {CLASSES} }}
  ?item wdt:P31 ?cls ; rdfs:label ?name . FILTER(LANG(?name) = "en")
  FILTER EXISTS {{ ?item rdfs:label ?other FILTER(LANG(?other) IN ({LANGUAGES})) }}
}}""",
        # Car manufacturer, automobile marque, brand of cars, or a company in
        # the automotive industry.
        "names_brands": f"""
SELECT DISTINCT ?item ?en ?name ?lang WHERE {{
  {{ ?item wdt:P31 wd:Q786820 }} UNION {{ ?item wdt:P31 wd:Q1229765 }}
  UNION {{ ?item wdt:P31 wd:Q10429667 }} UNION {{ ?item wdt:P452 wd:Q190117 }}
  ?item rdfs:label ?en . FILTER(LANG(?en) = "en"){names}
}}""",
    }


def do_fetch() -> int:
    os.makedirs(CACHE, exist_ok=True)
    for name, query in queries().items():
        print(f"query {name} ...")
        result = sparql(query)
        with open(os.path.join(CACHE, name + ".json"), "w", encoding="utf-8", newline="\n") as f:
            json.dump(result, f, ensure_ascii=False)
        print(f"  {len(result['results']['bindings'])} rows")
        time.sleep(5)
    print("Unihan ...")
    request = urllib.request.Request(UNIHAN_ZIP, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=300) as response:
        packed = zipfile.ZipFile(io.BytesIO(response.read()))
    with open(os.path.join(CACHE, UNIHAN), "wb") as f:
        f.write(packed.read(UNIHAN))
    return 0


def answers(name: str) -> list[dict[str, str]]:
    path = os.path.join(CACHE, name + ".json")
    if not os.path.exists(path):
        raise SystemExit(f"{path} is missing, run --fetch first")
    with open(path, encoding="utf-8") as f:
        rows = json.load(f)["results"]["bindings"]
    out = [{k: v["value"] for k, v in row.items()} for row in rows]
    for row in out:
        row["item"] = row["item"].rsplit("/", 1)[1]
    return out


def native() -> list[dict[str, str]]:
    """Every name of a car model in Chinese, Japanese or Korean."""
    return answers("names_models") + answers("names_titles")


def read_csv(path: str) -> list[dict[str, str]]:
    with open(path, encoding="utf-8") as f:
        return list(csv.DictReader(line for line in f if not line.startswith("#")))


def write_csv(path: str, head: list[str], fields: list[str], rows: list[list[str]]) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.writelines(f"# {line}\n" for line in head)
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(fields)
        writer.writerows(rows)


def latin(text: str) -> str:
    """Letters and digits alone, for comparing Latin names."""
    text = unicodedata.normalize("NFKD", text.lower().replace("+", " plus"))
    return "".join(c for c in text if c.isascii() and c.isalnum())


def catalogue() -> list[dict[str, str]]:
    rows = []
    for path in sorted(glob.glob(os.path.join(VEHICLES, "*.csv"))):
        if not path.endswith("brands.csv"):
            rows += read_csv(path)
    return rows


def items_of_models(rows: list[dict[str, str]]) -> dict[str, set[tuple[str, str]]]:
    """Item of Wikidata -> the models of the catalogue it stands for."""
    by_name = collections.defaultdict(set)
    by_article = collections.defaultdict(set)
    for r in rows:
        model = (r["brand"], r["model"])
        by_name[latin(r["brand"] + r["model"])].add(model)
        for alias in filter(None, (r["aliases"] or "").split("|")):
            by_name[latin(r["brand"] + alias)].add(model)
            if " " in alias:
                by_name[latin(alias)].add(model)
        article = re.search(r"Wikipedia en, ([^;]+?), rev", r.get("source") or "")
        if article:
            by_article[article[1]].add(model)
    known = collections.defaultdict(set)
    for r in read_csv(DIMENSIONS):
        for item in r["item"].split("|"):
            known[item].add((r["brand"], r["model"]))
    articles = {r["item"]: r["name"] for r in answers("names_articles")}
    english = {r["item"]: r["name"] for r in answers("names_english")}
    brands = {r["brand"] for r in rows}
    out = {}
    for item in {r["item"] for r in native()}:
        article = articles.get(item, "")
        name = english.get(item, "")
        found = set().union(
            known.get(item, ()),
            by_article.get(article, ()),
            by_name.get(latin(name) or "-", ()),
            by_name.get(latin(re.sub(r" \(.*", "", article)) or "-", ()),
        )
        # The same car under another badge: the Suzuki Jimny is a Chevrolet
        # Samurai elsewhere, but its item means the Suzuki.
        own = {m for m in found for text in (name, article) if text.startswith(m[0] + " ") and m[0] in brands}
        if found:
            out[item] = own or found
    return out


def character_pairs() -> dict[str, str]:
    """Traditional character -> simplified one."""
    path = os.path.join(CACHE, UNIHAN)
    if not os.path.exists(path):
        raise SystemExit(f"{path} is missing, run --fetch first")
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) != 3 or parts[1] != "kSimplifiedVariant":
                continue
            own = chr(int(parts[0][2:], 16))
            simple = [chr(int(code.split("<")[0][2:], 16)) for code in parts[2].split()]
            common = [c for c in simple if "\u4e00" <= c <= "\u9fff"]
            # A character that is its own simplified form as well stays.
            if "\u4e00" <= own <= "\u9fff" and own not in simple and common:
                out[own] = common[0]
    return out


def simple(text: str, pairs: dict[str, str]) -> str:
    return "".join(pairs.get(c, c) for c in unicodedata.normalize("NFKC", text))


def key(text: str) -> str:
    """How the search compares names."""
    return GAPS.sub("", text).lower()


def brand_names(rows, items, names, pairs) -> dict[str, dict[str, set[str]]]:
    """Name of a brand, or of a series of a brand, in Chinese -> what the
    catalogue calls it -> items."""
    out: dict[str, dict[str, set[str]]] = collections.defaultdict(lambda: collections.defaultdict(set))
    brands = {latin(r["brand"]): r["brand"] for r in rows}
    for r in answers("names_brands"):
        if not r["lang"].startswith("zh"):
            continue
        english = re.sub(r" (motors?|auto|automobile|cars|group)$", "", r["en"], flags=re.I)
        brand = brands.get(latin(english))
        name = key(COMPANY.sub("", re.sub(r"[(（].*", "", simple(r["name"], pairs)).strip()))
        if brand and 2 <= len(name) <= 6 and all(HAN.fullmatch(c) for c in name):
            out[name][brand].add(r["item"])
    # The brand in Chinese before the model in Latin letters: "五菱E10 EV". For
    # a model "Haval H6" of Great Wall 哈弗 in front of H6 is the series Haval.
    before = collections.defaultdict(lambda: collections.defaultdict(set))
    for item, models in items.items():
        for lang, name in names[item]:
            m = re.fullmatch(f"((?:{HAN.pattern}|[·・－-])+) *([^\u3400-\u9fff]+)", simple(name, pairs))
            if not m or not lang.startswith("zh") or len(key(m[1])) < 2 or not latin(m[2]):
                continue
            for brand, model in models:
                series, _, rest = model.partition(" ")
                if latin(m[2]) == latin(model):
                    before[key(m[1])][brand].add(item)
                elif rest and latin(m[2]) == latin(rest) and latin(series).isalpha():
                    before[key(m[1])][f"{brand} {series}"].add(item)
    brands_only = sorted(out, key=len, reverse=True)
    for name, found in sorted(before.items()):
        front = next((b for b in brands_only if name.startswith(b)), "")
        name = name[len(front):]
        if front:
            # "丰田皇冠Comfort": 皇冠 is a car of the brand, not the brand.
            found = {t: where for t, where in found.items() if t not in brands.values()}
        if len(name) < 2 or name in brands_only or not found:
            continue
        # A car several makers sell is in the catalogue once for each: the
        # name belongs to the one with most of its models.
        target = max(sorted(found), key=lambda t: len(found[t]))
        out[name][target] |= found[target]
    return out


def do_match() -> int:
    rows = catalogue()
    names: dict[str, set[tuple[str, str]]] = collections.defaultdict(set)
    for r in native():
        names[r["item"]].add((r["lang"], r["name"]))
    for r in answers("names_brands"):
        names[r["item"]].add((r["lang"], r["name"]))
    pairs = character_pairs()
    items = items_of_models(rows)
    skip = {r["name"]: r["stands_for"] for r in read_csv(SKIP)}
    unused = set(skip)

    def skipped(name: str, target: str) -> bool:
        blocked = name in skip and skip[name] in ("", target)
        if blocked:
            unused.discard(name)
        return blocked

    table: dict[str, dict[str, set[str]]] = collections.defaultdict(lambda: collections.defaultdict(set))
    for name, found in brand_names(rows, items, names, pairs).items():
        for brand, where in found.items():
            if not skipped(name, brand):
                table[name][brand] |= where
    # Every name of a brand, the longest first: 广汽传祺 before 广汽.
    known_brands = {r["brand"] for r in rows}
    fronts = {n: {t for t in found if t in known_brands} for n, found in table.items()}
    fronts = {n: fronts[n] for n in sorted(fronts, key=lambda n: (-len(n), n)) if fronts[n]}

    def without_brand(name: str, brands: set[str]) -> tuple[str, set[str]]:
        """The name behind its brand, and the brands that stood in front."""
        own: set[str] = set()
        while True:
            # Behind the first only one of the item's own: 广汽传祺GS4 is the
            # maker and its brand, in 大众捷达王 the car is 捷达王.
            front = next(
                (n for n in fronts if name.startswith(n) and name != n and (not own or fronts[n] & brands)), None
            )
            if front is None:
                return name, own
            own = own | fronts[front]
            name = name[len(front):]

    for item, models in items.items():
        found = []
        brands = {brand for brand, _ in models}
        for lang, raw in names[item]:
            if not lang.startswith("zh") or not HAN.search(raw):
                continue
            text = re.sub(r"[(（\[/|｜].*", "", simple(raw, pairs)).strip()
            if not NOT_A_NAME.search(text):
                found.append((key(text), *without_brand(key(text), brands)))
        # The same car under another badge: the Nissan Sunny is a Renault Scala
        # in India, but 日产阳光 is the Nissan.
        named = {brand for _, _, own in found for brand in own}
        own_models = {m for m in models if m[0] in named}
        for whole, name, own in found:
            # The brand in front is not the one of the catalogue ("东风风光580"
            # is a DFSK there), so it stays part of the name.
            if own and not own & brands:
                name = whole
            name = re.sub("^汽车|(?<=.)(系列|车系|轿车|汽车)$", "", name)
            if not HAN.search(without_brand(name, brands)[0]):
                continue
            for brand, model in own_models or models:
                if brand in fronts.get(name, ()):
                    continue
                target = f"{brand} {model}"
                if not skipped(name, target):
                    table[name][target].add(item)
    # "高尔夫4" says no more than 高尔夫 does, and the search would lose the 4.
    for name in sorted(table, key=len, reverse=True):
        if any(set(table.get(name[:n], ())) == set(table[name]) for n in range(2, len(name))):
            del table[name]
    out = [
        [name, target, "|".join(sorted(where))]
        for name, found in sorted(table.items())
        for target, where in sorted(found.items())
    ]
    write_csv(
        TABLE,
        [
            "Chinese names of brands and models from Wikidata (CC0), by tools/gen_names.py --match.",
            "Simplified characters, lower case, without gaps. stands_for is what the search",
            "looks for instead: a brand, or brand and model as the catalogue has them.",
            "Do not edit by hand: block a wrong name in zh_skip.csv and run --match again.",
        ],
        ["name", "stands_for", "items"],
        out,
    )
    used = {c for name in table for c in name}
    chars = sorted((x, y) for x, y in pairs.items() if y in used)
    write_csv(
        CHARACTERS,
        [
            "Traditional characters and their simplified form, from the Unihan database of Unicode",
            "(kSimplifiedVariant), by tools/gen_names.py --match. Only the ones zh.csv needs.",
            "Copyright 1991-2026 Unicode, Inc., licence Unicode-3.0, see ATTRIBUTION.md.",
        ],
        ["traditional", "simplified"],
        [list(c) for c in chars],
    )
    known = {(r["brand"], r["model"]) for r in rows}
    reached = {t for found in table.values() for t in found}
    print(f"{len(table)} names for {sum(f'{b} {m}' in reached for b, m in known)} of {len(known)} models, "
          f"{len(chars)} characters")
    for name in sorted(unused):
        print(f"  zh_skip.csv: {name} is not needed any more", file=sys.stderr)
    return 0


def do_report() -> int:
    rows = catalogue()
    items = items_of_models(rows)
    found = collections.defaultdict(lambda: [set(), set()])
    for r in native():
        if r["lang"] in ("ja", "ko") and r["item"] in items:
            spelled = re.search("[\u3040-\u30ff\u3400-\u9fff\uac00-\ud7af]", r["name"])
            if spelled:
                found[r["lang"]][0].add(r["name"])
                found[r["lang"]][1].update(items[r["item"]])
    for lang, (names, models) in sorted(found.items()):
        top = collections.Counter(brand for brand, _ in models).most_common(8)
        print(f"{lang}: {len(names)} names for {len(models)} models: " + ", ".join(f"{b} {n}" for b, n in top))
    return 0


def do_table() -> int:
    found = collections.defaultdict(list)
    for r in read_csv(TABLE):
        found[r["name"]].append(r["stands_for"])
    pairs = [(r["traditional"], r["simplified"]) for r in read_csv(CHARACTERS)]
    lines = [
        "// Generated by tools/gen_names.py from data/names/zh.csv and",
        "// data/names/zh_characters.csv, do not edit by hand. Names from Wikidata (CC0),",
        "// characters from the Unihan database, Copyright 1991-2026 Unicode, Inc.",
        "",
        "/// A Chinese name and what the search looks for instead, several separated by",
        "/// \"|\". The longest names first: a short one can be part of a longer one.",
        "#[rustfmt::skip]",
        "pub(crate) static NAMES: &[(&str, &str)] = &[",
    ]
    for name in sorted(found, key=lambda n: (-len(n), n)):
        # The plain model before its variants, a car before a whole brand.
        targets = sorted(found[name], key=lambda t: (" " not in t, len(t), t))
        lines.append(f"    ({rust_str(name)}, {rust_str('|'.join(targets))}),")
    lines += [
        "];",
        "",
        "/// Traditional and simplified characters in turn.",
        "#[rustfmt::skip]",
        "pub(crate) static CHARACTERS: &str = " + rust_str("".join(a + b for a, b in pairs)) + ";",
    ]
    with open(TARGET_RS, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{len(found)} Chinese names, {len(pairs)} characters")
    return 0


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    runs = {"--fetch": do_fetch, "--match": do_match, "--report": do_report}
    arguments = sys.argv[1:]
    if not arguments:
        return do_table()
    if len(arguments) != 1 or arguments[0] not in runs:
        print(__doc__)
        return 2
    return runs[arguments[0]]()


if __name__ == "__main__":
    sys.exit(main())
