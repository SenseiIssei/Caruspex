"""Defects found at roadworthiness tests per catalog generation, packed for the app.

    py -I tools/gen_defects.py --fetch      download one year of tests into the cache (2.2 GB)
    py -I tools/gen_defects.py --count      count them (some minutes, three processes)
    py -I tools/gen_defects.py              match the counts to the catalog, write data/defects/
    py -I tools/gen_defects.py --selftest   check matching, counting and packing (offline)

Source (licence in data/defects/README.md): DVSA, the British vehicle standards agency,
"Anonymised MOT tests and results", Open Government Licence v3.0. The files name no plate,
no VIN and no owner. --count adds the tests up by make, model, year of first use, age and
mileage and writes only these sums; no single test goes any further.

What counts. Normal tests (NT, no retests) of classes 4 and 7 (cars, vans up to 3.5 t) that
were passed, failed or passed after a repair within the hour (PRS). A test counts as failed at
the first go when it is F or PRS, as DVSA does for its initial failure rate. A defect counts
once per test and only if the car fails for it (types F and P): advisories and minor defects
depend much more on who is testing.

Matching. The models go to the catalog with the rules of tools/coverage.py, the year of first
use picks the generation. Cars that fit two generations (the year one followed the other, or a
name several cars share, see COLLECTIVE) count for none of them. A year in which that is most
cars of a generation is left out for it: the few others are a variant (see merged). The
comparison is with all cars and vans tested at the same age or the same mileage, those outside
the catalog included. Inside a band it is weighted the way the cars of the generation are spread
over it, by single years and by STEP kilometres: a generation that has only the oldest cars of a
band is compared with cars as old as these.

A group of tests gets into the file from MIN_TESTS tests on.

data/defects/defects.z: b"DEF1\\n", length of the directory (u32, little endian), the directory
(zlib), then one zlib block per brand. Directory: the year of the tests, then
"brand<TAB>offset<TAB>length" per line. Block of a brand: "model<TAB>generation<TAB>bands" per
line. Bands: separated by blanks, first the age bands, then the mileage bands, "" for one without
enough tests. A band is comma separated: tests, "failed:average", then "letter failed:average" for
every kind of defect that at least LISTED_FROM of 1000 tests had, all but the first in tests per
1000, the average that of all cars.
"""

from __future__ import annotations

import collections
import csv
import importlib.util
import io
import multiprocessing
import os
import re
import struct
import sys
import urllib.parse
import urllib.request
import zipfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CACHE = os.path.join(os.environ.get("CARUSPEX_CACHE") or os.path.join(ROOT, ".cache"), "dvsa")
TARGET = os.path.join(ROOT, "data", "defects", "defects.z")

YEAR = 2024
DVSA = "https://edh-dvsa-data-gov-uk-files-prod.s3.eu-west-1.amazonaws.com/"
FILES = {
    "result_2024.zip": "MOT testing data results (2024).zip",
    "item_2024.zip": "MOT Testing data failure item (2024).zip",
    "lookup.zip": "lookup.zip",
}
USER_AGENT = "Caruspex source check"

MAGIC = b"DEF1\n"
FIRST_YEAR = 1996   # older cars have no OBD-II socket
MIN_TESTS = 500
LISTED_FROM = 10
KM = 1.609344

# First year of each age band, first thousand km of each mileage band; the app has the same
# lists in defects.rs. British cars have their first test at three years.
AGES = [3, 5, 7, 9, 11, 13, 16, 20]
AGE_END = 30
MILEAGES = [0, 50, 100, 150, 200, 250]
BANDS = len(AGES) + len(MILEAGES)
STEP = 10           # thousand km
# Slots of --count: single years, then steps of mileage, the last one open.
YEARS = AGE_END - AGES[0]
STEPS = 31

# One letter per kind of defect: the first pattern that fits "path in the manual | wording".
# The app has the names in defects.rs.
KINDS = [
    ("", r"not tested|^Buses|^Seat belt installation|^Identification|^Speedometer|Trailer electrical|Towbar"),
    ("r", r"prescribed area|^Body, chassis, structure > (Integral vehicle structure|Chassis|Floor)"),
    ("p", r"^Brakes > Mechanical brake components > Brake linings"),
    ("d", r"^Brakes > Mechanical brake components > Brake discs"),
    ("h", r"^Brakes > (Rigid brake pipes|Flexible brake hoses)"),
    ("k", r"^Brakes > (Brake performance > Parking|Parking brake control)"),
    ("b", r"^Brakes > Brake performance"),
    ("a", r"^Brakes > ABS"),
    ("c", r"^Brakes"),
    ("t", r"^Steering > Steering linkage components > Track rod end"),
    ("s", r"^Steering"),
    ("f", r"^Suspension > Springs"),
    ("q", r"^Suspension > Shock absorbers"),
    ("i", r"^Suspension > Anti-roll bars"),
    ("w", r"^Suspension > Wheel bearings"),
    ("u", r"^Suspension"),
    ("m", r"^Tyres > Tyre pressure monitoring"),
    ("y", r"^Tyres"),
    ("z", r"^Road Wheels"),
    ("j", r"Headlamp aim"),
    ("l", r"> Headlamps"),
    ("n", r"> Registration plate lamp"),
    ("o", r"> Stop lamp"),
    ("g", r"> Direction indicators|> Hazard warning"),
    ("e", r"^Lamps"),
    ("v", r"^Visibility > (Wipers|Washers)"),
    ("x", r"^Visibility"),
    ("E", r"malfunction indicator lamp|engine MIL|> Exhaust emissions > .*warning lamp"),
    ("A", r"^Noise, emissions and leaks > Exhaust emissions"),
    ("L", r"^Noise, emissions and leaks > Fluid leaks"),
    ("X", r"^Body, chassis, structure > Exhaust system|^Noise"),
    ("F", r"^Body, chassis, structure > Fuel system"),
    ("G", r"^Seat belts and supplementary restraint systems > Seat belts"),
    ("S", r"^Seat belts and supplementary restraint systems"),
    ("K", r"^Body"),
]
LETTERS = "".join(k for k, _ in KINDS)

# Names under which the British file counts cars of different construction together: make, name
# (the whole one), first and last year of first use. Found by comparing how many cars it has under
# the name of each model of the catalog; the tests of these count for no generation. Body styles
# on the same platform (Golf Plus, Mini Clubman, Passat CC) stay with the model they are named for.
COLLECTIVE = [
    ("BMW", r"2 SERIES.*|M?2\d\d.*|M2.*", 2014, 2100),       # coupe, and the front driven Active and Gran Tourer
    ("CITROEN", r"C3", 2009, 2017),                           # C3 Picasso
    ("CITROEN", r"C4(?! CACTUS| PICASSO).*", 2006, 2100),     # C4 Picasso, Grand C4 SpaceTourer
    ("CITROEN", r"C5", 2018, 2100),                           # C5 Aircross
    ("CITROEN", r"XSARA.*", 1999, 2100),                      # Xsara Picasso
    ("FORD", r"KA", 2016, 2100),                              # Ka+
    ("FORD", r"TRANSIT", 2012, 2018),                         # Transit Custom
    ("FORD", r"TOURNEO", 1995, 2100),                         # Transit, Tourneo Connect and Custom
    ("JEEP", r"GR?[- ]CHEROKEE.*", 1995, 2100),                # a Grand Cherokee, not a Cherokee
    ("MINI", r"MINI \(R6\d\).*", 2010, 2100),                 # Countryman and Paceman
    ("MITSUBISHI", r"LANCER.*", 2001, 2100),                  # Lancer Evolution
    ("NISSAN", r"ALMERA", 2000, 2006),                        # Almera Tino
    ("SUZUKI", r"SX4", 2013, 2014),                           # SX4 S-Cross
    ("TOYOTA", r"COROLLA", 2001, 2009),                       # Corolla Verso
    ("TOYOTA", r"PRIUS PLUS.*", 2011, 2100),                  # a Prius+, not a Prius
    ("VAUXHALL", r"ZAFIRA.*", 2011, 2014),                    # Zafira and Zafira Tourer
]


def tool(name: str):
    path = os.path.join(ROOT, "tools", name + ".py")
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def kind(path: str, wording: str) -> str:
    """The letter of a defect, "" when it says nothing about the model."""
    # The warning lamps of the airbags and brakes belong to these.
    text = f"{path} | {wording}"
    for letter, pattern in KINDS:
        if letter == "E" and not path.startswith("Noise, emissions and leaks > Exhaust"):
            continue
        if re.search(pattern, text, re.I if letter == "E" else 0):
            return letter
    return ""


def slots(age: int, mileage: float) -> list[int]:
    """The slots a test counts in: one for the age, one for the mileage (thousand km, 0 = not known)."""
    out = [age - AGES[0]] if AGES[0] <= age < AGE_END else []
    return out + ([YEARS + min(int(mileage / STEP), STEPS - 1)] if mileage > 0 else [])


def band(slot: int) -> int:
    """The band a slot is in."""
    if slot < YEARS:
        return sum(slot + AGES[0] >= first for first in AGES) - 1
    return len(AGES) + sum((slot - YEARS) * STEP >= first for first in MILEAGES) - 1


# ---------------------------------------------------------------------------
# Download and count
# ---------------------------------------------------------------------------

def do_fetch() -> int:
    os.makedirs(CACHE, exist_ok=True)
    for name, there in FILES.items():
        path = os.path.join(CACHE, name)
        if os.path.exists(path):
            continue
        request = urllib.request.Request(DVSA + urllib.parse.quote(there), headers={"User-Agent": USER_AGENT})
        with urllib.request.urlopen(request, timeout=300) as answer, open(path + ".part", "wb") as f:
            while block := answer.read(1 << 20):
                f.write(block)
        os.replace(path + ".part", path)
        print(f"{name}: {os.path.getsize(path)} bytes", flush=True)
    return 0


def read_kinds() -> dict[bytes, int]:
    """Number of a defect -> bit of its letter, 0 for those that do not count."""
    with zipfile.ZipFile(os.path.join(CACHE, "lookup.zip")) as z:
        def rows(name: str):
            return csv.DictReader(io.StringIO(z.read(name).decode("utf-8", "replace")), delimiter="|", quoting=csv.QUOTE_NONE)
        groups = {(r["test_item_id"], r["test_class_id"]): r for r in rows("item_group.csv")}
        out = {}
        for r in rows("item_detail.csv"):
            if r["test_class_id"] not in ("4", "7") or r["rfr_deficiency_category"] == "Pre-EU Directive":
                continue
            names, at = [], r["test_item_id"]
            while at != "0" and (at, r["test_class_id"]) in groups:
                names.append(groups[at, r["test_class_id"]]["item_name"].strip())
                at = groups[at, r["test_class_id"]]["parent_id"]
            letter = kind(" > ".join(reversed(names)), r["rfr_desc"])
            out[r["rfr_id"].encode()] = 1 << LETTERS.index(letter) if letter else 0
    return out


def members(name: str) -> dict[str, str]:
    """Month -> file in the archive."""
    with zipfile.ZipFile(os.path.join(CACHE, name)) as z:
        return {m[1]: n for n in z.namelist() if (m := re.match(r"(?!__MACOSX).*_(\d{6})\.csv$", n))}


def header(line: bytes, *names: str) -> list[int]:
    there = line.decode("utf-8-sig").strip().split(",")
    return [there.index(n) for n in names]


def fields(line: bytes, columns: int) -> list[bytes] | None:
    """The fields of a line. Some names hold a comma in quotes, others a lone quote."""
    p = line.split(b",")
    if len(p) != columns and b'"' in line:
        p = [c.encode() for c in next(csv.reader([line.decode("utf-8", "replace")]))]
    return p if len(p) == columns else None


def count_month(month: str) -> tuple[dict, collections.Counter]:
    """(make, model, year of first use, slot, defect bits, failed) -> tests."""
    kinds, facts = read_kinds(), collections.Counter()
    found: dict[int, int] = {}
    name = members("item_2024.zip")[month]
    with zipfile.ZipFile(os.path.join(CACHE, "item_2024.zip")) as z, z.open(name) as f:
        test, rfr, how = header(next(f), "test_id", "rfr_id", "rfr_type_code")
        for line in f:
            p = line.split(b",", 4)
            if p[how] in (b"F", b"P"):
                bit = kinds.get(p[rfr])
                if bit is None:
                    facts["defects without an entry in the manual"] += 1
                    bit = 0
                number = int(p[test])
                found[number] = found.get(number, 0) | bit
    out, seen = collections.Counter(), set()
    name = members("result_2024.zip")[month]
    with zipfile.ZipFile(os.path.join(CACHE, "result_2024.zip")) as z, z.open(name) as f:
        test, day, group, sort, result, miles, make, model, first = header(
            next(f), "test_id", "test_date", "test_class_id", "test_type", "test_result", "test_mileage", "make", "model",
            "first_use_date")
        before, columns = b"", 15
        for line in f:
            # The file repeats a test for every entry it has.
            number = line[:line.index(b",")]
            if number == before:
                continue
            before = number
            p = fields(line, columns)
            if p is None:
                facts["lines that cannot be read"] += 1
                continue
            if p[sort] != b"NT" or p[group] not in (b"4", b"7") or p[result] not in (b"P", b"F", b"PRS"):
                continue
            number = int(number)
            if number in seen:
                continue
            seen.add(number)
            failed = p[result] != b"P"
            facts["tests"] += 1
            facts["failed"] += failed
            facts["failed without a defect"] += failed and number not in found
            used, tested = p[first], p[day]
            if len(used) < 10 or not used[:4].isdigit():
                facts["without a date of first use"] += 1
                continue
            age = int(tested[:4]) - int(used[:4]) - (tested[5:10] < used[5:10])
            driven = float(p[miles]) if p[miles] else 0
            for slot in slots(age, driven * KM / 1000):
                out[(p[make], p[model], int(used[:4]), slot, found.get(number, 0) if failed else 0, failed)] += 1
    return out, facts


def do_count() -> int:
    months = sorted(members("result_2024.zip"))
    if len(months) != 12 or months != sorted(members("item_2024.zip")):
        raise SystemExit(f"error: months {months}")
    # (make, model, year, slot) -> [tests, failed, one number per letter]
    sums = collections.defaultdict(lambda: [0] * (2 + len(LETTERS)))
    everything = collections.Counter()
    with multiprocessing.Pool(3) as pool:
        for part, facts in pool.imap_unordered(count_month, months):
            everything.update(facts)
            for (*key, bits, failed), n in part.items():
                row = sums[tuple(key)]
                row[0] += n
                row[1] += n * failed
                while bits:
                    low = bits & -bits
                    row[1 + low.bit_length()] += n
                    bits ^= low
            print(f"{everything['tests']} tests", flush=True)
    path = os.path.join(CACHE, "counts.csv")
    with open(path + ".part", "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["make", "model", "year", "slot", "tests", "failed", *LETTERS])
        for (make, model, year, slot), row in sorted(sums.items()):
            w.writerow([make.decode("utf-8", "replace"), model.decode("utf-8", "replace"), year, slot, *row])
    os.replace(path + ".part", path)
    for what, n in everything.most_common():
        print(f"{what}: {n}")
    return 0


# ---------------------------------------------------------------------------
# Match and pack
# ---------------------------------------------------------------------------

class Catalog:
    def __init__(self) -> None:
        self.coverage = tool("coverage")
        self.rows = self.coverage.load_catalog()
        self.makes = self.coverage.brand_names(self.rows)
        self.names = self.coverage.load_names()
        self.by_brand, self.by_model = collections.defaultdict(list), collections.defaultdict(list)
        for g in self.rows:
            self.by_brand[g.brand].append(g)
            self.by_model[(g.brand, g.model)].append(g)
        self.known: dict[tuple[str, str], list] = {}

    def possible(self, make: str, name: str, year: int) -> tuple[list, bool]:
        """The generations such a car can be, and whether the name stands for one model only."""
        sure = not any(make == m and first <= year <= last and re.fullmatch(names, name)
                       for m, names, first, last in COLLECTIVE)
        make, name = self.coverage.ram(make, name, year)
        if (make, name) not in self.known:
            self.known[make, name] = self.coverage.look_up(make, name, self.makes, self.names, self.by_brand)[2]
        known = self.known[make, name]
        return self.coverage.place(known, year, False, self.by_model) if known else [], sure

    def generation(self, make: str, name: str, year: int):
        """The one generation such a car can be, None if there is none, False if there is more than one."""
        found, sure = self.possible(make, name, year)
        return False if not sure or len(found) > 1 else found[0] if found else None


def merged(placed: dict, unclear: dict) -> dict:
    """generation -> slot -> numbers, from (generation, year of first use) -> slot -> numbers.

    A year counts only if most of the tests that can belong to the generation surely do. Of the
    Golfs of 2020 only the e-Golf is surely a VII, and that one does not speak for the others."""
    out: dict = {}
    for (key, year), own in placed.items():
        if sum(n[0] for slot, n in own.items() if slot < YEARS) <= unclear.get((key, year), 0):
            continue
        for slot, numbers in own.items():
            to = out.setdefault(key, {}).setdefault(slot, [0] * len(numbers))
            for i, n in enumerate(numbers):
                to[i] += n
    return out


def written(own: dict[int, list[int]], everyone: dict[int, list[int]]) -> str:
    """The bands of one line of the file, "" if none has enough tests. Both: slot -> numbers."""
    out = []
    for at in range(BANDS):
        inside = [(numbers, everyone[slot]) for slot, numbers in own.items() if band(slot) == at]
        tests = sum(numbers[0] for numbers, _ in inside)
        if tests < MIN_TESTS:
            out.append("")
            continue
        text = [str(tests)]
        for i, letter in enumerate(["", *LETTERS], 1):
            share = round(1000 * sum(numbers[i] for numbers, _ in inside) / tests)
            average = round(1000 * sum(numbers[0] * others[i] / others[0] for numbers, others in inside) / tests)
            if not letter or share >= LISTED_FROM:
                text.append(f"{letter}{share}:{average}")
        out.append(",".join(text))
    return " ".join(out) if any(out) else ""


def pack(generations: dict, everyone: dict) -> tuple[bytes, int]:
    """The file and how many generations are in it. generations: (brand, model, generation) -> slot -> numbers."""
    lines = collections.defaultdict(list)
    for (brand, model, name), own in sorted(generations.items()):
        if text := written(own, everyone):
            lines[brand].append(f"{model}\t{name}\t{text}")
    directory, body = [str(YEAR)], b""
    for brand, rows in sorted(lines.items()):
        block = zlib.compress("\n".join(rows).encode("utf-8"), 9)
        directory.append(f"{brand}\t{len(body)}\t{len(block)}")
        body += block
    head = zlib.compress("\n".join(directory).encode("utf-8"), 9)
    return MAGIC + struct.pack("<I", len(head)) + head + body, sum(map(len, lines.values()))


def convert() -> int:
    catalog, lost, names = Catalog(), collections.Counter(), collections.Counter()
    empty = lambda: [0] * (2 + len(LETTERS))
    generations = collections.defaultdict(lambda: collections.defaultdict(empty))  # (generation, year) -> slot
    unclear = collections.Counter()  # (generation, year) -> tests that fit another one as well
    everyone = collections.defaultdict(empty)
    with open(os.path.join(CACHE, "counts.csv"), encoding="utf-8", newline="") as f:
        rows = csv.reader(f)
        if next(rows)[3:] != ["slot", "tests", "failed", *LETTERS]:
            raise SystemExit("error: counts.csv was written by another version, run --count")
        car, g, possible = None, None, []
        for make, model, year, slot, *numbers in rows:
            slot, year = int(slot), int(year)
            numbers = [(i, int(n)) for i, n in enumerate(numbers) if n != "0"]
            found = [everyone[slot]]
            if year >= FIRST_YEAR:
                if car != (make, model, year):  # the rows of one car follow each other
                    car, g = (make, model, year), catalog.generation(make, model, year)
                    possible = catalog.possible(make, model, year)[0] if g is False else []
                if g:
                    found.append(generations[g.key, year][slot])
                if slot < YEARS:
                    lost["placed" if g else "fits no generation" if g is None else "fits more than one"] += numbers[0][1]
                    for other in possible:
                        unclear[other.key, year] += numbers[0][1]
                    names[(make, model, "two" if g is False else "none")] += 0 if g else numbers[0][1]
            for to in found:
                for i, n in numbers:
                    to[i] += n
    data, placed = pack(merged(generations, unclear), everyone)
    os.makedirs(os.path.dirname(TARGET), exist_ok=True)
    with open(TARGET, "wb") as f:
        f.write(data)
    print(f"{TARGET}: {len(data)} bytes, {placed} of {len(catalog.rows)} generations")
    for what, n in lost.most_common():
        print(f"tests, {what}: {n}")
    if "--lost" in sys.argv:
        for (make, model, why), n in names.most_common(80):
            print(f"   {n:8} {why} {make} {model}")
    return 0


# ---------------------------------------------------------------------------
# Checks without network
# ---------------------------------------------------------------------------

def do_selftest() -> int:
    catalog = Catalog()
    golf = catalog.by_model[("Volkswagen", "Golf")]
    seventh = next(g for g in golf if "VII" in g.generation and "VIII" not in g.generation)
    none = [0] * (len(LETTERS) - 1)
    # Cars of 16 and of 19 years are in one band; the older ones fail twice as often.
    everyone = {13: [10000, 2000, 100, *none], 16: [10000, 4000, 300, *none]}
    old, rare = {16: [1000, 400, 30, *none]}, {13: [MIN_TESTS - 1, 9, 9, *none]}
    data, placed = pack({("A", "One", "I"): old, ("A", "Two", "I"): rare}, everyone)
    size = struct.unpack("<I", data[5:9])[0]
    head = zlib.decompress(data[9:9 + size]).decode().split("\n")
    key = catalog.generation("VOLKSWAGEN", "GOLF", seventh.start + 2)
    lights, exhaust = "Lamps, reflectors and electrical equipment > ", "Noise, emissions and leaks > Exhaust emissions > "
    checks = [
        ("every letter once", len(set(LETTERS)), len(KINDS) - 1),
        ("a year of one generation", key and key.key, seventh.key),
        ("the year both were sold counts for neither", catalog.generation("VOLKSWAGEN", "GOLF", seventh.last), False),
        ("a name for two different cars", [catalog.generation("FORD", "TRANSIT", y) is False for y in (2011, 2014)],
         [False, True]),
        ("a variant does not speak for the generation",
         merged({("g", 2018): {5: [9, 1]}, ("g", 2020): {3: [2, 1]}}, {("g", 2018): 3, ("g", 2020): 50}), {"g": {5: [9, 1]}}),
        ("a make that is not in the catalog", catalog.generation("SWIFT", "ESCAPE", 2015), None),
        ("first test at three years", [[band(s) for s in slots(a, 0)] for a in (2, 3, 4, 5, 29, 30)],
         [[], [0], [0], [1], [7], []]),
        ("mileage", [[band(s) for s in slots(2, m)] for m in (0, 0.5, 49.9, 50, 260, 999)],
         [[], [8], [8], [9], [13], [13]]),
        ("corrosion near the brakes", kind("Brakes > Other components and prescribed areas > Prescribed areas",
                                           "prescribed area is excessively corroded"), "r"),
        ("aim before lamp", kind(lights + "Headlamp aim > Headlamp aim", "projected beam image is obviously incorrect"), "j"),
        ("lamp", kind(lights + "Headlamps > Headlamp", "missing"), "l"),
        ("not tested", kind(lights + "Headlamp aim > Headlamp aim not tested", "not tested"), ""),
        ("engine lamp", kind(exhaust + "Spark ignition", "engine malfunction indicator lamp indicates a fault"), "E"),
        ("emissions", kind(exhaust + "Spark ignition", "carbon monoxide content excessive"), "A"),
        ("a comma in the name", fields(b'1,"IVECO ,MOTORHOME",DAILY\n', 3), [b"1", b"IVECO ,MOTORHOME", b"DAILY"]),
        ("a lone quote", fields(b'1,"IVECO,DAILY\n', 3), [b"1", b'"IVECO', b"DAILY\n"]),
        ("compared with cars as old, only bands with enough tests", (placed, zlib.decompress(data[9 + size:]).decode()),
         (1, "One\tI\t" + " " * 6 + f"1000,400:400,{LETTERS[0]}30:30" + " " * (BANDS - 7))),
        ("directory", (head[0], head[1].split("\t")[:2]), (str(YEAR), ["A", "0"])),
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
    if args == ["--count"]:
        return do_count()
    if args == ["--selftest"]:
        return do_selftest()
    if args in ([], ["--lost"]):
        return convert()
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
