"""Dimensions and first registrations from the Dutch vehicle register (CC0).

The RDW, the Dutch vehicle authority, publishes its register as open data:
"Open Data RDW: Gekentekende voertuigen" (data set m9d7-ebf2) and the fuels of
every vehicle (8ys7-d773), both CC0. Since about 1998 a row has the length and
wheelbase of the type approval, since 2016 width and height as well, in whole
centimetres. That is the only free source with the outer dimensions of nearly
every car sold in Europe, and the quickest one for new models.

    py -I tools/gen_rdw.py --fetch          count the register per year, keep it in .cache/rdw/
    py -I tools/gen_rdw.py --match          match the cache to the catalog, write data/rdw/dimensions.csv
    py -I tools/gen_rdw.py --lookup KIA EV2 first registrations, type approvals, size and
                                            fuels of one model, the facts for a new catalog row
    py -I tools/gen_rdw.py --selftest       check the choice of the values

tools/gen_dimensions.py reads data/rdw/dimensions.csv. The makers' own values
(data/dimensions_manual.csv) and Wikidata come first, the register fills what
they leave empty.

--fetch asks for counts only (make, trade name, body, size), one request per
year of first registration with a pause in between; no number plate leaves the
server. The answers are read line by line and summed up, they are never held
in memory as a whole.

Choice of the values. A car counts for a generation when its trade name
belongs to the catalog model and its year of first registration lies in the
production years. The first and last year are left out where another
generation of the model was sold too, because the register does not name
generations. Where the register has enough cars with the body of the catalog
row (hatchback, saloon, ...) only those count, so that an estate sold more
often than the hatchback does not give its length. Wheelbase first: the most
common one. Then, among the cars with that wheelbase, the most common length,
width and height. So a row holds sizes that were registered together, never an
average. A generation is skipped when fewer than MIN_CARS cars have the value,
when the most common wheelbase covers less than half of the cars (two body
versions, or two models under one name) or when it stands in SKIP: a gap is
better than a wrong size.
"""

from __future__ import annotations

import collections
import csv
import io
import json
import os
import sys
import time
import urllib.parse
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CACHE = os.path.join(ROOT, ".cache", "rdw")
VEHICLES = os.path.join(ROOT, "data", "vehicles")
TABLE = os.path.join(ROOT, "data", "rdw", "dimensions.csv")

CARS = "https://opendata.rdw.nl/resource/m9d7-ebf2"
FUELS = "https://opendata.rdw.nl/resource/8ys7-d773"
USER_AGENT = "Caruspex source check"
PAUSE = 1.5  # robots.txt asks for one second between two requests
FIRST_YEAR = 1996
PAGE = 50000

MIN_CARS = 10
FIELDS = ["length", "width", "height", "wheelbase"]
RDW_FIELDS = ["lengte", "breedte", "hoogte_voertuig", "wielbasis"]
# Sane range in centimetres, as in gen_dimensions.py.
RANGES = {"length": (200, 700), "width": (120, 270), "height": (100, 280), "wheelbase": (150, 460)}
# Body of a catalog row -> "inrichting" of the register. An SUV is a
# stationwagen, a hatchback or an MPV there, so those rows take every body.
BODIES = {"Hatchback": "hatchback", "Sedan": "sedan", "Estate": "stationwagen", "Coupe": "coupe",
          "Convertible": "cabriolet", "Roadster": "cabriolet", "Mpv": "MPV"}
# Generations whose rows in the register are known to mislead.
SKIP = {
    ("Addax", "MT", "I"): "a delivery vehicle too short for the drawing of a van",
    ("Citroën", "C4 Picasso", "II"): "the Grand C4 Picasso has the same trade name and is sold more often",
    ("Fiat", "Panda", "III"): "the hatchbacks named Panda are the Grande Panda, the Panda itself is an MPV there",
    ("Peugeot", "308", "I"): "half of the hatchbacks carry the wheelbase 2730 mm, the others 2610 mm",
    ("Toyota", "Corolla", "E210"): "the Corolla Cross is registered as a hatchback named Corolla",
    ("Subaru", "Legacy", "BN"): "most of them are the raised Outback, which is registered as a Legacy",
    ("Subaru", "BRZ", "ZC6"): "the height of 1430 mm is far off, the car is about 1285 mm high",
    ("Lexus", "IS", "XE20"): "4660 mm is far off for the saloon, which is about 4580 mm long",
    ("Renault", "Laguna", "III"): "the length of 4800 mm is the estate",
    ("SEAT", "Leon", "IV"): "the length of 4640 mm is the estate, which is registered as a hatchback",
    ("Cupra", "Leon", "IV"): "the length of 4660 mm is the estate, which is registered as a hatchback",
    ("Kia", "Cee'd", "ED"): "the length of 4490 mm is the estate, the hatchback is about 4240 mm long",
    ("SEAT", "Altea", "I"): "the length of 4470 mm is the Altea XL",
    ("Opel", "Omega", "B"): "the length of 4900 mm is the estate",
}
HEADER = ["brand", "model", "generation"] + FIELDS + ["cars", "years"]


# ---------------------------------------------------------------------------
# Download
# ---------------------------------------------------------------------------

def ask(base: str, kind: str, **params: str):
    """One request, the open answer. Waits before it, so that every caller keeps the pause."""
    time.sleep(PAUSE)
    query = urllib.parse.urlencode({"$" + k: v for k, v in params.items()})
    request = urllib.request.Request(f"{base}.{kind}?{query}", headers={"User-Agent": USER_AGENT})
    return urllib.request.urlopen(request, timeout=300)


def do_fetch(last_year: int) -> int:
    os.makedirs(CACHE, exist_ok=True)
    group = ",".join(["merk", "handelsbenaming", "inrichting"] + RDW_FIELDS)
    for year in range(FIRST_YEAR, last_year + 1):
        path = os.path.join(CACHE, f"{year}.csv")
        if os.path.exists(path) and year < last_year:
            continue
        rows, offset = 0, 0
        with open(path + ".part", "w", encoding="utf-8", newline="\n") as out:
            while True:
                where = (f"europese_voertuigcategorie in('M1','N1') and wielbasis is not null and "
                         f"datum_eerste_toelating_dt between '{year}-01-01' and '{year}-12-31'")
                with ask(CARS, "csv", select=group + ",count(*) as n", where=where, group=group,
                         having="n>=2", order=group, limit=str(PAGE), offset=str(offset)) as answer:
                    got = 0
                    for line in io.TextIOWrapper(answer, encoding="utf-8", newline=""):
                        if got or not offset:
                            out.write(line)
                        got += 1
                rows += got - 1
                if got - 1 < PAGE:
                    break
                offset += PAGE
        os.replace(path + ".part", path)
        print(f"{year}: {rows} sizes")
    return 0


# ---------------------------------------------------------------------------
# Choice
# ---------------------------------------------------------------------------

def years_of(start: int, end: int, others: list[tuple[int, int]], last: int) -> set[int]:
    """The years of first registration that speak for one generation only."""
    end = end or last
    out = set(range(start, end + 1))
    for other_start, other_end in others:
        # A car is registered up to a year after its production.
        out -= set(range(other_start, (other_end or last) + 1 + (1 if other_end else 0)))
    return out


def choose(sizes: collections.Counter) -> tuple[dict[str, int], int]:
    """The most common wheelbase and, with it, the most common other sizes.

    sizes: (length, width, height, wheelbase) in cm -> cars, 0 for unknown."""
    values = dict.fromkeys(FIELDS, 0)
    bases: collections.Counter = collections.Counter()
    for (_, _, _, base), n in sizes.items():
        if base:
            bases[base] += n
    total = sum(bases.values())
    if total < MIN_CARS:
        return values, 0
    # One centimetre up or down is rounding of the same wheelbase.
    base, _ = min(bases.items(), key=lambda kv: (-kv[1], kv[0]))
    near = sum(n for b, n in bases.items() if abs(b - base) <= 1)
    if near * 2 < total:
        return values, 0
    values["wheelbase"] = base
    chosen = [(size, n) for size, n in sizes.items() if abs(size[3] - base) <= 1]
    for i, field in enumerate(FIELDS[:3]):
        low, high = RANGES[field]
        counts: collections.Counter = collections.Counter()
        for size, n in chosen:
            if low <= size[i] <= high and (field != "length" or size[i] > base):
                counts[size[i]] += n
        if sum(counts.values()) < MIN_CARS:
            continue
        values[field] = min(counts.items(), key=lambda kv: (-kv[1], kv[0]))[0]
        # Width and height have to belong to the chosen length.
        chosen = [(size, n) for size, n in chosen if size[i] == values[field]] or chosen
    return values, near


def of_body(bodies: dict[str, collections.Counter], body: str) -> collections.Counter:
    """The sizes of the catalog body, or of all when the register has too few of it."""
    own = bodies.get(BODIES.get(body, ""), collections.Counter())
    if sum(own.values()) >= MIN_CARS:
        return own
    return sum(bodies.values(), collections.Counter())


def names_module():
    """coverage.py knows how the trade names of the registers belong to the catalog."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    try:
        import coverage
    except ImportError:
        raise SystemExit("error: --match needs tools/coverage.py, it matches the trade names to the catalog")
    return coverage


def do_match() -> int:
    coverage = names_module()
    catalog = coverage.load_catalog()  # cars only
    makes = coverage.brand_names(catalog)
    by_brand, by_model = collections.defaultdict(list), collections.defaultdict(list)
    for g in catalog:
        by_brand[g.brand].append(g)
        by_model[(g.brand, g.model)].append(g)
    files = sorted(f for f in os.listdir(CACHE) if f.endswith(".csv"))
    if not files:
        raise SystemExit(f"error: nothing in {CACHE}, run --fetch first")
    last = int(files[-1][:4])
    # Which generations a year of first registration speaks for.
    speaks: dict[tuple[str, str, int], list] = collections.defaultdict(list)
    for (brand, model), rows in by_model.items():
        for g in rows:
            # The register is Dutch: a car sold elsewhere takes no year from one sold here.
            others = [(o.start, o.end) for o in rows if o is not g and (g.world or not o.world)]
            for year in years_of(g.start, g.end, others, last):
                speaks[(brand, model, year)].append(g)
    sizes: dict[int, dict] = collections.defaultdict(lambda: collections.defaultdict(collections.Counter))
    used: dict[int, set[int]] = collections.defaultdict(set)
    known: dict[tuple[str, str], list[tuple[str, str]]] = {}
    for name in files:
        year = int(name[:4])
        with io.open(os.path.join(CACHE, name), encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                key = (row["merk"], row["handelsbenaming"])
                if key not in known:
                    brand, rest = coverage.split_make(*key, makes)
                    found = coverage.find(brand, rest, by_brand) if brand else []
                    # Of several models one sold here, then one of that very name.
                    found = [f for f in found if not f[0].world] or found
                    if len({g.model for g, _ in found}) > 1:
                        found = [f for f in found if not f[1]]
                    models = {g.model for g, _ in found}
                    known[key] = [(brand, m) for m in sorted(models)]
                # Two models of one name (Cee'd and Ceed) are told apart by the year.
                now = [m for m in known[key] if (*m, year) in speaks]
                if len(now) != 1 or len(known[key]) > 1 and any(
                        o.start <= year <= o.last for m in known[key] if m not in now for o in by_model[m]):
                    continue
                size = tuple(int(float(row[f] or 0)) for f in RDW_FIELDS)
                for g in speaks[(*now[0], year)]:
                    sizes[id(g)][row["inrichting"]][size] += int(row["n"])
                    used[id(g)].add(year)
    out = []
    for key in SKIP:
        if key not in {g.key[:3] for g in catalog}:
            raise SystemExit(f"error: SKIP names no row of data/vehicles: {key}")
    for g in catalog:
        if not sizes.get(id(g)) or g.key[:3] in SKIP:
            continue
        values, cars = choose(of_body(sizes[id(g)], g.body))
        if not cars or not values["length"]:
            continue
        years = sorted(used[id(g)])
        out.append([g.brand, g.model, g.generation] + [values[f] * 10 or "" for f in FIELDS]
                   + [cars, f"{years[0]}-{years[-1]}"])
    out.sort()
    os.makedirs(os.path.dirname(TABLE), exist_ok=True)
    with open(TABLE, "w", encoding="utf-8", newline="\n") as f:
        f.write("# Outer dimensions per catalog generation from the Dutch vehicle register, \"Open Data RDW:\n"
                "# Gekentekende voertuigen\" (https://opendata.rdw.nl, CC0), by tools/gen_rdw.py --match.\n"
                "# Millimetres, exact to one centimetre: the size registered most often. cars is the number of\n"
                "# cars with that wheelbase, years their first registration. Do not edit by hand.\n")
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(HEADER)
        writer.writerows(out)
    print(f"{TABLE}: {len(out)} generations, {sum(1 for r in out if all(r[3:7]))} complete")
    return 0


# ---------------------------------------------------------------------------
# One model
# ---------------------------------------------------------------------------

def do_lookup(make: str, name: str) -> int:
    make, name = make.upper().replace("'", "''"), name.upper().replace("'", "''")
    where = (f"merk='{make}' and handelsbenaming like '%{name}%' and "
             "europese_voertuigcategorie in('M1','N1')")
    with ask(CARS, "json", where=where, group="y,t",
             select="date_trunc_ym(datum_eerste_toelating_dt) as y,typegoedkeuringsnummer as t,count(*) as n",
             order="y", limit="5000") as answer:
        approvals: dict[str, list] = collections.defaultdict(list)
        for row in json.load(answer):
            approval = "*".join(row.get("t", "-").split("*")[:3])
            approvals[approval].append((row.get("y", "")[:7], int(row["n"])))
    for approval, months in sorted(approvals.items(), key=lambda kv: kv[1][0]):
        print(f"{approval:24} {sum(n for _, n in months):7} cars, {months[0][0]} to {months[-1][0]}")
    with ask(CARS, "json", where=where, group=",".join(RDW_FIELDS + ["inrichting"]),
             select=",".join(RDW_FIELDS + ["inrichting"]) + ",count(*) as n", order="n desc", limit="5") as answer:
        for row in json.load(answer):
            print("size", [row.get(f) for f in RDW_FIELDS], row.get("inrichting"), row["n"])
    with ask(CARS, "json", where=where, select="kenteken", order="datum_eerste_toelating_dt desc",
             limit="150") as answer:
        plates = ",".join(f"'{row['kenteken']}'" for row in json.load(answer))
    if plates:
        with ask(FUELS, "json", where=f"kenteken in({plates})", group="brandstof_omschrijving,klasse",
                 select="brandstof_omschrijving,klasse_hybride_elektrisch_voertuig as klasse,count(*) as n",
                 order="n desc") as answer:
            for row in json.load(answer):
                print("fuel", row.get("brandstof_omschrijving"), row.get("klasse", ""), row["n"])
    return 0


def do_selftest() -> int:
    checks = [
        # The last year of the old and the first of the new generation say nothing.
        (years_of(2012, 2019, [(2019, 0)], 2026), set(range(2012, 2019))),
        (years_of(2019, 0, [(2012, 2019)], 2026), set(range(2021, 2027))),
        (years_of(2016, 0, [], 2018), {2016, 2017, 2018}),
        # Too few cars.
        (choose(collections.Counter({(426, 179, 145, 264): 9})), (dict.fromkeys(FIELDS, 0), 0)),
        # The most common size, the estate with the same wheelbase stays out.
        (choose(collections.Counter({(426, 179, 145, 264): 60, (456, 179, 148, 264): 40})),
         ({"length": 426, "width": 179, "height": 145, "wheelbase": 264}, 100)),
        # Two versions with no clear wheelbase.
        (choose(collections.Counter({(400, 170, 150, 250): 40, (450, 180, 150, 270): 35, (480, 180, 150, 290): 35})),
         (dict.fromkeys(FIELDS, 0), 0)),
        # The estate is sold more often, the row is the hatchback.
        (of_body({"hatchback": collections.Counter({(437, 181, 148, 266): 20}),
                  "stationwagen": collections.Counter({(470, 181, 150, 266): 90})}, "Hatchback"),
         collections.Counter({(437, 181, 148, 266): 20})),
        # Older cars have length and wheelbase only.
        (choose(collections.Counter({(420, 0, 0, 251): 30})),
         ({"length": 420, "width": 0, "height": 0, "wheelbase": 251}, 30)),
    ]
    bad = [i for i, (got, want) in enumerate(checks) if got != want]
    for i in bad:
        print(f"check {i}: got {checks[i][0]}, expected {checks[i][1]}", file=sys.stderr)
    print(f"{len(checks) - len(bad)} of {len(checks)} checks passed")
    return 1 if bad else 0


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    if args == ["--fetch"]:
        return do_fetch(time.gmtime().tm_year)
    if args == ["--match"]:
        return do_match()
    if args == ["--selftest"]:
        return do_selftest()
    if len(args) == 3 and args[0] == "--lookup":
        return do_lookup(args[1], args[2])
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
