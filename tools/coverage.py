"""Measures how much Caruspex knows about each car and where the gaps are.

    py -I tools/coverage.py                  write docs/coverage.md from the files in the repository (offline)
    py -I tools/coverage.py --popularity     count again how common each generation is, from the cache,
                                             and write data/popularity.csv
    py -I tools/coverage.py --fetch          download the counts into .cache/popularity/ first, then the same
    py -I tools/coverage.py --selftest       check the matching of names and years (offline)

Standard library only. The report is read from the files the generators use:
the catalog (data/vehicles), the WMI tables, the dimensions, the engine codes,
the OBDb packs, the control unit lists (data/ecus), the manufacturer codes
(tools/dtc) and the socket spots. Nothing here ends up in the programs.

How common a car is decides the order of the gap list. data/popularity.csv
holds, per generation of the catalog, how many of these are counted:

    nl   cars and light vans registered in the Netherlands, by year of first
         registration: RDW, "Open Data RDW: Gekentekende voertuigen", CC0
         (https://opendata.rdw.nl/d/m9d7-ebf2)
    uk   cars and light vans licensed in the United Kingdom, by year of
         manufacture: Department for Transport and DVLA, table VEH0124, Open
         Government Licence v3.0 (https://www.gov.uk/government/statistical-data-sets/
         vehicle-licensing-statistics-data-files)
    us   vehicles in police-reported crashes in the USA in CRSS_YEAR, weighted
         to the whole country: NHTSA, Crash Report Sampling System, public
         domain (https://static.nhtsa.gov/nhtsa/downloads/CRSS/). There is no free
         count of registered cars per model for the USA; crashes are a stand-in.

and for the new model years the last model year the US environmental agency
lists (EPA and Department of Energy, fueleconomy.gov vehicles.csv, public
domain) and the last year with first registrations in the Netherlands.

status says how a line fits the catalog: "ok" a generation of the catalog,
"year" a model of the catalog, but cars of years no generation covers, "name"
a car whose name fits no model of the catalog (model is then the source's name),
"other" a name that is no single model, with its reason in data/popularity_names.csv
(the converter of a motorhome, a collective name of the register). That file also
says which model a name of the registers stands for.
"""

from __future__ import annotations

import collections
import csv
import importlib.util
import io
import json
import os
import re
import sys
import unicodedata
import urllib.parse
import urllib.request
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CACHE = os.path.join(os.environ.get("CARUSPEX_CACHE") or os.path.join(ROOT, ".cache"), "popularity")
DATA = os.path.join(ROOT, "data")
POPULARITY = os.path.join(DATA, "popularity.csv")
NAMES = os.path.join(DATA, "popularity_names.csv")
REPORT = os.path.join(ROOT, "docs", "coverage.md")
COLUMNS = ["brand", "model", "generation", "status", "nl", "uk", "us", "nl_last", "epa_last"]

FIRST_YEAR = 1990     # older cars have no OBD-II socket
LAST_YEAR = 2027      # newest model year looked at
NEW_FROM = 2024       # "new" model years
CRSS_YEAR = 2024
RDW = "https://opendata.rdw.nl/resource/m9d7-ebf2.json"
UK_PAGE = "https://www.gov.uk/government/statistical-data-sets/vehicle-licensing-statistics-data-files"
CRSS = f"https://static.nhtsa.gov/nhtsa/downloads/CRSS/{CRSS_YEAR}/CRSS{CRSS_YEAR}CSV.zip"
EPA = "https://www.fueleconomy.gov/feg/epadata/vehicles.csv.zip"

# Smallest counts a line without a generation needs to be kept: cars built
# since NEW_FROM, and any others. Below are imports and typing errors.
KEEP_NEW = {"nl": 25, "uk": 50, "us": 400}
KEEP_OLD = {"nl": 1500, "uk": 5000, "us": 8000}


def tool(name: str):
    """One of the generators next to this file, loaded by its path."""
    spec = importlib.util.spec_from_file_location(name, os.path.join(ROOT, "tools", name + ".py"))
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


# ---------------------------------------------------------------------------
# Catalog and names
# ---------------------------------------------------------------------------

# What the sources write when they know no name.
NO_NAME = {"unknown", "na", "missing", "modelmissing", "onbekend", ""}


class Gen:
    """One generation of the catalog."""

    def __init__(self, row: dict):
        self.brand, self.model, self.generation = row["brand"], row["model"], row["generation"]
        self.key = (self.brand, self.model, self.generation)
        self.start, self.end = row["from"], row["to"]
        self.us = row["us"] == "true"
        self.world = row["world"]
        self.body, self.power, self.vin = row["body"], row["power"], row["vin"]
        self.obd2 = "Obd2" in (row["early"], row["late"])
        self.obd_from = max(self.start, row["switch"] if row["early"] != "Obd2" else self.start)
        self.spot, self.location = row["spot"], row["location"]
        self.names = [self.model] + [a for a in row["aliases"].split("|") if a]
        self.keys = {compact(n): i > 0 for i, n in reversed(list(enumerate(self.names))) if compact(n)}

    @property
    def last(self) -> int:
        return self.end or LAST_YEAR

    @property
    def years(self) -> str:
        return f"{self.start} to {self.end}" if self.end else f"from {self.start}"


def load_catalog() -> list[Gen]:
    vehicles = tool("gen_vehicles")
    rows = vehicles.load_rows(vehicles.load_brands())
    vehicles.apply_sockets(rows)
    return [Gen(r) for r in rows if r["body"] not in ("Truck", "Motorcycle")]


def plain(text: str) -> str:
    text = unicodedata.normalize("NFKD", text.replace("ß", "ss").replace("&", " "))
    text = "".join(c for c in text.lower() if not unicodedata.combining(c))
    return re.sub(r"\s+(?:and\s+)?", " ", text)


def compact(text: str) -> str:
    return re.sub(r"[^a-z0-9#+]", "", plain(text))


# Makes as the sources write them -> brand of the catalog.
MAKES = {
    "vw": "Volkswagen", "volkswagen vw": "Volkswagen", "vauxhall": "Opel", "skoda": "Škoda", "citroen": "Citroën",
    "mercedes": "Mercedes-Benz", "mercedes amg": "Mercedes-Benz", "daimler ag": "Mercedes-Benz", "bmw i": "BMW",
    "bmw m": "BMW", "tesla motors": "Tesla", "lynk co": "Lynk & Co", "lynkco": "Lynk & Co", "micro compact car smart": "Smart",
    "jaguar cars": "Jaguar", "ds automobiles": "DS", "quattro": "Audi", "audi sport": "Audi",
    "ssangyong": "SsangYong", "kgm": "SsangYong", "kgmobility": "SsangYong", "kg mobility": "SsangYong",
    "mini bmw": "Mini", "ford cng technik": "Ford", "dodge ram": "Ram", "gmc": "GMC", "byd": "BYD", "mg": "MG",
    "ldv": "Maxus", "fuso": "Mitsubishi", "isuzu trucks": "Isuzu", "m a n": "MAN", "mg motor uk": "MG", "saic": "MG",
}


def brand_names(catalog: list[Gen]) -> dict[str, str]:
    """Folded make -> brand, longest first wins in split_make."""
    words = lambda t: re.sub(r"[^a-z0-9]+", " ", plain(t)).strip()
    out = {words(g.brand): g.brand for g in catalog}
    have = set(out.values())
    out.update({k: b for k, b in MAKES.items() if b in have})
    return out


def rewrite(brand: str, name: str) -> list[str]:
    """The names to look for, best first. Covers makers that write an engine
    version ("320I", "C 180 KOMPRESSOR", "RX450H") instead of the model."""
    text = " ".join(re.sub(r"[^a-z0-9#+!]+", " ", plain(name)).split())
    out = [text]
    if brand == "BMW":
        m = re.match(r"^(?:m ?)?([1-8])(?:(?:\d\d|er|series| series| reihe)(?![0-9])|(?= |$)).*", text)
        if m:
            base = m.group(1) + "er"
            body = ""
            if "active tourer" in text:
                body = " active tourer"
            elif "gran tourer" in text:
                body = " gran tourer"
            elif m.group(1) == "2":
                body = " gran coupe" if "gran coup" in text else " coupe"
            elif m.group(1) == "4" and "gran coup" in text:
                body = " gran coupe"
            elif m.group(1) == "6" and re.search(r"gran turismo|\bgt\b", text):
                body = " gran turismo"
            out = [base + body, base]
    elif brand == "Mercedes-Benz":
        text = re.sub(r"^amg (?!gt|one|class)", "", text)
        out = [text]
        m = re.match(r"^(?:amg )?([abcegrsvx]|ml|m)(?: ?class|-klasse| klasse| ?\d{2,3}| )", text + " ")
        if m:
            letter = {"ml": "m"}.get(m.group(1), m.group(1))
            out = [letter + " klasse", text]
        elif re.match(r"^(?:viano|marco polo|evito|eqv|eqt)", text):
            out = [{"via": "vito", "mar": "v klasse", "evi": "v klasse", "eqv": "v klasse",
                    "eqt": "citan"}[text[:3]], text]
    elif brand == "Mini":
        for word in ("countryman", "clubman", "paceman", "aceman"):
            if word in text:
                out = [word]
                break
        else:
            out = ["cooper"]
    elif brand in ("MG", "Jaecoo") and re.match(r"^\d", text):
        out = [{"MG": "mg", "Jaecoo": "j"}[brand] + text, text]
    elif brand == "Audi" and re.match(r"^a6 .*e tron", text):
        out = ["a6 e tron"]
    elif brand == "Audi":
        # S, RS and SQ are versions of the A, Q and TT models.
        m = re.match(r"^(?:rs|s) ?(q?) ?(\d)(?![0-9])", text)
        if m:
            out = [text, (m.group(1) or "a") + m.group(2)]
        elif re.match(r"^tt ?(?:rs|s)", text):
            out = ["tt"]
    elif brand == "DS" and not text.startswith("ds"):
        out = ["ds " + text, text]
    elif brand == "Volkswagen" and re.match(r"^(?:kombi|shuttle)", text):
        out = ["transporter"]
    elif brand == "Renault" and "scenic" in text and not re.search(r"e tech|\bev$", text):
        out = ["scenic"]
    elif brand == "Renault" and re.match(r"^(?:4|5|megane|scenic) .*\bev$", text):
        # "5 ICONIC E-TECH EV", "MEGANE TECHNO COMFORT RANGE EV"
        out = [text.split()[0] + " e tech", text]
    elif brand == "Maxus" and re.match(r"^t90 .*\bev$", text):
        out = ["t90 ev"]
    elif brand == "Iveco" and re.match(r"^\d\d ?(?:s|c)(?:\d|$| )", text):
        # The Dutch register writes the version of the Daily: "35S14", "40C/35".
        out = ["daily"]
    elif brand == "Citroën" and text.startswith("e c"):
        out = [text[2:]]
    elif brand == "Ram" or brand == "Dodge":
        out = [re.sub(r"^ram ", "", text), "ram"] if re.match(r"^ram \d", text) else [text]
    elif brand == "Porsche" and re.match(r"^(boxster|cayman)$", text):
        out = [text, "718 " + text]
    return out


def find(brand: str, name: str, by_brand: dict[str, list[Gen]]) -> list[tuple[Gen, bool]]:
    """Generations whose model name or search word starts the given name, the
    longest one wins; with each whether it was only a search word."""
    rows = by_brand.get(brand, [])
    for text in rewrite(brand, name):
        wanted = re.sub(r"[^a-z0-9#+]", "", text)
        ends = boundaries(text)
        hits, best = [], 0
        for g in rows:
            for key, alias in g.keys.items():
                if len(key) >= best and wanted.startswith(key) and len(key) in ends:
                    if len(key) > best:
                        hits, best = [], len(key)
                    hits.append((g, alias))
        if hits:
            # A search word belongs to a model: all its generations may be meant.
            return hits
    # "F-250" for "F-250 Super Duty": the name is the start of one model only.
    wanted = compact(rewrite(brand, name)[0])
    if len(wanted) >= 4:
        longer = [g for g in rows if compact(g.model).startswith(wanted) and len(wanted) in boundaries(g.model.lower())]
        if len({g.model for g in longer}) == 1:
            return [(g, False) for g in longer]
    # "GRAND SCENIC", "NEW BEETLE": the model name further back. An "ID. POLO" is no Polo.
    if brand == "Volkswagen" and wanted.startswith("id"):
        return []
    for text in rewrite(brand, name):
        words = text.split()
        for i in range(1, len(words)):
            rest = "".join(re.sub(r"[^a-z0-9#+]", "", w) for w in words[i:])
            ends = boundaries(" ".join(words[i:]))
            hits = [(g, False) for g in rows for key in [compact(g.model)]
                    if len(key) >= 3 and rest.startswith(key) and len(key) in ends]
            if hits:
                longest = max(len(compact(g.model)) for g, _ in hits)
                return [h for h in hits if len(compact(h[0].model)) == longest]
    return []


def boundaries(text: str) -> set[int]:
    """Positions in the name without spaces where a word or a number ends."""
    out, n, previous = set(), 0, ""
    for c in text + " ":
        if not re.match(r"[a-z0-9#+]", c):
            out.add(n)
            previous = ""
            continue
        if previous and previous.isdigit() != c.isdigit():
            out.add(n)
        n += 1
        previous = c
    return out


def place(hits: list[tuple[Gen, bool]], year: int, us: bool, by_model: dict) -> list[Gen]:
    """The generations a car of that year can be, [] when none fits."""
    fits = [(g, alias) for g, alias in hits if g.start <= year <= g.last]
    if not fits:
        models = {(g.brand, g.model) for g, _ in hits}
        fits = [(g, False) for m in models for g in by_model[m] if g.start <= year <= g.last]
    if not fits:
        # First registered after the end of production, or the US model year
        # ahead of it: the generation nearest in time, at most two years off.
        models = {(g.brand, g.model) for g, _ in hits}
        near = [(min(abs(year - g.start), abs(year - g.last)), g) for m in models for g in by_model[m]]
        near = [(d, g) for d, g in near if d <= 2]
        if not near or year >= NEW_FROM and min(near, key=lambda t: t[0])[0] > 1:
            return []
        low = min(d for d, _ in near)
        fits = [(g, False) for d, g in near if d == low]
    # The rows for this market, then those named by their model. The registers
    # are European and American: a car sold elsewhere only when no other fits.
    fits = [f for f in fits if not f[0].world] or fits
    fits = [f for f in fits if f[0].us == us] or fits
    fits = [f for f in fits if not f[1]] or fits
    return [g for g, _ in fits]


# ---------------------------------------------------------------------------
# How common: download and count
# ---------------------------------------------------------------------------

def get(url: str, name: str) -> str:
    """Downloads a file into the cache, in pieces."""
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, name)
    request = urllib.request.Request(url, headers={"User-Agent": "Caruspex source check"})
    with urllib.request.urlopen(request, timeout=300) as response, open(path + ".part", "wb") as f:
        while block := response.read(1 << 16):
            f.write(block)
    os.replace(path + ".part", path)
    print(f"{name}: {os.path.getsize(path)} bytes", file=sys.stderr)
    return path


def do_fetch() -> None:
    query = {
        "$select": "merk,handelsbenaming,date_extract_y(datum_eerste_toelating_dt) as jaar,count(kenteken) as n",
        "$where": f"datum_eerste_toelating>={FIRST_YEAR}0101 AND (voertuigsoort='Personenauto' OR "
                  "(voertuigsoort='Bedrijfsauto' AND europese_voertuigcategorie='N1'))",
        "$group": "merk,handelsbenaming,jaar", "$having": "n>=5", "$order": "n DESC", "$limit": "200000"}
    get(RDW + "?" + urllib.parse.urlencode(query), "rdw.json")
    page = open(get(UK_PAGE, "uk.html"), encoding="utf-8").read()
    for part in ("AM", "NZ"):
        m = re.search(rf'https://assets[^"\\]*df_VEH0124_{part}\.csv', page)
        if not m:
            raise SystemExit(f"error: no table VEH0124 {part} on {UK_PAGE}")
        get(m.group(0), f"uk_{part}.csv")
    get(CRSS, "crss.zip")
    get(EPA, "epa.zip")


def read_rdw():
    for r in json.load(open(os.path.join(CACHE, "rdw.json"), encoding="utf-8")):
        if r.get("merk") and r.get("handelsbenaming") and r.get("jaar"):
            yield r["merk"], r["handelsbenaming"], int(r["jaar"]), float(r["n"])


def read_uk():
    for part in ("AM", "NZ"):
        with io.open(os.path.join(CACHE, f"uk_{part}.csv"), encoding="cp1252", newline="") as f:
            reader = csv.reader(f)
            head = next(reader)
            newest = head[7]
            for r in reader:
                if r[0] not in ("Cars", "Light goods vehicles") or r[6] != "Licensed" or not r[7].isdigit():
                    continue
                year = r[5] if r[5].isdigit() else r[4]
                if not year.isdigit() or int(year) < FIRST_YEAR or r[7] == "0":
                    continue
                # The BMW families need the body from the version name.
                name = r[2] + " " + r[3] if r[1] == "BMW" and r[2][:5] in ("BMW 2", "BMW 4", "BMW 6") else r[2]
                yield r[1], name, int(year), float(r[7]), r[3]
    read_uk.newest = newest


def read_crss():
    with zipfile.ZipFile(os.path.join(CACHE, "crss.zip")) as z:
        with z.open(f"CRSS{CRSS_YEAR}CSV/vehicle.csv") as raw:
            for r in csv.DictReader(io.TextIOWrapper(raw, "latin-1")):
                year = r["MOD_YEAR"]
                # Passenger cars, SUVs, vans and pickups up to 4.5 t (NHTSA body types 1 to 49).
                if year.isdigit() and FIRST_YEAR <= int(year) <= LAST_YEAR and int(r["BODY_TYP"]) < 50:
                    yield r["VPICMAKENAME"], r["VPICMODELNAME"], int(year), float(r["WEIGHT"])


def read_epa():
    with zipfile.ZipFile(os.path.join(CACHE, "epa.zip")) as z, z.open("vehicles.csv") as raw:
        seen = set()
        for r in csv.DictReader(io.TextIOWrapper(raw, "utf-8")):
            if int(r["year"]) >= NEW_FROM:
                # The full name tells "Eclipse Cross" from "Eclipse"; the base name is
                # what the list shows when no model fits.
                key = (r["make"], r["model"], int(r["year"]))
                if key not in seen:
                    seen.add(key)
                    read_epa.base[key[:2]] = r.get("baseModel") or r["model"]
                    yield *key, 1.0


read_epa.base = {}


def split_make(make: str, name: str, makes: dict[str, str]) -> tuple[str, str]:
    """(brand or "", name without the make in front)."""
    words = lambda t: re.sub(r"[^a-z0-9]+", " ", plain(t)).strip()
    brand = makes.get(words(make), "")
    if not brand:
        # "AUDI AG", "VOLKSWAGEN, VW", "JAGUAR LAND ROVER"
        first = [k for k in makes if words(make).startswith(k + " ")]
        brand = makes[max(first, key=len)] if first else ""
    out = name.strip()
    for front in sorted({make, brand, "VW", "VAUXHALL", "OPEL"} if brand in ("Opel", "Volkswagen")
                        else {make, brand}, key=len, reverse=True):
        if front and re.match(re.escape(plain(front)) + r"(?: |\d)", plain(out)) and len(out) > len(front) + 1:
            out = out[len(front):].strip()
            break
    if brand == "Rover" and re.match(r"(?i)mini(?: |$)", out) and "mini" in makes:
        return "Mini", out
    if brand == "MG" and re.match(r"(?i)mg [a-z]", out):
        out = out[3:]  # "MG MG S5 SE EV"
    if brand == "Mitsubishi" and plain(out).startswith("fuso "):
        out = out[5:]
    if brand == "Toyota" and re.match(r"(?i)scion ", out) and "scion" in makes:
        return "Scion", out[6:]
    if brand == "Citroën" and re.match(r"(?i)ds ?\d", out):
        brand = "DS"
    # "LAND ROVER DEFENDER 110", "ALFA GIULIETTA", "LYNK & CO 01"
    for front in {"Alfa Romeo": ["alfa romeo ", "alfa "], "Lynk & Co": ["lynk co ", "lynkco "],
                  "Land Rover": ["land rover ", "jaguar land rover "]}.get(brand, []):
        if plain(out).startswith(front):
            out = out[len(front):]
            break
    return brand, out


def load_names() -> dict[str, list[tuple[str, str, str]]]:
    """data/popularity_names.csv: brand -> (name, model, reason), the longest name first."""
    with io.open(NAMES, encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(line for line in f if not line.startswith("#")))
    out = collections.defaultdict(list)
    for r in rows:
        if not r["reason"]:
            raise SystemExit(f"error: {NAMES}: {r['brand']} {r['name']} has no reason")
        out[r["brand"]].append((r["name"], r["model"], r["reason"]))
    for names in out.values():
        names.sort(key=lambda t: -len(t[0]))
    return out


def known_name(brand: str, name: str, names: dict) -> tuple[str, str, str] | None:
    """The line of data/popularity_names.csv for this name."""
    text = " ".join(plain(name).split())
    for line in names.get(brand, ()):
        front = plain(line[0])
        if front == "*" or text == front or text.startswith(front) and not text[len(front)].isalnum():
            return line
    return None


def by_version(brand: str, version: str, hits: list, by_brand: dict) -> list[tuple[Gen, bool]]:
    """What the version says where the name in the British table is a family:
    "AYGO" also holds the Aygo X, "C5" the C5 Aircross, "AMG CLASS" every AMG
    car. The caller keeps it only for years the model was built in: "AYGO
    X-PLAY" of 2016 is a version of the Aygo, "ZAFIRA LIFE" of 2010 one of the Zafira."""
    if not brand or not version or compact(version) in NO_NAME:
        return []
    # Worth a look only if the brand has names that go on from this one.
    family = {k for g, _ in hits for k in g.keys}
    if hits and not any(k.startswith(f) and k != f for g in by_brand[brand] for k in g.keys for f in family):
        return []
    found = find(brand, version, by_brand)
    if hits:
        # The longer name must be the one the version carries: "FOCUS ZETEC" is
        # no "Focus Electric", so it says nothing about the generation.
        texts = [(compact(t), boundaries(t)) for t in rewrite(brand, version)]
        found = [(g, a) for g, a in found if any(
            k.startswith(f) and k != f and any(t.startswith(k) and len(k) in ends for t, ends in texts)
            for k in g.keys for f in family)]
    return found


def in_year(hits: list[tuple[Gen, bool]], year: int) -> list[tuple[Gen, bool]]:
    return hits if any(g.start <= year <= g.last for g, _ in hits) else []


def ram(make: str, name: str, year: int) -> tuple[str, str]:
    """The Dodge Ram is a brand of its own since 2009. "Ram Van" stays a Dodge."""
    m = re.match(r"(?i)(?:dodge )?ram(?: (?!van|wagon)|$)", name)
    return ("Ram", name[m.end():] or "1500") if m and compact(make) == "dodge" and year >= 2009 else (make, name)


def look_up(make: str, name: str, makes: dict, names: dict, by_brand: dict) -> tuple:
    """(brand, name without the make, hits, line of popularity_names.csv or None)."""
    brand, rest = split_make(make, name, makes)
    line = known_name(brand or make.title(), rest, names)
    if not brand or line and not line[1]:
        return brand, rest, [], line
    return brand, rest, find(brand, line[1] if line else rest, by_brand), line


def count(catalog: list[Gen]) -> list[list]:
    makes = brand_names(catalog)
    names = load_names()
    by_brand, by_model = collections.defaultdict(list), collections.defaultdict(list)
    for g in catalog:
        by_brand[g.brand].append(g)
        by_model[(g.brand, g.model)].append(g)
    counts = collections.defaultdict(lambda: collections.Counter())
    last = collections.defaultdict(dict)
    fresh = collections.defaultdict(lambda: collections.Counter())
    totals = collections.Counter()
    cache, versions = {}, {}
    for source, reader, us in (("nl", read_rdw, False), ("uk", read_uk, False), ("us", read_crss, True),
                               ("epa", read_epa, True)):
        for make, name, year, n, *version in reader():
            if compact(name) in NO_NAME or compact(name).endswith("modelmissing"):
                continue
            make, name = ram(make, name, year)
            totals[source] += n
            if (make, name) not in cache:
                cache[(make, name)] = look_up(make, name, makes, names, by_brand)
            brand, rest, hits, line = cache[(make, name)]
            if version and not line:
                key = (make, name, version[0])
                if key not in versions:
                    versions[key] = by_version(brand, version[0], hits, by_brand)
                hits = in_year(versions[key], year) or hits
            if not hits:
                rest = split_make(make, read_epa.base[(make, name)], makes)[1] if source == "epa" else rest
                rest = re.sub(r"\s+\d+ ?KW\b.*", "", rest.upper())
                keys = [(brand or make.title(), line[0] if line else rest, "", "other" if line else "name")]
            else:
                rows = place(hits, year, us, by_model)
                keys = [(*g.key, "ok") for g in rows] if rows else \
                       [(*sorted({(g.brand, g.model) for g, _ in hits})[0], "", "year")]
            for key in keys:
                counts[key][source] += n / len(keys)
                if year >= NEW_FROM:
                    fresh[key][source] += n / len(keys)
                if source == "epa" or source == "nl" and n >= KEEP_NEW["nl"]:
                    last[key][source] = max(year, last[key].get(source, 0))
    out = []
    for key, c in counts.items():
        if key[3] != "ok":
            new = any(fresh[key][s] >= KEEP_NEW[s] for s in KEEP_NEW) or fresh[key]["epa"]
            if not new and not any(c[s] >= KEEP_OLD[s] for s in KEEP_OLD):
                continue
        out.append([*key, *(round(c[s]) for s in ("nl", "uk", "us")), last[key].get("nl", ""),
                    last[key].get("epa", "")])
    out.sort(key=lambda r: (r[3] != "ok", plain(r[0]), plain(r[1]), r[2]))
    return [["total", "", "", "", *(round(totals[s]) for s in ("nl", "uk", "us")), "", ""]] + out


def do_popularity(catalog: list[Gen]) -> None:
    rows = count(catalog)
    with io.open(POPULARITY, "w", encoding="utf-8", newline="\n") as f:
        f.write("# How common each generation is, written by tools/coverage.py --popularity (what the columns\n"
                "# mean is explained there). Only used to sort docs/coverage.md, not part of the programs.\n"
                "# nl: Open Data RDW, Gekentekende voertuigen (CC0). us: NHTSA Crash Report Sampling System\n"
                f"# {CRSS_YEAR} (public domain). epa_last: fueleconomy.gov (public domain).\n"
                f"# uk: DfT and DVLA, table VEH0124, end of {read_uk.newest}. Contains public sector information\n"
                "# licensed under the Open Government Licence v3.0.\n")
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(COLUMNS)
        writer.writerows(rows)
    by = collections.Counter(r[3] for r in rows)
    print(f"{POPULARITY}: {by['ok']} generations, {by['year']} models with uncovered years, {by['name']} other names, "
          f"{by['other']} that are no single model")


def load_popularity() -> tuple[dict, list[dict]]:
    """(shares per thousand by generation, the lines without a generation)."""
    lines = [line for line in io.open(POPULARITY, encoding="utf-8") if not line.startswith("#")]
    rows = list(csv.DictReader(lines))
    total = rows[0]
    shares, rest = {}, []
    for r in rows[1:]:
        nl, uk, us = (int(r[s]) / int(total[s]) * 1000 for s in ("nl", "uk", "us"))
        r["eu_share"], r["us_share"] = (nl + uk) / 2, us
        if r["status"] == "ok":
            shares[(r["brand"], r["model"], r["generation"])] = (r["eu_share"], us)
        else:
            rest.append(r)
    return shares, rest


# ---------------------------------------------------------------------------
# What is there
# ---------------------------------------------------------------------------

def read_csv(*path: str) -> list[dict]:
    with io.open(os.path.join(DATA, *path), encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(line for line in f if line.strip() and not line.startswith("#")))


def known_makers() -> dict[str, set[str]]:
    """Maker code -> brands."""
    src = os.path.join(ROOT, "crates", "caruspex-vehicles", "src")
    makers = collections.defaultdict(set)
    for name in ("vin.rs", os.path.join("generated", "wmi_cc_by_sa.rs")):
        text = io.open(os.path.join(src, name), encoding="utf-8").read()
        for code, brands in re.findall(r'^\s*w\("([A-Z0-9]{2,3})", "[^"]*", "([^"]*)", \w+, \w+,', text, re.M):
            makers[code].update(brands.split("|"))
    return makers


def named_by_vin(catalog: list[Gen]) -> set[tuple[str, str, str]]:
    """The generations data/vin/models.csv leads to, as crates/caruspex-vehicles/src/vin_models.rs reads it."""
    by_model = collections.defaultdict(list)
    for g in catalog:
        by_model[(g.brand, g.model)].append(g)
    out = set()
    with io.open(os.path.join(DATA, "vin", "models.csv"), encoding="utf-8", newline="") as f:
        for r in csv.DictReader((line for line in f if not line.startswith("#")), delimiter=";"):
            if r["generation"]:
                out.add((r["brand"], r["model"], r["generation"]))
                continue
            # Without a generation the row stands for the one built in the model year, of several the
            # one for North America if the car was built there, then the newest.
            first, last = int(r["from"] or 0), int(r["to"] or LAST_YEAR)
            places = {code[0] in "12345" for code in r["wmi"].split()} or {True, False}
            gens = by_model[(r["brand"], r["model"])]
            for year in range(max(first, min((g.start for g in gens), default=LAST_YEAR)), last + 1):
                built = [g for g in gens if g.start <= year <= g.last]
                out.update(max(built, key=lambda g: (g.us == us, g.start)).key for us in places if built)
    return out


def obdb_ranges() -> tuple[dict, dict]:
    """(brand, model) -> [(from, to, values)] and the totals line."""
    with open(os.path.join(DATA, "obdb", "obdb-packs.z"), "rb") as f:
        lines = tool("gen_obdb").read_file(f.read())
    out, totals = collections.defaultdict(list), {}
    packs, cars, mask = [], [], 0
    def close():
        for car in cars:
            out[car] += [tuple(p) for p in packs if p[2]]
    for line in lines:
        c = line.split("\t")
        if c[0] == "O":
            totals = dict(zip(("cars", "repositories", "signals", "skipped", "packs"), map(int, c[1:6])))
        elif c[0] == "R":
            close()
            packs = [[int(a), int(b) or LAST_YEAR, 0] for a, b in (p.split("-") for p in c[4].split(",") if p)]
            cars = [tuple(x.split("|")) for x in c[5].split(";") if x]
        elif c[0] == "C":
            mask = int(c[1], 0) if not re.fullmatch(r"[0-9a-f]+", c[1]) else int(c[1], 16)
        elif c[0] == "V":
            for i, p in enumerate(packs):
                p[2] += mask >> i & 1
    close()
    return out, totals


KINDS = ["vin", "dims", "engines", "obdb", "ecus", "codes", "socket"]
KIND_NAMES = {"vin": "Generation from the VIN", "dims": "Dimensions", "engines": "Engine codes",
              "obdb": "OBDb values", "ecus": "Control units", "codes": "Maker codes", "socket": "OBD socket"}
# How much a filled gap helps at the car: 3 new readings or units, 2 makes an
# answer exact, 1 nice to have.
# With fewer known control units a list that needs the sweep behind it is a gap.
FEW_UNITS = 12
KIND_VALUE = {"vin": 2, "dims": 1, "engines": 1, "obdb": 3, "ecus": 3, "codes": 2, "socket": 1}


def measure(catalog: list[Gen]) -> tuple[dict, dict]:
    """Generation -> kind -> share that is there (0..1), None when it does not apply."""
    known = set().union(*known_makers().values())
    named = named_by_vin(catalog)
    dims = {}
    rows = read_csv("wikidata", "dimensions.csv") + read_csv("dimensions_manual.csv")
    if os.path.exists(os.path.join(DATA, "rdw", "dimensions.csv")):
        # The Dutch register, where Wikidata has gaps (tools/gen_rdw.py).
        rows += read_csv("rdw", "dimensions.csv")
    for r in rows:
        k = (r["brand"], r["model"], r["generation"])
        dims.setdefault(k, set()).update(f for f in ("length", "width", "height", "wheelbase") if r.get(f))
    engines = {(r["brand"], r["model"], r["generation"]) for r in read_csv("engines", "engines.csv")}
    obdb, totals = obdb_ranges()
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    from dtc.brands import FAMILIES
    family = {compact(b): f for f in FAMILIES for b in f.brands}
    ext = collections.Counter(line.split(";")[0] for line in io.open(
        os.path.join(ROOT, "tools", "dtc", "brand_codes.csv"), encoding="utf-8") if line[0] not in "#\n")
    # The two Opel codes are the Ampera's alone, that does not close the gap of the make.
    del ext["OPEL"]
    # BMW's own fault numbers, which only the control units with UDS report (from about 2008 on).
    with io.open(os.path.join(ROOT, "tools", "dtc", "bmw_numbers.csv"), encoding="utf-8") as f:
        bmw_numbers = sum(line[0] not in "#\n" for line in f)
    units = collections.Counter()
    for name in sorted(os.listdir(os.path.join(DATA, "ecus"))):
        if name.endswith(".csv"):
            units.update(r["family"] for r in read_csv("ecus", name))
    # A family with only a few known units still needs the sweep over all addresses. Mercedes and
    # Hyundai are swept as well, but behind a list that is worth something.
    with io.open(os.path.join(ROOT, "crates", "caruspex-data", "src", "ecu_addresses.rs"), encoding="utf-8") as f:
        partial = re.search(r"PARTIAL_LISTS: \[&str; \d+\] = \[([^\]]+)\]", f.read()).group(1)
    for key in re.findall(r'"(\w+)"', partial):
        if units[key] < FEW_UNITS:
            del units[key]
    info = {"obdb": totals, "families": {}}
    out = {}
    for g in catalog:
        f = family.get(compact(g.brand))
        key = f.key if f else ""
        n_codes = len(f.table) + ext[key] if f else 0
        n_codes += bmw_numbers if key == "BMW" else 0
        info["families"][g.brand] = (key, units[key], n_codes)
        c = {}
        # VINs have 17 characters since 1981. g.vin: the codes of the catalog (VW group, Mercedes, Porsche).
        c["vin"] = None if g.last < 1981 else float(g.brand in known and (bool(g.vin) or g.key in named))
        c["dims"] = len(dims.get(g.key, ())) / 4
        c["engines"] = None if g.power == "PtElectric" else float(g.key in engines)
        years = range(max(g.obd_from, 1996), g.last + 1) if g.obd2 else range(0)
        covered = [y for y in years if any(a <= y <= b for a, b, _ in obdb.get((g.brand, g.model), []))]
        c["obdb"] = len(covered) / len(years) if years else None
        # From 2008 all units answer on CAN; before that the scan over K-Line is another way.
        c["ecus"] = None if g.last < 2008 or not g.obd2 else float(units[key] > 0)
        c["codes"] = float(n_codes > 0 and (key != "BMW" or g.last >= 2008)) if g.obd2 else None
        c["socket"] = None if not g.obd2 else 1.0 if g.spot != "Unknown" else 0.5 if g.location != "Unknown" else 0.0
        out[g.key] = c
    return out, info


# ---------------------------------------------------------------------------
# Report
# ---------------------------------------------------------------------------

def percent(x: float) -> str:
    return f"{x * 100:.0f}%"


def dec(x: float, digits: int = 1) -> str:
    return f"{x:.{digits}f}"


def thousands(n: int) -> str:
    return f"{n:,}"


def sign(value) -> str:
    return "" if value is None else "yes" if value >= 0.995 else "no" if value <= 0.005 else "partly"


def open_on_car() -> list[list[str]]:
    """The rows of data/open_on_car.csv: brand, what, why it is open."""
    path = os.path.join(ROOT, "data", "open_on_car.csv")
    text = [line for line in io.open(path, encoding="utf-8") if line.strip() and not line.startswith("#")]
    # The third cell may hold semicolons of its own.
    rows = [[cell.strip().replace("|", "/") for cell in line.split(";", 2)] for line in text[1:]]
    for row in rows:
        if len(row) != 3:
            raise SystemExit(f"error: {path}: three cells per line: {row}")
    return rows


def table(lines: list[str], head: list[str], rows: list[list]) -> None:
    lines.append("| " + " | ".join(head) + " |")
    lines.append("|" + "|".join("---:" if h.startswith(">") else "---" for h in head).replace(">", "") + "|")
    lines[-2] = lines[-2].replace("| >", "| ")
    lines += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    lines.append("")


def report(catalog: list[Gen]) -> str:
    have, info = measure(catalog)
    shares, rest = load_popularity()
    other_names = [r for r in rest if r["status"] == "other"]
    rest = [r for r in rest if r["status"] != "other"]
    share = lambda g: shares.get(g.key, (0.0, 0.0))
    weight = lambda g: sum(share(g))
    new = [g for g in catalog if g.last >= NEW_FROM]
    lines = ["# Coverage: what Caruspex knows about which car", "",
             "Written by `tools/coverage.py` from the files in the repo, do not edit by hand. "
             "After new data: `py -I tools/coverage.py`.", ""]

    o = info["obdb"]
    table(lines, ["Metric", ">Count"], [
        ["Makes in the catalog (cars and vans)", len({g.brand for g in catalog})],
        ["Models", thousands(len({(g.brand, g.model) for g in catalog}))],
        ["Generations", thousands(len(catalog))],
        [f"Generations built in {NEW_FROM} or later", thousands(len(new))],
        ["Model years (generation times build year, up to " + str(LAST_YEAR) + ")",
         thousands(sum(g.last - g.start + 1 for g in catalog))],
        ["OBDb: cars with values", thousands(o["cars"])],
        ["OBDb: values", thousands(o["signals"])],
    ])

    lines += ["## Overview", "",
              "Share of generations for which something is there. \"Weighted\" counts each generation as often as it "
              "is on the road: Europe stands for the Netherlands and the United Kingdom, USA for NHTSA's crash "
              "sample. Generations where the question does not apply (an electric car has no engine code) do not "
              "count.", ""]
    rows = []
    for k in KINDS:
        sel = [g for g in catalog if have[g.key][k] is not None]
        avg = lambda items, w: (sum(have[g.key][k] * w(g) for g in items) / s
                                if (s := sum(w(g) for g in items)) else 0.0)
        rows.append([KIND_NAMES[k], percent(avg(sel, lambda g: 1)),
                     percent(avg([g for g in sel if g.last >= NEW_FROM], lambda g: 1)),
                     percent(avg(sel, lambda g: share(g)[0])), percent(avg(sel, lambda g: share(g)[1])),
                     len(sel)])
    table(lines, ["What", ">all generations", f">built from {NEW_FROM}", ">weighted Europe", ">weighted USA",
                  ">counts for"], rows)
    eu, us = (sum(shares[k][i] for k in shares) for i in (0, 1))
    lines += [f"The catalog itself knows {dec(eu / 10)}% of the counted cars in Europe and {dec(us / 10)}% in the "
              f"USA (model years from {FIRST_YEAR}).", ""]

    # --- gaps ---
    lines += ["## Gap list", "", "### Missing generations and model years", "",
              "Cars from the count data for which the catalog has nothing. \"Name\" means: no model fits. "
              "\"Year\" means: the model is there, but no generation for this build year. Shares per 1,000 cars.", ""]
    missing = sorted(rest, key=lambda r: -(r["eu_share"] + r["us_share"]))
    brands = {g.brand for g in catalog}
    fresh = [r for r in missing if r["brand"] in brands and (r["nl_last"] or r["epa_last"])
             and max(int(r["nl_last"] or 0), int(r["epa_last"] or 0)) >= NEW_FROM]
    missing_row = lambda r: [r["brand"], r["model"], "Year" if r["status"] == "year" else "Name",
                             dec(r["eu_share"], 2), dec(r["us_share"], 2), r["nl_last"], r["epa_last"]]
    head = ["Make", "Name", "Missing", ">Europe", ">USA", ">last NL", ">last EPA"]
    lines += [f"Newly registered or offered from {NEW_FROM} ({len(fresh)}, the 60 most common):", ""]
    table(lines, head, [missing_row(r) for r in fresh[:60]])
    older = [r for r in missing if r not in fresh and r["brand"] in brands]
    lines += [f"Older ({len(older)}, the 25 most common):", ""]
    table(lines, head, [missing_row(r) for r in older[:25]])
    other = collections.Counter()
    for r in missing:
        if r["brand"] not in brands:
            other[r["brand"]] += r["eu_share"] + r["us_share"]
    lines += ["Makes without a catalog entry (many are motorhome conversions): "
              + ", ".join(b for b, _ in other.most_common(20)) + ".", ""]

    names = load_names()
    reasons = collections.defaultdict(lambda: [[], 0])
    for r in other_names:
        cell = reasons[known_name(r["brand"], r["model"], names)[2]]
        cell[0].append(r["brand"] if r["model"] == "*" else f"{r['brand']} {r['model']}")
        cell[1] += sum(int(r[s]) for s in ("nl", "uk", "us"))
    lines += ["Names that are not a single model, with reason (`data/popularity_names.csv`):", ""]
    table(lines, ["Reason", ">Cars", "Names in the register"],
          [[why, thousands(n), ", ".join(cars)] for why, (cars, n) in sorted(reasons.items(), key=lambda t: -t[1][1])])

    lines += ["### Gaps in known generations", "",
              "Benefit = share on the road (Europe plus USA, per 1,000) times weight of the missing data "
              "(OBDb values and control units 3, VIN and maker codes 2, dimensions, engine codes and socket 1), for "
              f"generations from {NEW_FROM} times 1.5.", ""]
    gaps = []
    for g in catalog:
        c = have[g.key]
        lack = [(k, 1 - c[k]) for k in KINDS if c[k] is not None and c[k] < 0.995]
        gain = weight(g) * sum(KIND_VALUE[k] * x for k, x in lack) * (1.5 if g.last >= NEW_FROM else 1)
        if gain:
            gaps.append((gain, g, lack))
    gaps.sort(key=lambda t: -t[0])
    table(lines, [">No.", "Generation", "Years", ">Europe", ">USA", "Missing (partly = only for part)", ">Benefit"],
          [[i, f"{g.brand} {g.model} {g.generation}", g.years, dec(share(g)[0]), dec(share(g)[1]),
            ", ".join(KIND_NAMES[k] + ("" if x > 0.995 else " partly") for k, x in lack), dec(gain)]
           for i, (gain, g, lack) in enumerate(gaps[:80], start=1)])

    lines += ["### Gaps by maker family", "",
              "Control unit addresses and maker codes apply to a whole family. Makes without a list, "
              "by share on the road:", ""]
    by_brand = collections.Counter()
    for g in catalog:
        by_brand[g.brand] += weight(g)
    rows = [[b, info["families"][b][0] or "none", info["families"][b][1] or "missing",
             info["families"][b][2] or "missing", dec(w)]
            for b, w in by_brand.most_common() if not info["families"][b][1] or not info["families"][b][2]]
    table(lines, ["Make", "Family", ">Control units", ">Maker codes", ">Share per 1,000"], rows[:30])

    # --- open questions ---
    lines += ["## Open: only a test on the car clears these", "",
              "Values where the sources contradict each other or no answer from a real car is recorded, "
              "from `data/open_on_car.csv`. A test report with the readout values (as an issue) clears them.", ""]
    table(lines, ["Make", "What", "Why open"], open_on_car())

    # --- limits ---
    lines += ["## Limits of the measurement", "",
              "- What is counted is whether data is there, not whether it is right. None of it is tested on a car.",
              "- \"OBDb values: yes\" means that a pack applies to every build year. OBDb leaves many packs open "
              "at the top; a new model year is then assumed, not proven. How many values the car really answers "
              "is not shown here.",
              "- Control units and maker codes are counted per maker family. \"yes\" means that the family has a "
              "list, not that it is complete for this generation. For BMW and Mini these are their own fault "
              "numbers, which only cars from about 2008 report; the two codes of the Opel Ampera do not count. "
              "A family that is searched over all addresses and has fewer than "
              f"{FEW_UNITS} known control units, such as Suzuki, Saab or BYD, counts as a gap.",
              "- \"Generation from the VIN: yes\" means that at least one pattern leads to it, from the catalog "
              "(VW group, Mercedes, Porsche) or from `data/vin/models.csv`. Not every car of the generation carries "
              "a known pattern, and some patterns stand for several models; then all are offered. Otherwise the "
              "VIN gives make and model year. Generations that ended before 1981 do not count: their numbers do "
              "not yet have 17 characters.",
              "- For Europe there is no free count per model over all countries. The Netherlands and the United "
              "Kingdom stand in; makes like Dacia, Renault or Fiat are more common in the south and east, electric "
              "cars more common in the Netherlands than average.",
              f"- The USA are the cars in police-reported crashes {CRSS_YEAR}, extrapolated. That is a stand-in for "
              "the stock, not a registration figure, and rare models are missing from it.",
              "- Names from the count data are matched by rules. If two generations overlap in a year, it is split. "
              "Individual lines can be matched wrongly.",
              "- Trucks and motorcycles are not included, other markets (China, India, Japan) are not weighted.",
              "- Build year and model year are treated the same; in the USA a model year starts in the summer before.", "",
              "Sources of the count: Open Data RDW (CC0), DfT and DVLA VEH0124 (Contains public sector information "
              "licensed under the Open Government Licence v3.0), NHTSA CRSS and EPA fueleconomy.gov (public domain). "
              "More in the head of `tools/coverage.py`.", ""]

    # --- brands and generations ---
    lines += ["## Per make", "", "Share of generations with data; empty where the question does not apply.", ""]
    rows = []
    groups = collections.defaultdict(list)
    for g in catalog:
        groups[g.brand].append(g)
    for b in sorted(groups, key=plain):
        cells = []
        for k in KINDS:
            vals = [have[g.key][k] for g in groups[b] if have[g.key][k] is not None]
            cells.append(percent(sum(vals) / len(vals)) if vals else "")
        rows.append([b, len(groups[b]), f"{min(g.start for g in groups[b])} to "
                     + ("today" if any(not g.end for g in groups[b]) else str(max(g.end for g in groups[b]))),
                     *cells, dec(by_brand[b])])
    table(lines, ["Make", ">Generations", "Years", *(">" + KIND_NAMES[k] for k in KINDS), ">Share per 1,000"], rows)

    lines += ["## Per generation", ""]
    for b in sorted(groups, key=plain):
        lines += [f"<details><summary>{b} ({len(groups[b])})</summary>", ""]
        table(lines, ["Generation", "Years", *(KIND_NAMES[k] for k in KINDS)],
              [[f"{g.model} {g.generation}", g.years, *(sign(have[g.key][k]) for k in KINDS)] for g in groups[b]])
        lines += ["</details>", ""]
    return "\n".join(lines).rstrip() + "\n"


# ---------------------------------------------------------------------------
# Self test
# ---------------------------------------------------------------------------

CASES = [
    # make, name, year, US car -> model and generation
    ("BMW", "320I", 2015, False, "3er F30"), ("BMW", "3ER REIHE", 2008, False, "3er E90"),
    ("BMW", "BMW 2 SERIES 218I SPORT ACTIVE TOURER", 2016, False, "2er Active Tourer F45"),
    ("BMW", "IX1 EDRIVE20", 2024, False, "X1 U11"), ("BMW I", "I3", 2019, False, "i3 I01"),
    ("MERCEDES-BENZ", "C 180 KOMPRESSOR", 2009, False, "C-Klasse W204"),
    ("MERCEDES-BENZ", "GLC 300 E 4MATIC", 2023, False, "GLC X254"),
    ("MERCEDES", "MERCEDES A CLASS", 2019, False, "A-Klasse W177"),
    ("VOLKSWAGEN", "GOLF SPORTSVAN", 2016, False, "Golf Sportsvan I"), ("VW", "ID.3 PRO 150 KW", 2021, False, "ID.3 I"),
    ("VAUXHALL", "VAUXHALL CORSA", 2010, False, "Corsa D"), ("FIAT", "FIAT 500", 2012, False, "500 I"),
    ("HYUNDAI", "I 10", 2022, False, "i10 AC3"), ("HYUNDAI", "IONIQ5", 2023, False, "Ioniq 5 NE"),
    ("RENAULT", "RENAULT 5 E-TECH ELECTRIC", 2025, False, "5 E-Tech I"),
    ("PEUGEOT", "3008", 2018, False, "3008 II"), ("TOYOTA", "TOYOTA AYGO X", 2023, False, "Aygo X AB70"),
    ("MINI", "COOPER S", 2018, False, "Mini F56"), ("MINI", "MINI COUNTRYMAN", 2018, False, "Countryman F60"),
    ("Ford", "F-150", 2022, True, "F-150 XIV"), ("Ford", "Explorer", 2021, True, "Explorer VI"),
    ("FORD", "EXPLORER", 2025, False, "Explorer EV"), ("Nissan", "Rogue", 2022, True, "Rogue T33"),
    ("Mazda", "Mazda3", 2021, True, "3 BP"), ("CITROEN", "C3 AIRCROSS", 2019, False, "C3 Aircross I"),
    ("AUDI", "SQ5", 2019, False, "Q5 FY"), ("Audi", "RS 3", 2023, True, "A3 8Y"), ("CITROEN", "DS3", 2012, False, "DS 3 I"),
    ("Ford", "F-250", 2019, True, "F-250 Super Duty III"), ("Chrysler", "Town and Country", 2012, True, "Voyager V"),
    ("MG", "MG4 ELECTRIC", 2023, False, "MG4 I"), ("VOLKSWAGEN", "ID. POLO 155KW", 2026, False, "ID. Polo I"),
    ("AUDI", "A6 AV E-TRON", 2025, False, "A6 e-tron C9"), ("Scion", "tC", 2012, True, "tC AGT20"),
    ("IVECO", "IVECO DAILY", 2018, False, "Daily VI"), ("IVECO", "35S14", 2021, False, "Daily VII"),
    ("IVECO", "40C/35", 2008, False, "Daily IV"), ("MAN", "TGE", 2022, False, "TGE I"),
    ("FORD", "TRANSIT/TOURNEO", 2010, False, "Transit Mk7"), ("FORD", "TOURNEO", 2008, False, "Transit Mk7"),
    ("SUZUKI", "SX4", 2018, False, "SX4 S-Cross JY"), ("SUZUKI", "SX4", 2010, False, "SX4 EY"),
    ("Chevrolet", "GMT-400", 1996, True, "Silverado GMT400"),
    ("ISUZU TRUCKS", "ISUZU TRUCKS GRAFTER", 2020, False, "Grafter N35"),
    ("MERCEDES", "MERCEDES CLC CLASS", 2009, False, "CLC CL203"),
    ("RENAULT", "RENAULT 5 ICONIC E-TECH EV", 2025, False, "5 E-Tech I"), ("RENAULT", "RENAULT 5", 1992, False, "5 II"),
    ("HYUNDAI", "HYUNDAI I800", 2017, False, "H-1 TQ"), ("KIA", "KIA PRO CEED", 2010, False, "Cee'd ED"),
    ("KIA", "KIA CEED", 2023, False, "Ceed CD"), ("MG", "MG MG S5 SE EV", 2025, False, "S5 I"),
    ("FUSO", "CANTER", 2020, False, "Canter III"), ("MITSUBISHI FUSO", "MITSUBISHI FUSO CANTER", 2008, False, "Canter II"),
    ("DODGE", "DODGE RAM 1500", 2015, False, "1500 IV"), ("SUBARU", "JUSTY", 2009, False, "Justy IV"),
    ("SUBARU", "SUBARU C-TREK TORING EBXR SYM AWD CVT", 2024, False, "Crosstrek GU"),
    ("FIAT", "290", 1992, False, "Ducato I"), ("FIAT", "230", 1999, False, "Ducato II"),
    ("OPEL", "ASTRA+", 2019, False, "Astra K"), ("SMART", "SMART", 2001, False, "Fortwo 450"),
    ("ROVER", "ROVER MINI", 1995, False, "Mini Classic"), ("AUDI", "A6 ALLROAD 270KW TFSI E", 2026, False, "A6 C9"),
    ("JAGUAR", "JAGUAR FP RD", 2024, False, "F-Pace X761"), ("FIAT", "AUTO TRAIL", 2018, False, ""),
    ("KIA", "KADJAR", 2019, False, ""), ("RENAULT", "KADJAR", 2019, False, "Kadjar I"),
]


# The British table: make, collective name, version, year -> model and generation
VERSION_CASES = [
    ("TOYOTA", "TOYOTA AYGO", "AYGO X EDGE VVT-I", 2024, "Aygo X AB70"),
    ("TOYOTA", "TOYOTA AYGO", "AYGO X-PLAY VVT-I", 2018, "Aygo AB40"),
    ("CITROEN", "CITROEN C5", "C5 AIRCROSS FLAIR PURETECH S/S", 2020, "C5 Aircross I"),
    ("CITROEN", "CITROEN C5", "C5 VTR+ HDI", 2010, "C5 II"),
    ("VAUXHALL", "VAUXHALL ZAFIRA", "ZAFIRA TOURER SRI TURBO", 2016, "Zafira Tourer C"),
    ("VAUXHALL", "VAUXHALL ZAFIRA", "ZAFIRA LIFE", 2008, "Zafira B"),
    ("MITSUBISHI", "MITSUBISHI ECLIPSE", "ECLIPSE CROSS 3 4X2", 2019, "Eclipse Cross GK"),
    ("HYUNDAI", "HYUNDAI IONIQ", "IONIQ 5 PREMIUM EV", 2023, "Ioniq 5 NE"),
    ("HYUNDAI", "HYUNDAI IONIQ", "IONIQ PREMIUM EV", 2019, "Ioniq AE"),
    ("PORSCHE", "PORSCHE 718", "718 CAYMAN GTS S-A", 2020, "718 Cayman 982c"),
    ("PORSCHE", "PORSCHE 718", "718 BOXSTER S-A", 2020, "718 Boxster 982"),
    ("MERCEDES", "MERCEDES AMG CLASS", "AMG A 35 4MATIC PREMIUM + AUTO", 2020, "A-Klasse W177"),
    ("MERCEDES", "MERCEDES AMG CLASS", "AMG GLC 43 PREMIUM + 4MATIC A", 2018, "GLC X253"),
    ("FORD", "FORD TOURNEO", "TOURNEO CUSTOM 310 T-NIUM TDCI", 2018, "Transit Custom I"),
    ("FORD", "FORD TOURNEO", "TOURNEO CONNECT ZETEC TDCI", 2016, "Transit Connect II"),
    ("SUZUKI", "SUZUKI SX4", "SX4 S-CROSS SZ-T", 2016, "SX4 S-Cross JY"),
    ("SUZUKI", "SUZUKI SX4", "SX4 S-CROSS MOTION B-JET MHEV", 2023, "S-Cross JY2"),
    ("RENAULT", "RENAULT MEGANE", "MEGANE TECHNO COMFORT RANGE EV", 2024, "Mégane E-Tech I"),
    ("MAXUS", "MAXUS T90", "T90 ELITE EV", 2023, "T90 EV I"),
    ("FORD", "FORD FOCUS", "FOCUS ZETEC 100", 2010, "Focus Mk2 / Focus Mk3"),
    ("FORD", "FORD FOCUS", "FOCUS C-MAX ZETEC", 2005, "C-Max I"),
    ("RENAULT", "RENAULT CLIO", "CLIO EXTREME", 2008, "Clio II / Clio III"),
    ("RENAULT", "RENAULT CLIO", "CLIO CAMPUS 8V", 2008, "Clio II"),
    ("VAUXHALL", "VAUXHALL CORSA", "CORSA ELITE NAV PREMIUM", 2019, "Corsa E / Corsa F"),
    ("VAUXHALL", "VAUXHALL CORSA", "CORSA ENERGY", 2019, "Corsa E / Corsa F"),
]


def selftest(catalog: list[Gen]) -> int:
    makes = brand_names(catalog)
    by_brand, by_model = collections.defaultdict(list), collections.defaultdict(list)
    for g in catalog:
        by_brand[g.brand].append(g)
        by_model[(g.brand, g.model)].append(g)
    names, bad = load_names(), 0
    cases = [(m, n, "", y, us, want) for m, n, y, us, want in CASES]
    cases += [(m, n, v, y, False, want) for m, n, v, y, want in VERSION_CASES]
    for make, name, version, year, us, want in cases:
        make, name = ram(make, name, year)
        brand, rest, hits, line = look_up(make, name, makes, names, by_brand)
        if version and not line:
            hits = in_year(by_version(brand, version, hits, by_brand), year) or hits
        got = " / ".join(f"{g.model} {g.generation}" for g in place(hits, year, us, by_model)) if hits else ""
        if got != want:
            bad += 1
            print(f"{make} {name} {version} {year}: expected '{want}', got '{got}'", file=sys.stderr)
    print(f"{len(cases) - bad} of {len(cases)} names matched as expected")
    return 1 if bad else 0


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    catalog = load_catalog()
    if "--selftest" in sys.argv:
        return selftest(catalog)
    if "--fetch" in sys.argv:
        do_fetch()
    if "--fetch" in sys.argv or "--popularity" in sys.argv:
        do_popularity(catalog)
    text = report(catalog)
    for bad in ("\u2013", "\u2014"):
        if bad in text:
            raise SystemExit("error: long dash in the report")
    with io.open(REPORT, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(f"{REPORT}: {len(text.encode('utf-8'))} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
