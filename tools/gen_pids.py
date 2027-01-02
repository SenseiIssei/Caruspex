"""Generates crates/caruspex-record/src/generated/pid_packs.rs from data/pids/*.csv.

Every CSV is one pack of custom values (manufacturer values, mode 22 and
mode 21) in the Torque Pro format, extended by three columns:

    Name,ShortName,ModeAndPID,Equation,Min Value,Max Value,Units,Header,Response,Name DE,ShortName DE

    Name, ShortName   English display name and short name
    ModeAndPID        request in hex, e.g. 220101 or 2101 (0x prefix allowed),
                      or CAN plus an 11-bit id (CAN132) for a value the car
                      broadcasts by itself; Equation is then a DBC signal
                      like DBC:0|16@1+(0.01,0) (see crates/caruspex-net/src/can_signals.rs),
                      with " = 6:R 7:P" behind it when single values have names;
                      names that are the same in every language only
    Equation          Torque equation over the data bytes A, B, ... (see
                      crates/caruspex-record/src/custom_pids.rs for what is supported)
    Min/Max Value     sensible gauge range
    Units             unit, the same in both languages
    Header            request id in hex (7E4, 79B), empty = functional OBD
    Response          response id in hex, empty = header + 8. Header 7DF (the
                      broadcast address) needs it: the id of the one unit
                      whose answer is meant
    Name DE, ShortName DE   the German names

The pack itself is described by comment lines at the top:

    #@ id: hyundai-kona-niro-ev
    #@ title_de: Hyundai Kona Elektro und Kia e-Niro (2018 bis 2022)
    #@ title_en: Hyundai Kona Electric and Kia e-Niro (2018 to 2022)
    #@ category: hybrid        (hybrid or custom)

A pack can name its cars, and is then offered only for those cars instead of
to everyone. Packs that only listen to broadcast values always do:

    #@ match: Toyota|RAV4|2016-2025    brand|model of the vehicle catalog|model years
    #@ listen: yes

Many values in a line, such as the voltages of the battery cells, take one
row. The comment above it gives the numbers and how many bytes each value
moves on; "{n}" in the names is the number, "[0]" in the equation the first
byte of the answer (A) for the first number:

    # Repeat: 1-88 step 2
    # No value: 0 65.535
    Cell voltage {n},Cell {n},2102,INT16([0]:[1])/1000,...

Where each value has an identifier of its own, the request counts up instead
(22F29F, 22F2A0, ...) and the equation is a plain one:

    # Repeat: 1-81 next request
    Cell voltage {n},Cell {n},22F29F,INT16(A:B)/1000,...

"No value" stands above a value whose control unit answers with a fixed
number when it has nothing to say: results up to the first number, or from the
second one on, are never shown ("-" for none).

Every value needs a source: a comment line "# Source: ..." applies to all
values below it until the next one. Values without a reliable public source
do not go in; a wrong formula for a battery value is worse than none.
Other lines starting with '#' are free comments.

Sources must allow shipping the data in an MIT program (see CONTRIBUTING).
A pack that adapts OBDb (CC BY-SA 4.0) says so and is itself under that
licence; every other pack is MIT like the code:

    #@ licence: CC BY-SA 4.0           (MIT when the line is missing)

A pack whose control units give their values only in the extended
diagnostic session (ISO 14229, 10 03) says so; the reader then enters it
through its allow list, which lets only 10 01, 10 03, 3E and 22 out:

    #@ session: extended

Header 6F1 is BMW's extended addressing: the unit is the low byte of the
Response (6F1 with 607 asks the unit at diagnostic address 07).

A source line that names OBDb needs that line, and source lines must not
name projects whose licence does not allow it (FORBIDDEN below).

data/opendbc/*.csv are written by tools/gen_opendbc.py (opendbc, MIT) in
the same format and read here after data/pids.

The demo pack (id caruspex-demo) comes first, the others in file name order,
data/pids before data/opendbc.

    py -I tools/gen_pids.py
"""

from __future__ import annotations

import csv
import io
import os
import re
import sys

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(HERE, "data", "pids")
DIRS = [DATA, os.path.join(HERE, "data", "opendbc")]
VEHICLES = os.path.join(HERE, "data", "vehicles")
RUST_TARGET = os.path.join(HERE, "crates", "caruspex-record", "src", "generated", "pid_packs.rs")

COLUMNS = ["Name", "ShortName", "ModeAndPID", "Equation", "Min Value", "Max Value", "Units",
           "Header", "Response", "Name DE", "ShortName DE"]

CATEGORIES = {"hybrid": "HybridEv", "custom": "Custom"}
META_KEYS = ("id", "title_de", "title_en", "category")
OPTIONAL_KEYS = ("listen", "match", "licence", "session")
LICENCES = ("MIT", "CC BY-SA 4.0")
# Projects whose definitions may not be taken over: GPL, non-commercial or no
# licence at all. Naming them in a free comment is fine, as the source of a
# value it is not.
FORBIDDEN = ("canze", "evnotify", "jejusoul", "python-obd", "ddt4all", "pyren", "torque pid sheet",
             "battery-emulator", "battery emulator")
MATCH = re.compile(r"^([^|]+)\|([^|]+)\|(\d{4})-(\d{4})$")
REPEAT = re.compile(r"^repeat: (\d+)-(\d+) (?:step (\d+)|next request)$", re.IGNORECASE)
NO_VALUE = re.compile(r"^no value: (-|-?[0-9.]+) (-|-?[0-9.]+)$", re.IGNORECASE)
DEMO = "caruspex-demo"

HEX = re.compile(r"^[0-9A-F]+$")
PACK_ID = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")


class DataError(Exception):
    pass


def check_text(text: str, where: str) -> None:
    for bad in (chr(0x2014), chr(0x2013)):  # em dash, en dash
        if bad in text:
            raise DataError(f"{where}: no long dashes in user-visible text")


def check_bytes(equation: str) -> None:
    """INT24 takes three bytes, INT24(A:B:C); A:C is no range."""
    for size, inner in re.findall(r"INT(16|24|32)\(([^()]*)\)", equation):
        if inner.count(":") + 1 != int(size) // 8:
            raise DataError(f"Equation '{equation}': INT{size} needs {int(size) // 8} bytes, "
                            "each one named")


# What crates/caruspex-equation/src/lib.rs understands.
FUNCTIONS = {"SIGNED": 1, "SIGNED8": 1, "SIGNED16": 1, "SIGNED24": 1, "SIGNED32": 1, "INT16": 2,
             "INT24": 3, "INT32": 4, "MIN": 2, "MAX": 2, "ABS": 1, "INT": 1, "BIT": 2}
TOKEN = re.compile(r"\s*(?:(\d+\.?\d*|\.\d+)|([A-Za-z][A-Za-z0-9]*)|(\S))")
MAX_DEPTH = 64


def check_equation(equation: str) -> None:
    """The grammar of the program, so that a name or function it does not know
    stops here and not in its tests. "[0]" of a repeated value is a byte."""
    text = re.sub(r"\[\d+\]", "A", equation)
    tokens = [m.groups() for m in TOKEN.finditer(text)]
    at = 0

    def fail(why: str) -> DataError:
        return DataError(f"Equation '{equation}': {why}")

    def peek() -> str:
        return next(filter(None, tokens[at])) if at < len(tokens) else ""

    def take(wanted: str) -> None:
        nonlocal at
        if peek() != wanted:
            raise fail(f"'{wanted}' expected" + (f", not '{peek()}'" if peek() else " at the end"))
        at += 1

    def byte() -> None:
        nonlocal at
        if not re.fullmatch(r"[A-Za-z]{1,2}", peek()):
            raise fail(f"'{peek()}' is no byte like A or AB")
        at += 1

    def expression(depth: int) -> None:
        nonlocal at
        if depth > MAX_DEPTH:
            raise fail("nested too deeply")
        while True:
            while peek() in ("+", "-"):
                at += 1
            primary(depth)
            if not peek() or peek() not in "+-*/<>":
                return
            at += 1

    def primary(depth: int) -> None:
        nonlocal at
        if at >= len(tokens):
            raise fail("ends too early")
        digits, name, _ = tokens[at]
        if digits:
            at += 1
        elif name and at + 1 < len(tokens) and tokens[at + 1][2] == "(":
            count = FUNCTIONS.get(name.upper())
            if count is None:
                raise fail(f"unknown function '{name}'")
            at += 2
            expression(depth + 1)
            given = 1
            while peek() in (":", ","):
                at += 1
                expression(depth + 1)
                given += 1
            take(")")
            if given != count:
                raise fail(f"{name} takes {count} values, not {given}")
        elif name:
            byte()
        elif peek() == "(":
            at += 1
            expression(depth + 1)
            take(")")
        elif peek() == "{":
            at += 1
            byte()
            take(":")
            if not re.fullmatch(r"[0-9]|[12][0-9]|3[01]", peek()):
                raise fail(f"'{peek()}' is no bit from 0 to 31")
            at += 1
            take("}")
        else:
            raise fail(f"unexpected '{peek()}'")

    expression(0)
    if at < len(tokens):
        raise fail(f"unexpected '{peek()}'")


MONITOR = re.compile(r"^CAN[0-9A-F]{3}$")
DBC = re.compile(r"^DBC:\d+\|\d+@[01][+-]\(-?[0-9.]+(e-?\d+)?,-?[0-9.]+(e-?\d+)?\)"
                 r"( ?m\d+(-\d+)?@\d+\|\d+(@[01])?){0,2}$", re.IGNORECASE)


def parse_request(text: str) -> str:
    value = text.upper()
    if MONITOR.match(value):
        if int(value[3:], 16) > 0x7FF:
            raise DataError(f"ModeAndPID {value}: the id does not fit into 11 bits")
        return value
    if value.startswith("0X"):
        value = value[2:]
    if not HEX.match(value) or len(value) % 2 or not 4 <= len(value) <= 14:
        raise DataError(f"ModeAndPID '{text}' is not a hex request like 220101")
    return value


def parse_id(text: str, what: str) -> str:
    if not text:
        return ""
    value = text.upper()
    # 6 hex digits: a 3-byte legacy header (J1850, ISO 9141-2, KWP2000).
    if not HEX.match(value) or len(value) not in (3, 6, 8):
        raise DataError(f"{what} '{text}' is not a CAN id like 7E4 or 18DA44F1, or a 3-byte legacy header")
    if len(value) == 3 and int(value, 16) > 0x7FF:
        raise DataError(f"{what} {value} does not fit into 11 bits")
    return value


def parse_float(text: str, what: str) -> float:
    try:
        return float(text)
    except ValueError:
        raise DataError(f"{what} '{text}' is not a number") from None


def rust(text: str) -> str:
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def number(value: float) -> str:
    text = repr(float(value))
    return text if ("." in text or "e" in text) else text + ".0"


def repeat(row: dict) -> str:
    if not row["repeat"]:
        return "ONCE"
    first, last, step = row["repeat"]
    # Step 0 with more than one value: the request counts up.
    return f"Repeat {{ first: {first}, count: {last - first + 1}, step: {step} }}"


def no_value(row: dict) -> str:
    if not row["no_value"]:
        return "ALWAYS"
    below, above = ("None" if v == "-" else f"Some({number(float(v))})" for v in row["no_value"])
    return f"NoValue {{ from_below: {below}, from_above: {above} }}"


def names(row: dict, lang: str) -> list[str]:
    """The names a row gives, one for each of its values."""
    if not row["repeat"]:
        return [row[lang]]
    first, last, _ = row["repeat"]
    return [row[lang].replace("{n}", str(n)) for n in range(first, last + 1)]


def write_rust(packs: list, total: int) -> None:
    lines = [
        "// Generated by tools/gen_pids.py from data/pids/*.csv and data/opendbc/*.csv, do not edit by hand.",
        f"// {len(packs)} packs, {total} values.",
        "// Under CC BY-SA 4.0, as adaptations of OBDb (data/pids/ATTRIBUTION.md): "
        + (", ".join(p["id"] for p in packs if p["licence"] != "MIT") or "none") + ".",
        "",
        "use crate::custom_pids::NoValue;",
        "use crate::pid_packs::{ALWAYS, CarRow, ONCE, PackRow, Repeat, ValueRow};",
        "use caruspex_data::pids::PidCategory as C;",
        "use caruspex_i18n::Text;",
        "",
        "pub(crate) static PACKS: &[PackRow] = &[",
    ]
    for p in packs:
        lines.append(f"    PackRow {{ id: {rust(p['id'])}, title: Text::new({rust(p['title_de'])}, "
                     f"{rust(p['title_en'])}), category: C::{p['category']}, listen: "
                     f"{'true' if p['listen'] else 'false'}, session: 0x{p['session']:02X} }},"
                     f"  // {p['file']}")
    lines += ["];", "", "pub(crate) static CARS: &[CarRow] = &["]
    for index, p in enumerate(packs):
        for brand, model, a, z in p["matches"]:
            lines.append(f"    CarRow {{ pack: {index}, brand: {rust(brand)}, model: {rust(model)}, "
                         f"year_from: {a}, year_to: {z} }},")
    lines += ["];", "", "pub(crate) static VALUES: &[ValueRow] = &["]
    for index, p in enumerate(packs):
        lines.append(f"    // {p['id']}")
        for r in p["rows"]:
            lines.append(
                f"    ValueRow {{ pack: {index}, name: Text::new({rust(r['de'])}, {rust(r['en'])}), "
                f"short_name: Text::new({rust(r['short_de'])}, {rust(r['short_en'])}), "
                f"request: {rust(r['request'])}, header: {rust(r['header'])}, "
                f"response: {rust(r['response'])}, equation: {rust(r['equation'])}, "
                f"min: {number(r['min'])}, max: {number(r['max'])}, unit: {rust(r['unit'])}, "
                f"source: {rust(r['source'])}, repeat: {repeat(r)}, no_value: {no_value(r)} }},")
    lines += ["];", ""]
    os.makedirs(os.path.dirname(RUST_TARGET), exist_ok=True)
    io.open(RUST_TARGET, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print(RUST_TARGET)


def load_pack(path: str) -> dict:
    name = os.path.basename(path)
    meta: dict[str, str] = {}
    matches: list[tuple[str, str, int, int]] = []
    rows: list[dict] = []
    source = ""
    repeated = empty = None
    header_seen = False
    with io.open(path, encoding="utf-8-sig", newline="") as f:
        text = f.read()
    # Comment lines are taken as they are, the rest goes through the CSV
    # reader one line at a time (pack values never span lines).
    for lineno, line in enumerate(text.splitlines(), start=1):
        line = line.strip()
        if not line:
            continue
        if line.startswith("#"):
            if line.startswith("#@"):
                key, _, value = line[2:].partition(":")
                key, value = key.strip(), value.strip()
                if key == "match":
                    m = MATCH.match(value)
                    if not m or int(m.group(3)) > int(m.group(4)):
                        raise DataError(f"{name}:{lineno}: match must be brand|model|from-to")
                    matches.append((m.group(1), m.group(2), int(m.group(3)), int(m.group(4))))
                    continue
                if key not in META_KEYS + OPTIONAL_KEYS:
                    raise DataError(f"{name}:{lineno}: unknown pack key '{key}'")
                meta[key] = value
            elif line[1:].strip().lower().startswith("source:"):
                source = line[1:].strip()[len("source:"):].strip()
            elif line[1:].strip().lower().startswith("repeat:"):
                m = REPEAT.match(line[1:].strip())
                if not m or int(m.group(2)) <= int(m.group(1)) or m.group(3) == "0":
                    raise DataError(f"{name}:{lineno}: repeat must be like 'Repeat: 1-88 step 2' "
                                    "or 'Repeat: 1-81 next request'")
                repeated = int(m.group(1)), int(m.group(2)), int(m.group(3) or 0)
            elif line[1:].strip().lower().startswith("no value:"):
                m = NO_VALUE.match(line[1:].strip())
                if not m:
                    raise DataError(f"{name}:{lineno}: write it like 'No value: 0 65.535'")
                empty = m.groups()
            continue
        cells = [c.strip() for c in next(csv.reader([line]))]
        where = f"{name}:{lineno}"
        if not header_seen:
            if cells != COLUMNS:
                raise DataError(f"{where}: header must be {','.join(COLUMNS)}")
            header_seen = True
            continue
        if len(cells) != len(COLUMNS):
            raise DataError(f"{where}: expected {len(COLUMNS)} columns, got {len(cells)}")
        r = dict(zip(COLUMNS, cells))
        try:
            if not source:
                raise DataError("no '# Source:' line above this value")
            check_bytes(r["Equation"])
            for col in ("Name", "ShortName", "Name DE", "ShortName DE", "Equation"):
                if not r[col]:
                    raise DataError(f"{col} is empty")
            for col in ("Name", "ShortName", "Name DE", "ShortName DE", "Units"):
                check_text(r[col], col)
            check_text(source, "source")
            low = source.lower()
            bad = [f for f in FORBIDDEN if f in low]
            if bad:
                raise DataError(f"the source names {bad[0]}, whose licence does not allow taking its data")
            if "obdb" in low and meta.get("licence") != "CC BY-SA 4.0":
                raise DataError("an OBDb source needs '#@ licence: CC BY-SA 4.0' above the header")
            header = parse_id(r["Header"], "Header")
            response = parse_id(r["Response"], "Response")
            if response and not header:
                raise DataError("Response without Header")
            if header and response and len(header) != len(response):
                raise DataError("Header and Response differ in width")
            if header == "7DF" and not re.match(r"^7E[89A-F]$", response):
                raise DataError("7DF is the broadcast address; leave Header empty, or name the one "
                                "unit whose answer is meant (7E8 to 7EF) in Response")
            for text, mark, wanted in ((r["Name"], "{n}", bool(repeated)),
                                       (r["Name DE"], "{n}", bool(repeated)),
                                       (r["Equation"], "[", bool(repeated and repeated[2]))):
                if (mark in text) != wanted:
                    raise DataError("'{n}' in the names and '[0]' in the equation belong to a "
                                    "'# Repeat:' line above the value")
            if repeated and not repeated[2]:
                request = parse_request(r["ModeAndPID"])
                if not re.match(r"^22[0-9A-F]{4}$", request):
                    raise DataError("only a request of service 22 with one identifier counts up")
                if int(request[2:], 16) + repeated[1] - repeated[0] > 0xFFFF:
                    raise DataError("the identifiers go beyond FFFF")
            if MONITOR.match(r["ModeAndPID"].upper()):
                if header or response:
                    raise DataError("a broadcast value (CANxxx) has no Header or Response")
                layouts, table, named = r["Equation"].partition("=")
                if table and not re.fullmatch(r"(\s+-?\d+:[^\s:]+)+", named):
                    raise DataError(f"'{named.strip()}' are no names of values like 6:R 7:P")
                if not all(DBC.match(part.strip()) for part in layouts.split(";")):
                    raise DataError(f"Equation '{r['Equation']}' is not a DBC signal like DBC:0|16@1+(0.01,0)")
            else:
                check_equation(r["Equation"])
            rows.append({
                "en": r["Name"], "short_en": r["ShortName"], "de": r["Name DE"],
                "short_de": r["ShortName DE"], "request": parse_request(r["ModeAndPID"]),
                "equation": r["Equation"], "min": parse_float(r["Min Value"], "Min Value"),
                "max": parse_float(r["Max Value"], "Max Value"), "unit": r["Units"],
                "header": header, "response": response, "source": source, "repeat": repeated,
                "no_value": empty,
            })
            repeated = empty = None
        except DataError as e:
            raise DataError(f"{where}: {e}") from None
    for key in META_KEYS:
        if not meta.get(key):
            raise DataError(f"{name}: missing '#@ {key}:' line")
    if not PACK_ID.match(meta["id"]):
        raise DataError(f"{name}: pack id '{meta['id']}' must be lower case words joined by '-'")
    if meta["category"] not in CATEGORIES:
        raise DataError(f"{name}: category must be one of {', '.join(CATEGORIES)}")
    check_text(meta["title_de"], f"{name}: title_de")
    check_text(meta["title_en"], f"{name}: title_en")
    if not rows:
        raise DataError(f"{name}: no values")
    for lang in ("en", "de"):
        used = [n for r in rows for n in names(r, lang)]
        dupes = sorted({n for n in used if used.count(n) > 1})
        if dupes:
            raise DataError(f"{name}: names used twice: {', '.join(dupes)}")
    licence = meta.get("licence", "MIT")
    if licence not in LICENCES:
        raise DataError(f"{name}: licence must be one of {', '.join(LICENCES)}")
    listen = meta.get("listen", "") == "yes"
    if meta.get("listen", "yes") not in ("yes", "no"):
        raise DataError(f"{name}: listen must be yes or no")
    if listen and not matches:
        raise DataError(f"{name}: a listening pack names its cars with '#@ match:' lines")
    if listen and any(not MONITOR.match(r["request"]) for r in rows):
        raise DataError(f"{name}: a listening pack holds only broadcast values (CANxxx)")
    if meta.get("session", "extended") != "extended":
        raise DataError(f"{name}: session can only be 'extended'")
    session = 0x03 if meta.get("session") == "extended" else 0
    if session and any(not r["request"].startswith("22") for r in rows):
        raise DataError(f"{name}: in the extended session only service 22 is read")
    return {"id": meta["id"], "title_de": meta["title_de"], "title_en": meta["title_en"],
            "category": CATEGORIES[meta["category"]], "rows": rows, "file": name,
            "listen": listen, "matches": matches, "licence": licence, "session": session}


def catalog_models() -> set[tuple[str, str]]:
    out: set[tuple[str, str]] = set()
    for name in sorted(os.listdir(VEHICLES)):
        if not name.endswith(".csv") or name == "brands.csv":
            continue
        with io.open(os.path.join(VEHICLES, name), encoding="utf-8") as f:
            lines = [line for line in f if line.strip() and not line.startswith("#")]
        for row in csv.DictReader(lines):
            out.add((row["brand"], row["model"]))
    return out


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    try:
        packs = []
        for order, folder in enumerate(DIRS):
            if not os.path.isdir(folder):
                continue
            for n in sorted(n for n in os.listdir(folder) if n.endswith(".csv")):
                pack = load_pack(os.path.join(folder, n))
                pack["order"] = order
                packs.append(pack)
        if not packs:
            raise DataError(f"no CSV files in {DATA}")
        ids = [p["id"] for p in packs]
        if len(set(ids)) != len(ids):
            raise DataError("a pack id is used twice")
        known = catalog_models()
        for p in packs:
            for brand, model, _, _ in p["matches"]:
                if (brand, model) not in known:
                    raise DataError(f"{p['file']}: {brand} {model} is not in the vehicle catalog")
    except DataError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1
    packs.sort(key=lambda p: (p["id"] != DEMO, p["order"], p["file"]))
    count = {p["id"]: sum(len(names(r, "en")) for r in p["rows"]) for p in packs}
    total = sum(count.values())

    write_rust(packs, total)
    counts = ", ".join(f"{name} {n}" for name, n in count.items())
    print(f"{len(packs)} packs, {total} values ({counts})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
