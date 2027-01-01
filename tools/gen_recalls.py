"""Recalls per catalog generation from official open data, packed for the app.

    py -I tools/gen_recalls.py --fetch      download into the cache (network, about an hour)
    py -I tools/gen_recalls.py              match the cache to the catalog, write data/recalls/
    py -I tools/gen_recalls.py --selftest   check the matching and the texts (offline)

Sources (licences in data/recalls/README.md):

    nl   RDW, the Dutch vehicle authority, open data, CC0: the recalls (af5r-44mf), their
         makes and trade names (mu2x-mu5e), their risk (9ihi-jgpf) and which cars they
         concern (t49b-isb7, m9d7-ebf2)
    us   NHTSA, the US road safety authority, flat file of all recalls since 1967
         (static.nhtsa.gov/odi/ffdd/rcl), US government work, public domain

No number plate is written anywhere. The Dutch recall table does not say which years of a
model it means; only the list of the cars concerned does. --fetch reads that list line by
line, keeps a random sample of SAMPLE plates per recall in memory, asks the register for
make, trade name and year of first registration of those cars and writes only the counts
(recall, make, trade name, year, cars). The plates are gone when the program ends.

Matching. Trade names go to the catalog with the rules of tools/coverage.py. The year picks
the generation. A year in which two generations were sold counts for the one that other
years of the same recall speak for, and for both when nothing else decides or when the two
were sold side by side for SIDE_BY_SIDE years (Ram 1500 and 1500 Classic). A generation
needs MIN_SHARE of the cars sampled of its model, so that a wrong entry in the register does
not give a recall to a car it never concerned. Recalls without cars in the register and
those that fit no row of the catalog are left out and counted.

The app shows: the part concerned and what can happen (codes below, translated in
crates/caruspex-vehicles/src/recalls.rs), date, country and number, and the official text in
its own language, shortened at the end of a sentence. It never says that one car is
concerned: only the maker can tell that from the VIN.

data/recalls/recalls.z: b"RCL1\\n", length of the directory (u32, little endian), the
directory (zlib), then one zlib block per brand. Directory: the day of the download, then
"brand<TAB>offset<TAB>length" per line. Block of a brand:

    R<TAB>country<TAB>number<TAB>YYYYMMDD<TAB>parts<TAB>risks<TAB>flags<TAB>text
    G<TAB>model<TAB>generation<TAB>recall:from-to recall:from-to ...

recall is the position among the R lines, newest first. The app unpacks the block of one
brand when its page opens and keeps nothing.
"""

from __future__ import annotations

import collections
import csv
import datetime
import importlib.util
import io
import os
import random
import re
import struct
import sys
import time
import urllib.parse
import urllib.request
import zipfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CACHE = os.path.join(os.environ.get("CARUSPEX_CACHE") or os.path.join(ROOT, ".cache"), "recalls")
TARGET = os.path.join(ROOT, "data", "recalls", "recalls.z")

RDW = "https://opendata.rdw.nl/resource/"
NHTSA = "https://static.nhtsa.gov/odi/ffdd/rcl/"
NHTSA_FILES = ["FLAT_RCL_POST_2010.zip", "FLAT_RCL_PRE_2010.zip"]
USER_AGENT = "Caruspex source check"
PAUSE = 1.1       # robots.txt of the RDW asks for one second between two requests

FIRST_YEAR = 1996  # older cars have no OBD-II socket
SAMPLE = 120       # cars looked at per Dutch recall
PLATES = 400       # cars per question to the register
NUMBERS = 60       # recalls per question for their cars
MIN_SHARE = 0.05
MIN_CARS = 2
SIDE_BY_SIDE = 4   # years together that are more than a change-over
TEXT_MAX = {"nl": 320, "us": 240}

MAGIC = b"RCL1\n"

# Parts, one letter each; the app has the names in recalls.rs.
PARTS_NL = [
    ("beschermingsmiddelen inzittenden", "a"), ("motor inclusief", "m"), ("elektrische installatie", "e"),
    ("reminrichting", "b"), ("assen, wielen", "w"), ("stuurinrichting", "s"), ("ophanging", "u"),
    ("krachtoverbrenging", "d"), ("deuren, motorkap", "o"), ("ruiten, ruitenwissers", "v"), ("zitplaatsen", "t"),
    ("lichten", "l"), ("algemene bouwwijze", "c"), ("carrosserie (diverse)", "c"), ("verbinding tussen", "h"),
    ("diversen", "x"), ("onderdelen van", "x"),
]
PARTS_US = [
    ("AIR BAG", "a"), ("SEAT BELT", "a"), ("CHILD SEAT", "t"), ("SEATS", "t"), ("ENGINE", "m"), ("FUEL", "f"),
    ("ELECTRICAL", "e"), ("SERVICE BRAKES", "b"), ("PARKING BRAKE", "b"), ("ELECTRONIC STABILITY", "b"),
    ("TRACTION CONTROL", "b"), ("WHEELS", "w"), ("TIRES", "w"), ("STEERING", "s"), ("SUSPENSION", "u"),
    ("POWER TRAIN", "d"), ("LATCHES", "o"), ("VISIBILITY", "v"), ("EXTERIOR LIGHTING", "l"),
    ("INTERIOR LIGHTING", "l"), ("STRUCTURE", "c"), ("TRAILER", "h"), ("VEHICLE SPEED CONTROL", "g"),
    ("BACK OVER", "k"), ("FORWARD COLLISION", "r"), ("LANE DEPARTURE", "r"), ("HYBRID", "y"),
]
RISKS_NL = {"ONG": "c", "TEL": "i", "BRA": "f", "MIL": "p"}

# Who recalls a car of its own. Recalls of converters (wheelchair lifts, hearses, campers) name
# the make of the base car too and would end up with every car of that model.
MAKERS = re.compile(
    r"volkswagen|audi|porsche|bentley|lamborghini|bmw|rolls|mercedes|daimler|smart|ford motor|general motors|"
    r"\bgm\b|chrysler|fca|fiat|ferrari|maserati|alfa|toyota|honda|nissan|mazda|mitsubishi|subaru|fuji heavy|"
    r"suzuki|isuzu|hyundai|kia|genesis|volvo|polestar|saab|jaguar|land rover|tesla|rivian|lucid|fisker|vinfast|"
    r"aston|lotus|mclaren|mini|daewoo|stellantis|ineos|karma|bugatti|"
    r"arcimoto|polaris|saleen|think north|koenigsegg|pagani|lordstown|\bgem\b|am general|\bcoda\b|campagna|"
    r"morgan motor|faraday|rimac|wheego|qingqi", re.I)
# Both sources list motorcycles under the same make, and their names start like the codes of cars:
# a Gold Wing "GL1800" like the WR-V (GL), a "CB500F" like an Accord (CB), a "K 1600 GT" like the Glas.
MOTORCYCLES = {
    "Honda": re.compile(r"(?:HONDA )?(?!S ?\d)[A-Z]{1,3} ?\d{2,4}(?!\d)", re.I),
    "BMW": re.compile(r"(?:BMW )?(?:[CFGKRS] ?\d{3,4}|CE ?0\d|HP ?\d)(?!\d)", re.I),
}
# Names in the sources that start like another car: (brand, name, what it means), "" for a name
# that says nothing. Each one was looked up in the recalls it comes from.
RENAMED = [(brand, re.compile(name, re.I), means) for brand, name, means in (
    ("Audi", r"S6\b.*E-TRON", "A6 e-tron"),
    ("Audi", r"Q8 (SPORTBACK|SB|SUV) .*E-TRON", "Q8 e-tron"),
    ("Bentley", r"CONTINENTAL FS\b", "Continental Flying Spur"),
    ("Chevrolet", r"C20$|T[ -]SERIES", ""),  # American pickup and medium duty truck
    ("Ford", r"POLICE INTERCEPTOR SEDAN", "Taurus"),
    ("Ford", r"POLICE INTERCEPTOR UTILIT", "Explorer"),
    ("Jeep", r"(GR\.?|GRND) CHEROKEE", "Grand Cherokee"),
    ("Nissan", r"\d+\.\d+$", ""),
    ("Renault", r"KANGOO EXPRESS", "Kangoo"),
    ("Renault", r"MEGANE E-TECH (PLUG-IN )?HYBRID", "Megane"),
    ("Toyota", r"COROLLA MATRIX", "Matrix"),
    ("Volkswagen", r"(GTI|R32)$", "Golf"),  # models of their own in the USA
    ("Volkswagen", r"CABRIO$", "Golf Cabriolet"),
    ("Volkswagen", r"GRAND CALIFORNIA", "Crafter"),
    ("Škoda", r"OCTAVIA COMBI", "Octavia"),  # the catalog has the name for the one of 1961
)]
# Built in the years of the data, but not sold in the two countries: there a "Beetle" is the New
# Beetle and a "Tourneo" no Chinese Transit Custom.
NOT_SOLD = {("Volkswagen", "Käfer"), ("Ford", "Transit Custom (China)")}


def tool(name: str):
    path = os.path.join(ROOT, "tools", name + ".py")
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


# ---------------------------------------------------------------------------
# Download
# ---------------------------------------------------------------------------

def ask(resource: str, **params: str):
    """One request to the RDW, the open answer. Waits before it and tries again after a failure."""
    url = f"{RDW}{resource}.csv?" + urllib.parse.urlencode({"$" + k: v for k, v in params.items()}, safe="$,()'*")
    for attempt in range(5):
        time.sleep(PAUSE if not attempt else 15 * attempt)
        try:
            request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
            return urllib.request.urlopen(request, timeout=300)
        except OSError as e:
            problem = e
    raise SystemExit(f"error: {resource}: {problem}")


def rows_of(answer):
    return csv.DictReader(io.TextIOWrapper(answer, encoding="utf-8", newline=""))


def save(name: str, blocks) -> None:
    path = os.path.join(CACHE, name)
    with open(path + ".part", "wb") as f:
        for block in blocks:
            f.write(block)
    os.replace(path + ".part", path)


def pieces(answer):
    with answer:
        while block := answer.read(1 << 16):
            yield block


def do_fetch() -> int:
    os.makedirs(CACHE, exist_ok=True)
    save("actions.csv", pieces(ask("af5r-44mf", limit="50000", select=(
        "referentiecode_rdw,publicatiedatum_rdw,datum_melding_bij_rdw,categorie_defect,omschrijving_defect"))))
    save("names.csv", pieces(ask("mu2x-mu5e", limit="200000")))
    save("risks.csv", pieces(ask("9ihi-jgpf", limit="50000", select="referentiecode_rdw,code_mogelijk_gevaar")))
    for name in NHTSA_FILES:
        request = urllib.request.Request(NHTSA + name, headers={"User-Agent": USER_AGENT})
        save(name, pieces(urllib.request.urlopen(request, timeout=300)))
    save("day.txt", [datetime.date.today().strftime("%Y%m%d").encode()])
    fetch_years()
    return 0


def read_csv(name: str):
    with open(os.path.join(CACHE, name), encoding="utf-8", newline="") as f:
        yield from csv.DictReader(f)


def joined(old: list[list], new: list[list]) -> list[list]:
    """Two samples of the same recalls, the larger count of each line. A sample misses rare models:
    without the earlier one they would come and go with every download."""
    cars: dict[tuple, int] = {}
    for *key, n in [*old, *new]:
        cars[tuple(key)] = max(int(n), cars.get(tuple(key), 0))
    known = {key[0] for key, n in cars.items() if n}
    return sorted([*key, n] for key, n in cars.items() if n or key[0] not in known)


def fetch_years() -> None:
    """years.csv: recall, make, trade name, year of first registration, cars in the sample.

    One part per year of the recall number, so that a broken run goes on where it stopped. The
    lists of this year and the last one still grow, so they are read again and joined. Of the older ones only
    recalls not asked for yet: new ones, and those of makes the catalog did not have. A recall
    without cars is kept as a line with 0 cars, else it would be asked for every time."""
    coverage = tool("coverage")
    makes = coverage.brand_names(coverage.load_catalog())
    wanted = collections.defaultdict(set)
    for row in read_csv("names.csv"):
        if coverage.split_make(row["merk"], row["type"], makes)[0]:
            wanted[row["referentiecode_rdw"][:5]].add(row["referentiecode_rdw"])
    this_year = datetime.date.today().year
    growing = {f"MGP{year % 100:02}" for year in (this_year, this_year - 1)}
    for prefix in sorted(wanted):
        name = f"years-{prefix}.csv"
        path = os.path.join(CACHE, name)
        known = [list(row.values()) for row in read_csv(name)] if os.path.exists(path) else []
        again = prefix in growing or not known
        missing = wanted[prefix] if again else wanted[prefix] - {row[0] for row in known}
        if not missing:
            continue
        some = sorted(missing)
        where = [f"starts_with(referentiecode_rdw,'{prefix}')"] if again else [
            "referentiecode_rdw in(" + ",".join(f"'{n}'" for n in some[i:i + NUMBERS]) + ")"
            for i in range(0, len(some), NUMBERS)]
        counts = sample_years(prefix, missing, where)
        found = {k[0] for k in counts}
        rows = joined(known, [[*key, n] for key, n in counts.items()] + [[n, "", "", "", 0] for n in missing - found])
        with open(path + ".part", "w", encoding="utf-8", newline="\n") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow(["recall", "make", "name", "year", "cars"])
            writer.writerows(rows)
        os.replace(path + ".part", path)
        print(f"{prefix}: asked for {len(missing)} of {len(wanted[prefix])} recalls, {len(found)} with cars", flush=True)


def sample_years(prefix: str, wanted: set[str], questions: list[str]) -> collections.Counter:
    chance = random.Random(prefix)
    sample: dict[str, list[str]] = collections.defaultdict(list)
    seen: collections.Counter = collections.Counter()
    for where in questions:
        with ask("t49b-isb7", select="referentiecode_rdw,kenteken", where=where, limit="9000000") as answer:
            for row in rows_of(answer):
                recall = row["referentiecode_rdw"]
                if recall not in wanted:
                    continue
                seen[recall] += 1
                if len(sample[recall]) < SAMPLE:
                    sample[recall].append(row["kenteken"])
                elif (i := chance.randrange(seen[recall])) < SAMPLE:
                    sample[recall][i] = row["kenteken"]
    recalls_of = collections.defaultdict(list)
    for recall, plates in sample.items():
        for plate in plates:
            recalls_of[plate].append(recall)
    plates, counts = sorted(recalls_of), collections.Counter()
    for i in range(0, len(plates), PLATES):
        some = ",".join(f"'{p}'" for p in plates[i:i + PLATES])
        with ask("m9d7-ebf2", select="kenteken,merk,handelsbenaming,datum_eerste_toelating",
                 where=f"kenteken in({some})", limit=str(PLATES)) as answer:
            for row in rows_of(answer):
                year = row["datum_eerste_toelating"][:4]
                for recall in recalls_of[row["kenteken"]]:
                    counts[(recall, row["merk"], row["handelsbenaming"], year)] += 1
    return counts


# ---------------------------------------------------------------------------
# Texts and codes
# ---------------------------------------------------------------------------

def shorten(text: str, most: int) -> str:
    """The first sentences that fit; a longer first sentence ends at a word with an ellipsis."""
    text = " ".join(text.replace("\ufffd", "'").split())
    if len(text) <= most:
        return text
    end = max((m.end() for m in re.finditer(r"[.!?](?= )", text[:most + 1])), default=0)
    if end >= 40:
        return text[:end]
    return text[:most].rsplit(" ", 1)[0].rstrip(",;:") + " ..."


def defect_us(text: str) -> str:
    """The defect itself, without the sentence that only lists the cars and the one on the standard."""
    text = " ".join(text.split())
    sentences = re.split(r"(?<=[a-z)\"0-9][.])\s+(?=[A-Z])|(?<=[A-Z)][A-Z)][.])\s+(?=[A-Z])", text)
    lists = r"(?i)\b(?:is|are) (?:being )?recall(?:ing|ed)\b|^vehicle description:|^(?:additionally|also)\b.*\bvehicles\b"
    while len(sentences) > 1 and re.search(lists, sentences[0]):
        sentences = sentences[1:]
    standard = r"(?i)as such, |accordingly, |th(?:ese|e affected|is) vehicles? (?:do(?:es)? not|fails? to) (?:comply|conform)|this does not (?:comply|conform)"
    kept = " ".join([s for s in sentences if not re.match(standard, s)] or sentences)
    # "ON CERTAIN PASSENGER VEHICLES, THE ..." of the older texts
    return re.sub(r"^ON CERTAIN [^,.]*VEHICLES, (?=[A-Z])", "", kept)


def part_nl(category: str) -> str:
    text = category.lower()
    return next((code for key, code in PARTS_NL if key in text), "x")


def part_us(component: str) -> str:
    return next((code for key, code in PARTS_US if component.upper().startswith(key)), "x")


def risks_us(text: str) -> str:
    text = " ".join(text.lower().split())
    out = ""
    if re.search(r"(?:risk|likelihood|chance|possibility) of (?:a |an )?(?:vehicle |motor vehicle )?(?:crash|accident|collision)|"
                 r"(?:result|resulting|cause|causing|lead|leading) (?:in |to )?(?:a |an )?(?:vehicle )?(?:crash|accident|collision)|"
                 r"los[se]\w* (?:of )?(?:vehicle )?control", text):
        out += "c"
    if "injur" in text or "death" in text:
        out += "i"
    if re.search(r"\bfires?\b", text):
        out += "f"
    return out


# ---------------------------------------------------------------------------
# Matching
# ---------------------------------------------------------------------------

class Catalog:
    def __init__(self) -> None:
        self.coverage = tool("coverage")
        self.rows = self.coverage.load_catalog()
        self.makes = self.coverage.brand_names(self.rows)
        self.by_brand, self.by_model = collections.defaultdict(list), collections.defaultdict(list)
        for g in self.rows:
            self.by_brand[g.brand].append(g)
            self.by_model[(g.brand, g.model)].append(g)
        self.by_key = {g.key: g for g in self.rows}
        self.known: dict[tuple[str, str], list] = {}

    def hits(self, make: str, name: str) -> list:
        key = (make, name)
        if key not in self.known:
            brand, rest = self.coverage.split_make(make, name, self.makes)
            if brand in MOTORCYCLES and MOTORCYCLES[brand].match(name.strip()):
                rest = ""
            rest = next((means for b, wrong, means in RENAMED if b == brand and wrong.match(rest)), rest)
            found = self.coverage.find(brand, rest, self.by_brand) if brand and rest else []
            self.known[key] = [(g, alias) for g, alias in found if (g.brand, g.model) not in NOT_SOLD]
        return self.known[key]

    def side_by_side(self, a: tuple, b: tuple) -> bool:
        """Whether two generations were sold together for longer than a change-over takes."""
        a, b = self.by_key[a], self.by_key[b]
        return min(a.last, b.last) - max(a.start, b.start) >= SIDE_BY_SIDE

    def enough(self, n: int, total: int, us: bool) -> bool:
        """Whether n of the cars sampled of a model are more than wrong entries. The US list has no cars."""
        return us or total < 20 or (n >= MIN_CARS and n >= MIN_SHARE * total)

    def generations(self, cars: collections.Counter, us: bool) -> dict:
        """(make, name, year) -> cars of one recall, as generation key -> (first year, last year)."""
        # A successor can have another model name (Mini and Cooper, Vito and V-Klasse), so the years
        # speak for all generations a trade name can mean, not only for those of one model.
        entries = []  # (year, cars, generations the name can mean, those it means in that year)
        for (make, name, year), n in cars.items():
            hits = [g for g, _ in self.hits(make, name)]
            entries.append((year, n, hits, [g.key for g in self.coverage.place(self.hits(make, name), year, us, self.by_model)]))
        named, alone = collections.Counter(), collections.Counter()  # cars whose name can mean the model, only this row
        for _, n, hits, keys in entries:
            for model in {(g.brand, g.model) for g in hits}:
                named[model] += n
            if len(keys) == 1:
                alone[keys[0]] += n
        # A few cars registered late do not speak for the successor.
        certain = {key for key, n in alone.items() if self.enough(n, named[key[:2]], us)}
        years = collections.defaultdict(collections.Counter)
        for year, n, hits, keys in entries:
            sure = [g.key for g in hits if g.key in certain and (g.key in keys or g.start <= year <= g.last)]
            for key in dict.fromkeys(keys + sure):
                if key in sure or all(self.side_by_side(key, s) for s in sure):
                    years[key][year] += n
        out = {}
        for key, counted in years.items():
            n = sum(counted.values())
            if self.enough(n, named[key[:2]], us):
                # A single stray year at the edge is a car registered late or a typing error.
                good = [y for y, c in counted.items() if us or c >= 0.02 * n]
                out[key] = (min(good), max(good))
        return out


def readable(text: str) -> str:
    """Quotation marks and dashes of old Windows texts, which the US file carries as control characters."""
    return re.sub("[\x80-\x9f]", lambda m: m[0].encode("latin-1").decode("cp1252", "ignore"), text)


def reported(told: str, published: str) -> str:
    """The day of a Dutch recall. The register writes a new date over one of the two when an old
    recall is changed, so the earlier one counts."""
    return min(filter(None, (told, published)), default="")


def read_nl(catalog: Catalog, lost: collections.Counter):
    cars = collections.defaultdict(collections.Counter)
    for name in sorted(os.listdir(CACHE)):
        if re.fullmatch(r"years-\w+\.csv", name):
            for row in read_csv(name):
                if row["year"].isdigit() and int(row["year"]) >= FIRST_YEAR:
                    cars[row["recall"]][(row["make"], row["name"], int(row["year"]))] += int(row["cars"])
    risks = collections.defaultdict(set)
    for row in read_csv("risks.csv"):
        risks[row["referentiecode_rdw"]].add(RISKS_NL.get(row["code_mogelijk_gevaar"], ""))
    for row in read_csv("actions.csv"):
        number = row["referentiecode_rdw"]
        if number not in cars:
            lost["nl without cars of the catalog's makes"] += 1
            continue
        where = catalog.generations(cars[number], False)
        if not where:
            lost["nl fits no generation"] += 1
            continue
        yield where, ("nl", number, reported(row["datum_melding_bij_rdw"], row["publicatiedatum_rdw"]),
                      part_nl(row["categorie_defect"]), "".join(r for r in "cifp" if r in risks[number]), "",
                      shorten(row["omschrijving_defect"], TEXT_MAX["nl"]))


def read_us(catalog: Catalog, lost: collections.Counter):
    found: dict[str, list] = {}
    for file in NHTSA_FILES:
        with zipfile.ZipFile(os.path.join(CACHE, file)) as z, z.open(z.namelist()[0]) as f:
            for line in io.TextIOWrapper(f, encoding="utf-8", errors="replace", newline="\n"):
                p = line.rstrip("\r\n").split("\t")
                if len(p) < 24 or p[10] != "V" or not p[4].isdigit() or not FIRST_YEAR <= int(p[4]) <= 2100:
                    continue
                if p[6].startswith("EQUIPMENT ADAPTIVE") or not MAKERS.search(p[7] + " " + p[14]):
                    continue
                if not catalog.hits(p[2], p[3]):
                    continue
                flags = ("d" if p[27:28] == ["Yes"] else "") + ("o" if p[28:29] == ["Yes"] else "")
                entry = found.setdefault(p[1], [p[15], [], p[20], flags, p[19], collections.Counter()])
                if part_us(p[6]) not in entry[1]:
                    entry[1].append(part_us(p[6]))
                entry[5][(p[2], p[3], int(p[4]))] += 1
    for number, (day, parts, consequence, flags, defect, cars) in found.items():
        where = catalog.generations(cars, True)
        if not where:
            lost["us fits no generation"] += 1
            continue
        yield where, ("us", number, day, "".join(parts[:3]), risks_us(consequence), flags,
                      shorten(defect_us(readable(defect)), TEXT_MAX["us"]))


def pack(recalls, day: str) -> tuple[bytes, dict]:
    """The file and what is in it: brand -> (recalls, generations)."""
    brands = collections.defaultdict(lambda: (set(), collections.defaultdict(list)))
    for where, recall in recalls:
        for (brand, model, generation), years in where.items():
            brands[brand][0].add(recall)
            brands[brand][1][(model, generation)].append((recall, years))
    directory, body, facts = [day], b"", {}
    for brand in sorted(brands):
        rows, generations = brands[brand]
        order = sorted(rows, key=lambda r: (r[2], r[1]), reverse=True)
        place = {r: i for i, r in enumerate(order)}
        lines = ["R\t" + "\t".join(r) for r in order]
        for (model, generation), entries in sorted(generations.items()):
            listed = " ".join(f"{place[r]}:{a}-{b}" for r, (a, b) in sorted(entries, key=lambda e: place[e[0]]))
            lines.append(f"G\t{model}\t{generation}\t{listed}")
        block = zlib.compress("\n".join(lines).encode("utf-8"), 9)
        directory.append(f"{brand}\t{len(body)}\t{len(block)}")
        body += block
        facts[brand] = (len(order), len(generations))
    head = zlib.compress("\n".join(directory).encode("utf-8"), 9)
    return MAGIC + struct.pack("<I", len(head)) + head + body, facts


def convert() -> int:
    catalog, lost = Catalog(), collections.Counter()
    with open(os.path.join(CACHE, "day.txt"), encoding="ascii") as f:
        day = f.read().strip()
    recalls = list(read_nl(catalog, lost)) + list(read_us(catalog, lost))
    data, facts = pack(recalls, day)
    os.makedirs(os.path.dirname(TARGET), exist_ok=True)
    with open(TARGET, "wb") as f:
        f.write(data)
    countries = collections.Counter(r[0] for _, r in recalls)
    rows = {key for where, _ in recalls for key in where}
    print(f"{TARGET}: {len(data)} bytes, {countries['nl']} Dutch and {countries['us']} US recalls, "
          f"{len(rows)} of {len(catalog.rows)} generations, {len(facts)} brands")
    for what, n in lost.most_common():
        print(f"left out, {what}: {n}")
    return 0


# ---------------------------------------------------------------------------
# Checks without network
# ---------------------------------------------------------------------------

def do_selftest() -> int:
    catalog = Catalog()
    golf = {g.generation: g for g in catalog.by_model[("Volkswagen", "Golf")]}
    seventh, eighth = next(g for n, g in golf.items() if "VII" in n and "VIII" not in n), \
        next(g for n, g in golf.items() if "VIII" in n)

    def cars(*entries):
        return collections.Counter({(make, name, year): n for make, name, year, n in entries})

    both = seventh.last  # sold as the seventh and the eighth
    checks = [
        ("the year both were sold goes with the other years",
         catalog.generations(cars(("VOLKSWAGEN", "GOLF", both, 40), ("VOLKSWAGEN", "GOLF", both + 2, 60)), False),
         {eighth.key: (both, both + 2)}),
        ("a single stray car gives no recall",
         catalog.generations(cars(("VOLKSWAGEN", "GOLF", both - 4, 99), ("VOLKSWAGEN", "GOLF", both + 3, 1)), False),
         {seventh.key: (both - 4, both - 4)}),
        ("sold side by side for years: the recall goes to both",
         catalog.generations(cars(("RAM", "1500", 2018, 1), ("RAM", "1500", 2019, 1)), True),
         {("Ram", "1500", "IV"): (2018, 2019), ("Ram", "1500", "V"): (2019, 2019)}),
        ("a successor with another model name gets no recall for a few late cars",
         catalog.generations(cars(("MINI", "COOPER SE", 2020, 32), ("MINI", "COOPER SE", 2023, 24),
                                  ("MINI", "COOPER SE", 2024, 2)), False), {("Mini", "Mini", "F56"): (2020, 2024)}),
        ("a motorcycle is no car",
         catalog.generations(cars(("HONDA", "GL1800", 2018, 50), ("HONDA", "CB500FA", 2014, 50),
                                  ("HONDA", "HONDA ST1300A", 2010, 9), ("BMW", "K 1600 GT", 2014, 50)), False), {}),
        ("a car with a short name stays one",
         sorted(k[1] for k in catalog.generations(cars(("HONDA", "S2000", 2005, 9), ("HONDA", "CR-V", 2015, 9),
                                                       ("BMW", "X5", 2015, 9)), False)), ["CR-V", "S2000", "X5"]),
        ("names that start like another car",
         [sorted({f"{k[1]} {k[2]}" for k in catalog.generations(cars((make, name, year, 9)), us)})
          for make, name, year, us in (
              ("VOLKSWAGEN", "BEETLE", 2002, True), ("FORD", "POLICE INTERCEPTOR UTILITY", 2014, True),
              ("CHEVROLET", "T SERIES", 2007, True), ("JEEP", "GR. CHEROKEE", 2007, False),
              ("AUDI", "S6 SPORTBACK E-TRON", 2025, True), ("RENAULT", "KANGOO EXPRESS Z.E.", 2015, False),
              ("RENAULT", "MEGANE E-TECH PLUG-IN HYBRID", 2021, False), ("VOLKSWAGEN", "GTI", 2022, True),
              ("VOLKSWAGEN", "CABRIO", 2000, True), ("SKODA", "OCTAVIA COMBI", 2015, False))],
         [["New Beetle I"], ["Explorer V"], [], ["Grand Cherokee WK"], ["A6 e-tron C9"], ["Kangoo II"], ["Mégane IV"], ["Golf VIII"],
          ["Golf Cabriolet III"], ["Octavia III"]]),
        ("an apostrophe of an old text", readable("THE DRIVER\x92S SEAT"), "THE DRIVER\u2019S SEAT"),
        ("a new sample adds to the old one",
         joined([["A", "FORD", "KA", "2010", "3"], ["A", "FORD", "KUGA", "2010", "1"], ["B", "", "", "", "0"]],
                [["A", "FORD", "KA", "2010", 5], ["B", "FORD", "KA", "2011", 1], ["C", "", "", "", 0]]),
         [["A", "FORD", "KA", "2010", 5], ["A", "FORD", "KUGA", "2010", 1], ["B", "FORD", "KA", "2011", 1],
          ["C", "", "", "", 0]]),
        ("a changed recall keeps its first day", [reported("20241219", "20220711"), reported("", "20261124")],
         ["20220711", "20261124"]),
        ("a make that is not in the catalog", catalog.generations(cars(("HOBBY", "DIVERSE", 2015, 50)), False), {}),
        ("the list of cars goes, the defect stays",
         defect_us("Ford Motor Company (Ford) is recalling certain 2020 Escape vehicles.  The hose may leak.  "
                   "As such, these vehicles fail to comply with the requirements of FMVSS 301."), "The hose may leak."),
        ("a second list of cars goes too",
         defect_us("Volkswagen (Volkswagen) is recalling certain 2016 Golf vehicles.  Additionally, certain 2017 Audi Q7 "
                   "vehicles.  The bolts may break."), "The bolts may break."),
        ("the older texts too", defect_us("VEHICLE DESCRIPTION: PASSENGER VEHICLES. THE HOSE CAN LEAK."),
         "THE HOSE CAN LEAK."),
        ("a long text ends with a sentence", shorten("De slang kan lekken door een fout in de productie. " * 9, 120),
         "De slang kan lekken door een fout in de productie. De slang kan lekken door een fout in de productie."),
        ("crash as a cause, not as a result", risks_us("In the event of a crash, the risk of injury is increased."), "i"),
        ("crash as a result", risks_us("A loss of power increases the risk of a crash."), "c"),
        ("fire", risks_us("A FUEL LEAK COULD RESULT IN A FIRE."), "f"),
        ("part, Dutch", part_nl("Motorrijtuigen en aanhangwagens - stuurinrichting"), "s"),
        ("part, US", part_us("AIR BAGS:FRONTAL"), "a"),
    ]
    bad = [(name, got, want) for name, got, want in checks if got != want]
    for name, got, want in bad:
        print(f"{name}: got {got!r}, expected {want!r}", file=sys.stderr)
    print(f"{len(checks) - len(bad)} of {len(checks)} checks passed")
    return 1 if bad else 0


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    if args == ["--fetch"]:
        return do_fetch()
    if args == ["--selftest"]:
        return do_selftest()
    if not args:
        return convert()
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
