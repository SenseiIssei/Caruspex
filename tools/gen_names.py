"""Chinese, Japanese and Korean names of car models for the vehicle search,
from Wikidata (CC0).

In China a car is called by its Chinese name: the Golf is 高尔夫, the BYD Qin
is 秦. In Japan a Prius is a プリウス, in Korea a Sonata is a 쏘나타. The
catalogue (data/vehicles/) keeps the Latin names, so the search translates a
query with the tables this tool makes.

    py -I tools/gen_names.py --fetch      query Wikidata and Unicode, keep the answers in .cache/wikidata/
    py -I tools/gen_names.py --match      match the cache to the catalogue, write data/names/zh.csv, ja.csv,
                                          ko.csv and zh_characters.csv
    py -I tools/gen_names.py              write the Rust tables from data/names/

--fetch needs the network and asks the same SPARQL endpoint as
tools/gen_dimensions.py, five queries in all, and loads one file from
unicode.org. The cache is not committed. The default run works offline; the CI
runs it (the Rust tables follow the committed CSV files).

Matching. An item of Wikidata belongs to a model of the catalogue when
data/wikidata/dimensions.csv already ties it to one of its generations, when
its English article is the one the catalogue row names as its source, or when
its English name is brand and model as the catalogue writes them.

Spelling. Chinese is compared in simplified characters. Which traditional
character stands for which simplified one says the Unihan database of Unicode
(kSimplifiedVariant, licence Unicode-3.0, see data/names/ATTRIBUTION.md).
Japanese is compared in katakana, with バ for ヴァ, because both are typed.

Cleaning. The brand in front of a name is taken off ("大众高尔夫" is 高尔夫),
because the brand is a name of its own in the table. What a brand is called
comes from its own item, from the names of its models that are the brand in
Chinese and the model in Latin letters ("林宝坚尼Countach"), and in Japanese
and Korean from what stands before the first gap in the names of at least
three of its models ("スズキ・スイフト"). A name with a brand in front leads to
the cars of that brand alone. Left out are names without a letter of the
language behind the brand, names of a single year or concept car, and the ones
data/names/*_skip.csv name with a reason.

Output: data/names/zh.csv, ja.csv and ko.csv (name, what it stands for, the
items it comes from) and data/names/zh_characters.csv, committed, and from them
crates/caruspex-vehicles/src/generated/names.rs.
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
import typing
import unicodedata
import urllib.request
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from gen_dimensions import CACHE, CLASSES, ROOT, USER_AGENT, rust_str, sparql  # noqa: E402

NAMES = os.path.join(ROOT, "data", "names")
CHARACTERS = os.path.join(NAMES, "zh_characters.csv")
VEHICLES = os.path.join(ROOT, "data", "vehicles")
DIMENSIONS = os.path.join(ROOT, "data", "wikidata", "dimensions.csv")
TARGET_RS = os.path.join(ROOT, "crates", "caruspex-vehicles", "src", "generated", "names.rs")

UNIHAN = "Unihan_Variants.txt"
UNIHAN_ZIP = "https://www.unicode.org/Public/17.0.0/ucd/Unihan.zip"

LANGUAGES = '"zh", "zh-hans", "zh-cn", "zh-hant", "zh-tw", "zh-hk", "ja", "ko"'
HAN = re.compile("[\u3400-\u4dbf\u4e00-\u9fff]")
NATIVE = re.compile("[\u3041-\u30ff\u3400-\u9fff\uac00-\ud7af]")
# Between the words of a name; the search leaves them out as well.
GAPS = re.compile("[ =\u00b7\u30fb\u2022\uff65.\\-\uff0d\u2013_\"'\u201c\u201d\u300c\u300d]+")


class Language(typing.NamedTuple):
    """What differs between the languages."""

    title: str
    # A letter a name of a model has to have.
    letter: re.Pattern[str]
    # Endings of a brand's item that nobody types with the model.
    company: re.Pattern[str]
    # Not a name of a model: one year, one generation, a concept, a poll.
    not_a_name: re.Pattern[str]
    # Words around a name that say nothing.
    around: re.Pattern[str]
    # A name of this many letters or less counts only as a word of its own.
    short: int


HANGUL = re.compile("[\uac00-\ud7af]")
LANGUAGE = {
    "zh": Language(
        "Chinese",
        HAN,
        re.compile("(汽车)?(股份)?(有限)?(责任)?(公司|集团|制造厂|控股|厂)?$|(?<=..)牌$"),
        re.compile("年|第.{1,3}代|概念|简介|标签|演进史|平台|调查"),
        re.compile("^汽车|(?<=.)(系列|车系|轿车|汽车)$"),
        1,
    ),
    "ja": Language(
        "Japanese",
        re.compile("[\u3041-\u3096\u30a1-\u30fa]"),
        re.compile("(株式会社|自動車|汽車|技研|工業|集団|モータース|モーターズ|モーター|モーターカンパニー"
                   "|オートモービル|オートモビル|カーズ|グループ|社)+$|^株式会社"),
        re.compile("年|代目|第.{1,3}世代|一覧|コンセプト|型$"),
        re.compile("$^"),
        2,
    ),
    "ko": Language(
        "Korean",
        HANGUL,
        re.compile("(주식회사|자동차|그룹|모터스|모터|기연공업|오토모빌|전기차|차)+$"),
        re.compile("년|세대|콘셉트|컨셉|목록"),
        re.compile("$^"),
        2,
    ),
}


# Names of a maker in front of its brands, in no list of brands.
MAKERS = {
    "kgm": {"SsangYong"},
    "gm대우": {"Daewoo", "Chevrolet"},
    "한국gm": {"Daewoo", "Chevrolet"},
    "gm大宇": {"Daewoo", "Chevrolet"},
    "vw": {"Volkswagen"},
}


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


def spelled(text: str, lang: str, pairs: dict[str, str]) -> str:
    """The one spelling the search compares, see names.rs."""
    text = unicodedata.normalize("NFKC", text)
    if lang == "zh":
        return "".join(pairs.get(c, c) for c in text)
    if lang == "ja":
        text = "".join(chr(ord(c) + 0x60) if "\u3041" <= c <= "\u3096" or c in "ゝゞ" else c for c in text)
        for a, b in zip("ァィェォ", "バビベボ"):
            text = text.replace("ヴ" + a, b)
        return text.replace("ヴ", "ブ")
    return text


def key(text: str) -> str:
    """How the search compares names."""
    return GAPS.sub("", text).lower()


def brands_in_front(lang, known, items, names, pairs) -> dict[str, dict[str, set[str]]]:
    """Brands from the names of their models: "スズキ・スイフト"."""
    first = collections.defaultdict(lambda: collections.defaultdict(set))
    models_alone = set()
    for item, models in items.items():
        for code, name in names[item]:
            words = [w for w in GAPS.split(spelled(name, lang, pairs)) if w]
            if code[:2] != lang:
                continue
            for n in range(1, min(len(words), 4)):
                for brand, _ in models:
                    first["".join(words[:n]).lower()][brand].add(item)
                if "".join(words[:n]).lower() in known:
                    models_alone.add("".join(words[n:]).lower())
                    models_alone.add(words[n].lower())
    out = {}
    for name, found in first.items():
        brand = max(sorted(found), key=lambda b: len(found[b]))
        if (
            len(found[brand]) >= 3
            and len(found[brand]) >= 0.8 * len(set().union(*found.values()))
            and len(name) >= 2
            and all(NATIVE.fullmatch(c) for c in name)
            and name not in models_alone
            # "フォード・サンダーバード" is a car of a brand, but 르노삼성 is a brand
            # of its own beside 르노.
            and not any(name.startswith(n) and name != n and brand in known[n] for n in known)
        ):
            out[name] = {brand: found[brand]}
    return out


def brand_names(lang, rows, items, names, pairs) -> dict[str, dict[str, set[str]]]:
    """Name of a brand, or of a series of a brand -> what the
    catalogue calls it -> items."""
    out: dict[str, dict[str, set[str]]] = collections.defaultdict(lambda: collections.defaultdict(set))
    brands = {latin(r["brand"]): r["brand"] for r in rows}
    for r in answers("names_brands"):
        if r["lang"][:2] != lang:
            continue
        english = re.sub(r" (motors?|motor cars|motor company|auto|automobiles?|cars|group|corporation|ag)$", "",
                         r["en"], flags=re.I)
        brand = brands.get(latin(english))
        name = key(LANGUAGE[lang].company.sub("", re.sub(r"[(（#].*", "", spelled(r["name"], lang, pairs)).strip()))
        if brand and 2 <= len(name) <= (6 if lang == "zh" else 14) and all(NATIVE.fullmatch(c) for c in name):
            out[name][brand].add(r["item"])
    if lang != "zh":
        out.update(brands_in_front(lang, out, items, names, pairs))
        return out
    # The brand in Chinese before the model in Latin letters: "五菱E10 EV". For
    # a model "Haval H6" of Great Wall 哈弗 in front of H6 is the series Haval.
    before = collections.defaultdict(lambda: collections.defaultdict(set))
    for item, models in items.items():
        for code, name in names[item]:
            m = re.fullmatch(f"((?:{HAN.pattern}|[·・－-])+) *([^\u3400-\u9fff]+)", spelled(name, lang, pairs))
            if not m or code[:2] != lang or len(key(m[1])) < 2 or not latin(m[2]):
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


def write_characters(table, pairs) -> None:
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


def do_match() -> int:
    rows = catalogue()
    names: dict[str, set[tuple[str, str]]] = collections.defaultdict(set)
    for r in native():
        names[r["item"]].add((r["lang"], r["name"]))
    for r in answers("names_brands"):
        names[r["item"]].add((r["lang"], r["name"]))
    pairs = character_pairs()
    items = items_of_models(rows)
    for lang in LANGUAGE:
        match(lang, rows, items, names, pairs)
    return 0


def match(lang, rows, items, names, pairs) -> None:
    language = LANGUAGE[lang]
    skip = collections.defaultdict(set)
    for r in read_csv(os.path.join(NAMES, f"{lang}_skip.csv")):
        skip[r["name"]].add(r["stands_for"])
    unused = set(skip)

    def skipped(name: str, target: str) -> bool:
        blocked = name in skip and bool(skip[name] & {"", target})
        if blocked:
            unused.discard(name)
        return blocked

    table: dict[str, dict[str, set[str]]] = collections.defaultdict(lambda: collections.defaultdict(set))
    for name, found in brand_names(lang, rows, items, names, pairs).items():
        for brand, where in found.items():
            if not skipped(name, brand):
                table[name][brand] |= where
    # Every name of a brand, the longest first: 广汽传祺 before 广汽.
    known_brands = {r["brand"] for r in rows}
    fronts = {n: {t for t in found if t in known_brands} for n, found in table.items()}
    # The same in Latin letters: "KGM 토레스", "TVR・サガリス". Not in Chinese,
    # where what is left is a plain word: "UAZ吉普车" is not any off-road car.
    in_latin = {} if lang == "zh" else {key(b): {b} for b in known_brands if len(key(b)) > 1} | MAKERS
    fronts = {n: fronts.get(n) or in_latin.get(n) for n in sorted({*fronts, *in_latin}, key=lambda n: (-len(n), n))
              if fronts.get(n) or in_latin.get(n)}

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
        for code, raw in names[item]:
            if code[:2] != lang or not language.letter.search(raw):
                continue
            text = re.sub(r"[(（\[/|｜#].*", "", spelled(raw, lang, pairs)).strip()
            if not language.not_a_name.search(text) and not re.match(r"(19|20)\d\d\D", text):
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
            name = language.around.sub("", name)
            if not language.letter.search(without_brand(name, brands)[0]):
                continue
            for brand, model in own_models or models:
                if brand in fronts.get(name, ()):
                    continue
                target = f"{brand} {model}"
                if not skipped(name, target):
                    table[name][target].add(item)
    # "日産スカイライン" is the Skyline of Nissan, though an Infiniti was sold
    # by that name as well.
    for name in list(table):
        for front, own in fronts.items():
            rest = name[len(front):] if name.startswith(front) else ""
            if any(target.startswith(f"{brand} ") for target in table.get(rest, ()) for brand in own):
                del table[name]
                break
    # "高尔夫4" says no more than 高尔夫 does, and the search would lose the 4.
    for name in sorted(table, key=len, reverse=True):
        if any(set(table.get(name[:n], ())) == set(table[name]) for n in range(language.short + 1, len(name))):
            del table[name]
    out = [
        [name, target, "|".join(sorted(where))]
        for name, found in sorted(table.items())
        for target, where in sorted(found.items())
    ]
    write_csv(
        os.path.join(NAMES, f"{lang}.csv"),
        [
            f"{language.title} names of brands and models from Wikidata (CC0), by tools/gen_names.py --match.",
            "Spelled as the search compares them, lower case, without gaps. stands_for is what the",
            "search looks for instead: a brand, or brand and model as the catalogue has them.",
            f"Do not edit by hand: block a wrong name in {lang}_skip.csv and run --match again.",
        ],
        ["name", "stands_for", "items"],
        out,
    )
    known = {(r["brand"], r["model"]) for r in rows}
    reached = {t for found in table.values() for t in found}
    print(f"{lang}: {len(table)} names for {sum(f'{b} {m}' in reached for b, m in known)} of {len(known)} models")
    for name in sorted(unused):
        print(f"  {lang}_skip.csv: {name} is not needed any more", file=sys.stderr)
    if lang == "zh":
        write_characters(table, pairs)


def do_table() -> int:
    lines = [
        "// Generated by tools/gen_names.py from data/names/, do not edit by hand. Names",
        "// from Wikidata (CC0), characters from the Unihan database, Copyright 1991-2026",
        "// Unicode, Inc.",
        "",
        "// One line of a table: what the search looks for instead, several separated by",
        "// \"|\", then every name for it, separated by tabs.",
        "",
    ]
    brands = sorted({r["brand"] for r in catalogue()}, key=len, reverse=True)

    def brand_of(target: str) -> str:
        return next(b for b in brands if target == b or target.startswith(b + " "))

    for lang, language in LANGUAGE.items():
        found = collections.defaultdict(list)
        # How many names a brand has says how common it is where they are used.
        common: collections.Counter[str] = collections.Counter()
        for r in read_csv(os.path.join(NAMES, f"{lang}.csv")):
            found[r["name"]].append(r["stands_for"])
            common[brand_of(r["stands_for"])] += 1

        def rank(target: str) -> tuple[bool, int, int, str]:
            return " " not in target, -common[brand_of(target)], len(target), target

        groups = collections.defaultdict(list)
        for name, targets in found.items():
            # A car before a whole brand, the common brand before the rare one,
            # the plain model before its variants.
            groups["|".join(sorted(targets, key=rank))].append(name)
        lines.append(f"pub(crate) static {language.title.upper()}: &str = \"\\")
        lines += [rust_str("\t".join([t, *groups[t]]))[1:-1] + "\\n\\" for t in sorted(groups)]
        lines += ["\";", ""]
        print(f"{len(found)} {language.title} names")
    pairs = [(r["traditional"], r["simplified"]) for r in read_csv(CHARACTERS)]
    lines += [
        "/// Traditional and simplified characters in turn.",
        "pub(crate) static CHARACTERS: &str = " + rust_str("".join(a + b for a, b in pairs)) + ";",
    ]
    with open(TARGET_RS, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{len(pairs)} characters")
    return 0


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    runs = {"--fetch": do_fetch, "--match": do_match}
    arguments = sys.argv[1:]
    if not arguments:
        return do_table()
    if len(arguments) != 1 or arguments[0] not in runs:
        print(__doc__)
        return 2
    return runs[arguments[0]]()


if __name__ == "__main__":
    sys.exit(main())
