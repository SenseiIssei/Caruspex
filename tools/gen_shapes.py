"""Generates crates/caruspex-vehicles/src/generated/shapes.rs from data/shapes/*.csv.

The shape of every model generation for the 3D X-ray view: a few numbers that
make its body recognisable (what they mean is explained at ShapeSpec in
app/src/xray/shape.ts). The files are named like those of data/vehicles/.

    py -I tools/gen_shapes.py                    check the rows and write the Rust table
    py -I tools/gen_shapes.py --check [FILE]     only check, all problems at once
    py -I tools/gen_shapes.py --missing [FILE]   generations without a row, the most common first
    py -I tools/gen_shapes.py --selftest         check the packing (offline, no files needed)

Columns: brand, model, generation as in data/vehicles/; body only for a body
variant next to the catalog's own (sedan, estate, coupe ...); like, the
generation this one shares its body with ("Volkswagen|Up|I", a fourth part
names a body variant); shape; note.

shape is a list of words. The first may be a family of data/shapes/families.csv
(the front graphics a maker's cars share), the others are name=value. A row
starts from the row in like, then the family, then its own values; what no
row sets keeps the default of the body type and the era (shape.ts). Besides
the fields of ShapeSpec there are:

    wheel      outer diameter of the standard tyre in metres
    size       length/width/height/wheelbase in metres, rounded estimates.
               They only fill what data/wikidata, data/rdw and
               data/dimensions_manual.csv leave open, and the app marks them
               as estimated. Not a source for anything else.
    drive      engine and driven axles where the rules of anatomy.rs are
               wrong: across, long, mid or rear, then fwd, rwd or awd
               (drive=long-rwd)
    motor      driven axles of the electric version: fwd, rwd or awd

A generation without a row is no error: it gets the plain body of its type and
era, and the run names it.

note says what makes the body recognisable and, with like, why the two are
the same. Notes stay in the CSV files, they are not part of the programs.

The table is packed: per generation one entry, per field one byte (a step of
its range, see FIELDS), a bit mask says which fields a row sets.
"""

from __future__ import annotations

import csv
import io
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, "data", "shapes")
VEHICLES = os.path.join(ROOT, "data", "vehicles")
TARGET = os.path.join(ROOT, "crates", "caruspex-vehicles", "src", "generated", "shapes.rs")
COLUMNS = ["brand", "model", "generation", "body", "like", "shape", "note"]
FAMILY_COLUMNS = ["family", "shape", "note"]

# BodyType of catalog.rs in declaration order, by the names of data/vehicles/.
BODIES = ["hatch", "sedan", "estate", "suv", "van", "coupe", "cabrio", "pickup", "mpv", "micro", "roadster", "moto", "truck"]
STYLES = ["notchback", "fastback", "hatchback", "estate", "suv", "van", "pickup", "roadster", "convertible"]
CABS = ["single", "extended", "double"]
ENGINES = ["across", "long", "mid", "rear"]
AXLES = ["fwd", "rwd", "awd"]
# Where the wheels stand: one in the middle of an axle, a rear pair close
# together under the tail, two steered axles in front.
WHEELS = ["four", "one-front", "one-rear", "close-rear", "six"]
DRIVES = [f"{e}-{a}" for e in ENGINES for a in AXLES]

# name: (lowest value, step) of a number, or the words it takes. The highest
# value is 255 steps up; HIGHEST narrows it to what makes sense on a car.
# The order is the order in the packed table: new fields go to the end.
FIELDS: list[tuple[str, tuple[float, float] | list[str]]] = [
    ("style", STYLES),
    ("doors", (0, 1)),
    ("frontShare", (0.2, 0.005)),
    ("cowl", (-0.6, 0.01)),
    ("windscreen", (10, 0.5)),
    ("rearWindow", (8, 0.5)),
    ("roofCrown", (0, 0.001)),
    ("roofPeak", (0, 0.01)),
    ("roofDrop", (0, 0.005)),
    ("deck", (0, 0.01)),
    ("belt", (0.3, 0.005)),
    ("beltRise", (-0.2, 0.005)),
    ("rideHeight", (0, 0.005)),
    ("nose", (0.2, 0.005)),
    ("tail", (0.2, 0.005)),
    ("tumblehome", (0, 0.005)),
    ("noseRound", (0, 0.1)),
    ("tailRound", (0, 0.1)),
    ("lastPillar", (0, 0.01)),
    ("frameless", ["no", "yes"]),
    ("quarterWindow", ["no", "yes"]),
    ("kink", ["no", "yes"]),
    ("cab", CABS),
    ("highRoof", ["no", "yes"]),
    ("sliding", ["no", "yes"]),
    ("spare", ["no", "yes"]),
    ("frame", ["no", "yes"]),
    ("section", (0, 0.1)),
    ("headlight.width", (0, 0.01)),
    ("headlight.wrap", (-0.4, 0.01)),
    ("headlight.drop", (-0.6, 0.01)),
    ("headlight.height", (0, 0.005)),
    ("headlight.round", (0, 0.1)),
    ("headlight.rise", (-0.2, 0.005)),
    ("headlight.twin", ["no", "yes"]),
    ("headlight.bar", ["no", "yes"]),
    ("taillight.width", (0, 0.01)),
    ("taillight.wrap", (-0.4, 0.01)),
    ("taillight.drop", (-0.6, 0.01)),
    ("taillight.height", (0, 0.005)),
    ("taillight.round", (0, 0.1)),
    ("taillight.rise", (-0.2, 0.005)),
    ("taillight.twin", ["no", "yes"]),
    ("taillight.bar", ["no", "yes"]),
    ("grille.width", (0, 0.01)),
    ("grille.height", (0, 0.005)),
    ("grille.drop", (0, 0.01)),
    ("grille.round", (0, 0.1)),
    ("grille.openings", (0, 1)),
    ("grille.intakeWidth", (0, 0.01)),
    ("grille.intakeHeight", (0, 0.005)),
    ("wheel", (0.4, 0.005)),
    ("length", (1.5, 0.05)),
    ("width", (0.5, 0.01)),
    ("height", (0.9, 0.0125)),
    ("wheelbase", (1.0, 0.025)),
    ("drive", DRIVES),
    ("motor", AXLES),
    ("wheels", WHEELS),
]
INDEX = {name: i for i, (name, _) in enumerate(FIELDS)}
MASK_BYTES = 8
SIZE = ["length", "width", "height", "wheelbase"]

# What a value may be on a road car, narrower than the byte allows.
LIMITS = {
    "doors": (2, 4), "frontShare": (0.25, 0.75), "cowl": (-0.6, 1.6), "windscreen": (18, 90), "rearWindow": (10, 90),
    "roofCrown": (0, 0.16), "roofPeak": (0.2, 0.8), "roofDrop": (0, 0.2), "deck": (0, 2.5), "belt": (0.42, 0.82),
    "beltRise": (-0.1, 0.2), "rideHeight": (0.08, 0.45), "nose": (0.3, 0.75), "tail": (0.35, 0.85), "tumblehome": (0, 0.32),
    "noseRound": (2, 16), "tailRound": (2, 16), "lastPillar": (0.02, 0.9), "section": (3, 10),
    "headlight.width": (0.05, 1), "headlight.wrap": (-0.4, 0.4), "headlight.drop": (-0.5, 0.5), "headlight.height": (0.03, 0.45),
    "headlight.round": (2, 14), "headlight.rise": (-0.1, 0.15), "taillight.width": (0.05, 1), "taillight.wrap": (-0.4, 0.5),
    "taillight.drop": (-0.6, 0.6), "taillight.height": (0.03, 0.95), "taillight.round": (2, 14), "taillight.rise": (-0.1, 0.15),
    "grille.width": (0.03, 0.85), "grille.height": (0.02, 0.6), "grille.drop": (0, 0.5), "grille.round": (2, 14),
    "grille.openings": (0, 2), "grille.intakeWidth": (0, 0.9), "grille.intakeHeight": (0, 0.4),
    "wheel": (0.42, 1.15), "length": (1.6, 14), "width": (0.55, 2.6), "height": (0.95, 4.05), "wheelbase": (1.1, 7),
}


class DataError(Exception):
    pass


Key = tuple[str, str, str]
Shape = dict[str, "float | str"]


def read(path: str, columns: list[str]) -> list[tuple[int, dict[str, str]]]:
    """The rows of a CSV file with their line numbers, comments left out."""
    out = []
    header = False
    with io.open(path, encoding="utf-8", newline="") as f:
        reader = csv.reader(f)
        for raw in reader:
            if not raw or not "".join(raw).strip() or raw[0].startswith("#"):
                continue
            cells = [c.strip() for c in raw]
            if not header:
                if cells != columns:
                    raise DataError(f"{os.path.basename(path)}: header must be {','.join(columns)}")
                header = True
                continue
            if len(cells) != len(columns):
                raise DataError(f"{os.path.basename(path)}:{reader.line_num}: {len(cells)} columns instead of {len(columns)}")
            out.append((reader.line_num, dict(zip(columns, cells))))
    return out


def vehicle_files() -> list[str]:
    return sorted(n for n in os.listdir(VEHICLES) if n.endswith(".csv") and n != "brands.csv")


def catalog() -> list[tuple[Key, dict]]:
    """The generations in the order of catalog.rs, with the file they are in."""
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import gen_vehicles

    where: dict[Key, str] = {}
    for name in vehicle_files():
        with io.open(os.path.join(VEHICLES, name), encoding="utf-8", newline="") as f:
            for raw in csv.reader(f):
                if len(raw) > 3 and not raw[0].startswith("#") and raw[0] != "brand":
                    where[(raw[0].strip(), raw[1].strip(), raw[2].strip())] = name
    rows = gen_vehicles.load_rows(gen_vehicles.load_brands())
    out = []
    for r in rows:
        key = (r["brand"], r["model"], r["generation"])
        out.append((key, {**r, "file": where[key]}))
    return out


def number(text: str) -> float:
    if not re.fullmatch(r"-?\d+(\.\d+)?", text):
        raise DataError(f"{text!r} is not a number")
    return float(text)


def words(text: str, families: dict[str, Shape]) -> tuple[str, Shape]:
    """The family (or "") and the values of a shape column."""
    family = ""
    out: Shape = {}
    for i, word in enumerate(text.split()):
        name, eq, value = word.partition("=")
        if not eq:
            if i > 0:
                raise DataError(f"{word!r}: only the first word may be a family")
            if word not in families:
                raise DataError(f"unknown family {word!r}")
            family = word
            continue
        if name == "size":
            parts = value.split("/")
            if len(parts) != 4:
                raise DataError("size needs length/width/height/wheelbase")
            pairs = list(zip(SIZE, parts))
        else:
            pairs = [(name, value)]
            if name in SIZE:
                raise DataError(f"{name}: use size=length/width/height/wheelbase")
        for field, v in pairs:
            if field not in INDEX:
                raise DataError(f"unknown field {field!r}")
            if field in out:
                raise DataError(f"{field} twice")
            kind = FIELDS[INDEX[field]][1]
            if isinstance(kind, list):
                if v not in kind:
                    raise DataError(f"{field}={v}: must be one of {', '.join(kind)}")
                out[field] = v
            else:
                n = number(v)
                low, high = LIMITS[field]
                if not low <= n <= high:
                    raise DataError(f"{field}={v}: outside {low} to {high}")
                # The size is an estimate and gets rounded, the rest comes back as written.
                if field not in SIZE and abs(float(unpack(field, pack(field, n))) - n) > 1e-6:
                    raise DataError(f"{field}={v}: use steps of {kind[1]}")
                out[field] = n
    return family, out


def pack(field: str, value: float | str) -> int:
    kind = FIELDS[INDEX[field]][1]
    if isinstance(kind, list):
        return kind.index(value)
    low, step = kind
    byte = round((float(value) - low) / step)
    if not 0 <= byte <= 255:
        raise DataError(f"{field}={value} does not fit into the packed table")
    return byte


def unpack(field: str, byte: int) -> float | str:
    kind = FIELDS[INDEX[field]][1]
    if isinstance(kind, list):
        return kind[byte]
    low, step = kind
    return round(low + step * byte, 4)


def pack_row(body: int, shape: Shape) -> list[int]:
    fields = sorted(INDEX[f] for f in shape)
    mask = sum(1 << i for i in fields)
    return [body, *mask.to_bytes(MASK_BYTES, "little"), *(pack(FIELDS[i][0], shape[FIELDS[i][0]]) for i in fields)]


class Table:
    def __init__(self) -> None:
        self.problems: list[str] = []
        self.cars = catalog()
        self.known = dict(self.cars)
        self.families: dict[str, Shape] = {}
        # (generation, body) to its row; body is the index in BODIES.
        self.rows: dict[tuple[Key, int], dict] = {}
        self.shapes: dict[tuple[Key, int], Shape] = {}
        self.load()
        self.resolve()
        self.compare()
        self.variants()

    def problem(self, where: str, text: str) -> None:
        self.problems.append(f"{where}: {text}")

    def load(self) -> None:
        for line, r in read(os.path.join(DATA, "families.csv"), FAMILY_COLUMNS):
            where = f"families.csv:{line}"
            try:
                if not re.fullmatch(r"[a-z][a-z0-9_]*", r["family"]) or r["family"] in self.families:
                    raise DataError(f"family {r['family']!r} is not a new name in small letters")
                base, own = words(r["shape"], self.families)
                self.families[r["family"]] = {**self.families.get(base, {}), **own}
            except DataError as e:
                self.problem(where, str(e))
        for name in sorted(n for n in os.listdir(DATA) if n.endswith(".csv") and n != "families.csv"):
            if name not in vehicle_files():
                self.problem(name, "no such file in data/vehicles")
                continue
            for line, r in read(os.path.join(DATA, name), COLUMNS):
                where = f"{name}:{line}"
                key = (r["brand"], r["model"], r["generation"])
                try:
                    car = self.known.get(key)
                    if car is None:
                        raise DataError(f"{' '.join(key)} is not in the catalog")
                    if car["file"] != name:
                        raise DataError(f"{' '.join(key)} belongs to {car['file']}")
                    own_body = self.body_of(key)
                    body = own_body
                    if r["body"]:
                        if r["body"] not in BODIES:
                            raise DataError(f"unknown body {r['body']!r}")
                        body = BODIES.index(r["body"])
                        if body == own_body:
                            raise DataError("leave body empty for the catalog's own")
                    if (key, body) in self.rows:
                        raise DataError(f"{' '.join(key)} twice")
                    if len(r["note"]) < 10:
                        raise DataError("the note must say what makes the body recognisable")
                    if any(c in r["note"] for c in "\u2013\u2014"):
                        raise DataError("no dashes in the note")
                    family, own = words(r["shape"], self.families)
                    if not own and not r["like"]:
                        raise DataError("a shape without values needs a generation in like")
                    if body != own_body and any(f in own for f in [*SIZE, "drive", "motor"]):
                        raise DataError("size, drive and motor belong to the row of the catalog's body")
                    self.rows[(key, body)] = {"where": where, "like": r["like"], "family": family, "own": own}
                except DataError as e:
                    self.problem(where, str(e))

    def body_of(self, key: Key) -> int:
        import gen_vehicles

        names = list(gen_vehicles.BODY.values())
        return names.index(self.known[key]["body"])

    def resolve(self) -> None:
        done: dict[tuple[Key, int], Shape | None] = {}

        def of(at: tuple[Key, int]) -> Shape:
            if at in done:
                found = done[at]
                if found is None:
                    raise DataError("like runs in a circle")
                return found
            done[at] = None
            row = self.rows[at]
            base: Shape = {}
            if row["like"]:
                parts = row["like"].split("|")
                if len(parts) not in (3, 4):
                    raise DataError("like must be Brand|Model|Generation or Brand|Model|Generation|body")
                key = (parts[0], parts[1], parts[2])
                if key not in self.known:
                    raise DataError(f"like: {row['like']} is not in the catalog")
                if len(parts) == 4:
                    if parts[3] not in BODIES:
                        raise DataError(f"like: unknown body {parts[3]!r}")
                    other = (key, BODIES.index(parts[3]))
                else:
                    other = (key, at[1]) if (key, at[1]) in self.rows else (key, self.body_of(key))
                if other not in self.rows:
                    raise DataError(f"like: {row['like']} has no shape of its own")
                base = dict(of(other))
                # A variant is drawn in the size of its own generation.
                if at[1] != self.body_of(at[0]):
                    base = {f: v for f, v in base.items() if f not in (*SIZE, "drive", "motor")}
            out = {**base, **self.families.get(row["family"], {}), **row["own"]}
            done[at] = out
            return out

        for at, row in self.rows.items():
            try:
                self.shapes[at] = of(at)
            except DataError as e:
                done[at] = {}
                self.problem(row["where"], str(e))

    def compare(self) -> None:
        """Two generations with the very same values are either the same car
        (then one names the other in like) or one row was copied."""
        seen: dict[tuple, tuple[Key, int]] = {}
        for at, shape in self.shapes.items():
            row = self.rows[at]
            if row["like"] or BODIES[at[1]] in ("moto", "truck"):
                continue
            packed = tuple(pack_row(at[1], {f: v for f, v in shape.items() if f not in ("drive", "motor")}))
            other = seen.setdefault(packed, at)
            if other != at:
                self.problem(row["where"], f"the same values as {' '.join(other[0])}: use like, or make them differ")

    def variants(self) -> None:
        """A body variant stands next to the row of the catalog's own body."""
        for (key, body), row in self.rows.items():
            if body != self.body_of(key) and (key, self.body_of(key)) not in self.rows:
                self.problem(row["where"], f"{' '.join(key)} has a variant but no row for its own body")

    def missing(self) -> list[Key]:
        return [key for key, _ in self.cars if (key, self.body_of(key)) not in self.rows]


def popularity() -> dict[Key, int]:
    out = {}
    path = os.path.join(ROOT, "data", "popularity.csv")
    with io.open(path, encoding="utf-8", newline="") as f:
        for raw in csv.reader(f):
            if len(raw) > 6 and not raw[0].startswith("#") and raw[3] == "ok":
                out[(raw[0], raw[1], raw[2])] = sum(int(n) for n in raw[4:7] if n)
    return out


def measured() -> dict[Key, list[str]]:
    """Which outer dimensions the sourced tables have per generation."""
    text = io.open(os.path.join(os.path.dirname(TARGET), "dimensions.rs"), encoding="utf-8").read()
    row = re.compile(r'M \{ brand: "([^"]*)", model: "([^"]*)", generation: "([^"]*)", length: (\d+), width: (\d+), height: (\d+), wheelbase: (\d+)')
    return {(m[1], m[2], m[3]): [m[4], m[5], m[6], m[7]] for m in row.finditer(text)}


def show_missing(table: Table, only: str) -> None:
    common, sizes = popularity(), measured()
    rows = [k for k in table.missing() if not only or table.known[k]["file"] == only]
    rows.sort(key=lambda k: -common.get(k, 0))
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["file", "brand", "model", "generation", "from", "to", "body", "length", "width", "height", "wheelbase", "common"])
    for k in rows:
        car = table.known[k]
        out.writerow([car["file"], *k, car["from"], car["to"], BODIES[table.body_of(k)], *sizes.get(k, ["0"] * 4), common.get(k, 0)])


def rust(table: Table) -> str:
    rows = []
    cars = 0
    for key, _ in table.cars:
        own = table.body_of(key)
        bodies = [own] + sorted(b for (k, b) in table.shapes if k == key and b != own)
        data = [pack_row(b, table.shapes[(key, b)]) for b in bodies if (key, b) in table.shapes]
        cars += (key, own) in table.shapes
        numbers = [len(data), *(n for d in data for n in d)]
        rows.append(f"    {', '.join(map(str, numbers))}, // {' '.join(key)}")
    fields = []
    for name, kind in FIELDS:
        if isinstance(kind, list):
            fields.append(f'    ("{name}", Kind::Word(&[{", ".join(chr(34) + w + chr(34) for w in kind)}])),')
        else:
            fields.append(f'    ("{name}", Kind::Number {{ low: {float(kind[0])}, step: {float(kind[1])} }}),')
    new_line = "\n"
    return f"""// Generated by tools/gen_shapes.py from data/shapes/*.csv, do not edit by hand.
// Shapes: {cars} of {len(table.cars)} generations, {len(table.shapes)} with their body variants.

use crate::shapes::Kind;

/// The fields in the order of the bits in a row's mask.
#[rustfmt::skip]
pub static FIELDS: &[(&str, Kind)] = &[
{new_line.join(fields)}
];

/// One entry per generation in the order of the catalog: the number of rows,
/// then per row the body, {MASK_BYTES} bytes of mask and one byte per field it sets.
#[rustfmt::skip]
pub static DATA: &[u8] = &[
{new_line.join(rows)}
];
"""


def selftest() -> int:
    for name, kind in FIELDS:
        if isinstance(kind, list):
            assert all(unpack(name, pack(name, w)) == w for w in kind), name
            continue
        low, high = LIMITS[name]
        for v in (low, high):
            assert abs(float(unpack(name, pack(name, v))) - v) <= kind[1] / 2 + 1e-9, (name, v)
    assert len(FIELDS) <= MASK_BYTES * 8
    family, own = words("x cowl=-0.05 size=4.25/1.8/1.45/2.65 kink=yes", {"x": {}})
    assert (family, own["cowl"], own["wheelbase"], own["kink"]) == ("x", -0.05, 2.65, "yes")
    for bad in ("cowl=9", "nothing=1", "style=box", "cowl=0.1 cowl=0.2", "length=4", "size=4/2/1", "cowl=0.1 y"):
        try:
            words(bad, {"y": {}})
        except DataError:
            continue
        raise AssertionError(f"{bad} was accepted")
    print("gen_shapes: selftest passed")
    return 0


# So many generations without a row are named, the most common first.
SHOWN = 20


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    mode = args[0] if args and args[0].startswith("--") else ""
    only = os.path.basename(args[1]) if len(args) > 1 else ""
    if mode == "--selftest":
        return selftest()
    try:
        table = Table()
    except DataError as e:
        print(f"gen_shapes: {e}", file=sys.stderr)
        return 1
    if mode == "--missing":
        show_missing(table, only)
        return 0
    problems = [p for p in table.problems if not only or p.startswith(only)]
    for p in problems:
        print(p, file=sys.stderr)
    if problems:
        print(f"gen_shapes: {len(problems)} problems, nothing written", file=sys.stderr)
        return 1
    rows = sum(1 for (k, _) in table.shapes if not only or table.known[k]["file"] == only)
    print(f"gen_shapes: {rows} rows for {len(table.cars)} generations")
    # Not an error: such a car is drawn with the plain body of its type and era.
    missing = [k for k in table.missing() if not only or table.known[k]["file"] == only]
    if missing:
        common = popularity()
        missing.sort(key=lambda k: -common.get(k, 0))
        print(f"gen_shapes: generations without a row, drawn with the plain body of their type: {len(missing)}")
        for k in missing[:SHOWN]:
            print(f"  {table.known[k]['file']}: {' '.join(k)}")
        if len(missing) > SHOWN:
            print(f"  and {len(missing) - SHOWN} more, all of them with --missing")
    if mode == "--check":
        return 0
    if mode:
        print(__doc__)
        return 2
    text = rust(table)
    with io.open(TARGET, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
