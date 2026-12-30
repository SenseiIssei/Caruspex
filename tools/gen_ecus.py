"""Generates crates/caruspex-data/src/generated/ecu_rows.rs from data/ecus/*.csv.

Every CSV holds the control units of one or more brand families, one per row:

    family,kind,request,response,bits,name_de,name_en,note

    family     brand family key as in DtcBrands (VAG, FORD, TOYOTA, ...)
    kind       engine gearbox brakes airbag steering instruments gateway body
               climate parking lighting doors seats infotainment battery
               charger hybrid other
    request    CAN id the tester sends to, hex without 0x ("7E0", "18DA10F1")
    response   CAN id the control unit answers on, hex
    bits       11, 29, or ext for BMW style extended addressing: 11-bit ids,
               request 6F1 for every unit, response 6xx, and xx (the unit's
               diagnostic address) as the first data byte of every frame;
               sub for units that share both ids and are told apart by a
               sub-address in front of every frame, theirs as well as ours
               (ISO 15765-2, mixed addressing; Toyota's 750). It goes in
               front of both ids: request 2A750, response 2A758
    name_de    display name in German
    name_en    display name in English
    note       free text for maintainers (VAG address, model range, ...),
               copied into the generated file as a comment only

A file may have one more column at the end:

    alarm      "yes" when asking this unit can set off the car's alarm. No
               scan asks such a unit by itself, only when the user picks it,
               and every car of the family gets the notice about it (see
               alarm_units() and alarm_notice() in ecu_addresses.rs)

and after it, or instead of it, one more:

    scan       "no" for a unit that is only named: no list asks it by
               itself, but when the BMW survey or the full address sweep
               finds it, it shows this name (ecu_names() in
               ecu_addresses.rs). For units that one source saw on one car,
               so that every other car of the family does not wait for them.
               The model instead of "no", as brand|model or
               brand|model|generation of data/vehicles ("Nissan|Rogue|T33"),
               several with ";" between them: the scan asks the unit at
               these cars, and at all others it is only named
               (units_of_model() in ecu_addresses.rs)

Lines starting with '#' are comments. Only addresses with a reliable source
go in; say where they come from in the comment at the top of the file.
The scan order is decided in crates/caruspex-data/src/ecu_addresses.rs from the kind, so the row
order inside a file only matters within one kind.

data/ecu_one_model.csv lists the units that rest on a single model (family,
model, answer ids). Their names get the model in brackets; it is written to
ecu_one_model.rs next to ecu_rows.rs.

    py -I tools/gen_ecus.py
"""

from __future__ import annotations

import csv
import io
import os
import re
import sys

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(HERE, "data", "ecus")
RUST_TARGET = os.path.join(HERE, "crates", "caruspex-data", "src", "generated", "ecu_rows.rs")
VEHICLES = os.path.join(HERE, "data", "vehicles")
ONE_MODEL = os.path.join(HERE, "data", "ecu_one_model.csv")
ONE_MODEL_TARGET = os.path.join(os.path.dirname(RUST_TARGET), "ecu_one_model.rs")

COLUMNS = ["family", "kind", "request", "response", "bits", "name_de", "name_en", "note"]
# The optional last columns, see above.
ALARM = "alarm"
SCAN = "scan"
HEADERS = (COLUMNS, COLUMNS + [ALARM], COLUMNS + [SCAN], COLUMNS + [ALARM, SCAN])

# Same keys as FAMILIES in crates/caruspex-data/src/generated/dtc_brands.rs. The test
# checks that every family of the ECU lists is known there.
FAMILIES = [
    "VAG", "BMW", "MERCEDES", "FORD", "MAZDA", "GM", "OPEL", "TOYOTA", "HONDA",
    "NISSAN", "HYUNDAI", "RENAULT", "PSA", "FIAT",
    "CHRYSLER", "VOLVO", "SUBARU", "MITSUBISHI", "PORSCHE", "JLR", "SUZUKI",
    "SAAB", "ISUZU", "MG", "BYD", "MAXUS", "GWM", "GAC",
    "DAIHATSU", "MASERATI", "AIWAYS", "CHANGAN", "GEELY", "TESLA", "CHERY", "RIVIAN",
]

KINDS = {
    "engine": "Engine", "gearbox": "Gearbox", "brakes": "Brakes", "airbag": "Airbag",
    "steering": "Steering", "instruments": "Instruments", "gateway": "Gateway",
    "body": "Body", "climate": "Climate", "parking": "Parking", "lighting": "Lighting",
    "doors": "Doors", "seats": "Seats", "infotainment": "Infotainment",
    "battery": "Battery", "charger": "Charger", "hybrid": "Hybrid", "other": "Other",
}

HEX = re.compile(r"^[0-9A-F]{1,8}$")


class DataError(Exception):
    pass


def check_text(text: str, where: str) -> None:
    for bad in (chr(0x2014), chr(0x2013)):  # em dash, en dash
        if bad in text:
            raise DataError(f"{where}: no long dashes in user-visible text")
    if '"' in text or "\\" in text:
        raise DataError(f"{where}: quotes and backslashes are not allowed")


def parse_id(text: str, bits: int, what: str) -> int:
    value = text.upper()
    if not HEX.match(value):
        raise DataError(f"{what} '{text}' is not a hex id like 7E0")
    number = int(value, 16)
    limit = 0x7FF if bits == 11 else 0x1FFFFFFF
    if number > limit:
        raise DataError(f"{what} {value} does not fit into {bits} bits")
    return number


def catalogue() -> set[str]:
    """Every "brand|model" and "brand|model|generation" of data/vehicles."""
    out: set[str] = set()
    for name in sorted(os.listdir(VEHICLES)):
        if not name.endswith(".csv"):
            continue
        with io.open(os.path.join(VEHICLES, name), encoding="utf-8", newline="") as f:
            for cells in csv.reader(line for line in f if not line.startswith("#")):
                if len(cells) > 3:
                    out.add("|".join(cells[:2]))
                    out.add("|".join(cells[:3]))
    return out


def build_row(r: dict, cars: set[str]) -> dict:
    if r["family"] not in FAMILIES:
        raise DataError(f"unknown family '{r['family']}'")
    if r["kind"] not in KINDS:
        raise DataError(f"unknown kind '{r['kind']}'")
    if r["bits"] not in ("11", "29", "ext", "sub"):
        raise DataError("bits must be 11, 29, ext or sub")
    extended_address = -1
    if r["bits"] == "sub":
        # The ids stay as they are written: only so they tell the units apart.
        bits = 11
        request = parse_id(r["request"], 29, "request")
        response = parse_id(r["response"], 29, "response")
        extended_address = request >> 12
        if not 0 < extended_address < 0xF1 or response >> 12 != extended_address:
            raise DataError("sub needs the same sub-address from 01 to F0 in front of both ids")
        if (request | response) & 0x800:
            raise DataError("behind the sub-address goes an id of 11 bits")
    else:
        bits = 11 if r["bits"] == "ext" else int(r["bits"])
        request = parse_id(r["request"], bits, "request")
        response = parse_id(r["response"], bits, "response")
    if request == response:
        raise DataError("request and response must differ")
    if bits == 11 and request == 0x7DF:
        raise DataError("7DF is the OBD broadcast address, not a control unit")
    if r["bits"] == "ext":
        if request != 0x6F1 or (response & 0xF00) != 0x600:
            raise DataError("extended addressing needs request 6F1 and a response 6xx")
        extended_address = response & 0xFF
    if r.get(ALARM, "") not in ("", "yes"):
        raise DataError("alarm must be yes or empty")
    scan = r.get(SCAN, "")
    models = [] if scan in ("", "no") else scan.split(";")
    for model in models:
        if model not in cars:
            raise DataError(f"scan must be empty, no or a car of data/vehicles, not '{model}'")
    if r.get(ALARM) and scan == "no":
        raise DataError("a unit that is only named is never asked, so it needs no alarm")
    if r.get(ALARM) and extended_address >= 0:
        # Such units share the request id, and the lookup goes by it.
        raise DataError("alarm does not work with extended addressing")
    if not r["name_de"] or not r["name_en"]:
        raise DataError("name needs German and English")
    for col in ("name_de", "name_en", "note"):
        check_text(r[col], col)
    return {
        "family": r["family"], "kind": KINDS[r["kind"]], "request": request,
        "response": response, "ext": bits == 29, "xaddr": extended_address, "de": r["name_de"],
        "en": r["name_en"], "note": r["note"], "alarm": r.get(ALARM) == "yes",
        "named_only": scan == "no", "models": models,
    }


def load_rows() -> list[dict]:
    out: list[dict] = []
    seen: set[tuple] = set()
    cars = catalogue()
    files = sorted(n for n in os.listdir(DATA) if n.endswith(".csv"))
    if not files:
        raise DataError(f"no CSV files in {DATA}")
    for name in files:
        columns: list[str] = []
        with io.open(os.path.join(DATA, name), encoding="utf-8", newline="") as f:
            for lineno, raw in enumerate(csv.reader(f), start=1):
                if not raw or not "".join(raw).strip():
                    continue
                if raw[0].strip().startswith("#"):
                    continue
                cells = [c.strip() for c in raw]
                if not columns:
                    if cells not in HEADERS:
                        raise DataError(f"{name}: header must be {','.join(COLUMNS)}, then {ALARM} and {SCAN} if needed")
                    columns = cells
                    continue
                where = f"{name}:{lineno}"
                if len(cells) != len(columns):
                    raise DataError(f"{where}: expected {len(columns)} columns, got {len(cells)}")
                try:
                    row = build_row(dict(zip(columns, cells)), cars)
                except DataError as e:
                    raise DataError(f"{where}: {e}") from None
                keys = [("response", row["response"], row["ext"])]
                # BMW's units all share the request id.
                if row["request"] != 0x6F1:
                    keys.insert(0, ("request", row["request"], row["ext"]))
                for key in keys:
                    if (row["family"],) + key in seen:
                        raise DataError(f"{where}: {key[0]} {key[1]:X} twice in {row['family']}")
                    seen.add((row["family"],) + key)
                out.append(row)
    return out


def load_one_model(rows: list[dict]) -> list[tuple[str, int, str]]:
    """The units that rest on one model: family, answer id and model."""
    known = {(r["family"], r["response"]): r for r in rows}
    out: list[tuple[str, int, str]] = []
    seen: set[tuple[str, int]] = set()
    with io.open(ONE_MODEL, encoding="utf-8", newline="") as f:
        lines = [c for c in csv.reader(f) if c and not c[0].startswith("#")]
    if lines[0] != ["family", "model", "responses"]:
        raise DataError("ecu_one_model.csv: header must be family,model,responses")
    for family, model, responses in lines[1:]:
        check_text(model, f"ecu_one_model.csv: {model}")
        for text in responses.split():
            where = f"ecu_one_model.csv: {family} {text}"
            key = (family, parse_id(text, 29, "response"))
            if key not in known:
                raise DataError(f"{where}: no such unit in data/ecus")
            if key in seen:
                raise DataError(f"{where}: listed twice")
            if model in known[key]["de"] or model in known[key]["en"]:
                raise DataError(f"{where}: the name already says {model}")
            seen.add(key)
            out.append((*key, model))
    return out


def write_one_model(units: list[tuple[str, int, str]]) -> None:
    lines = [
        "// Generated by tools/gen_ecus.py from data/ecu_one_model.csv, do not edit by hand.",
        "",
        "/// The units that rest on a single model: family, response id and model.",
        "pub(crate) static ONE_MODEL: &[(&str, u32, &str)] = &[",
    ]
    lines += [f"    ({rust(family)}, 0x{response:X}, {rust(model)})," for family, response, model in units]
    lines += ["];", ""]
    io.open(ONE_MODEL_TARGET, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print(ONE_MODEL_TARGET)


def rust(text: str) -> str:
    return '"' + text + '"'


def write_rust(rows: list[dict], families: list[str]) -> None:
    lines = [
        "// Generated by tools/gen_ecus.py from data/ecus/*.csv, do not edit by hand.",
        f"// {len(families)} families, {len(rows)} control units.",
        "",
        "use crate::ecu_addresses::{EcuKind as K, EcuRow};",
        "use caruspex_i18n::Text;",
        "",
        "pub(crate) static ECU_ROWS: &[EcuRow] = &[",
    ]
    for r in rows:
        xaddr = r["xaddr"] if r["xaddr"] < 0 else hex(r["xaddr"])
        line = (f"    EcuRow {{ family: {rust(r['family'])}, request: 0x{r['request']:X}, "
                f"response: 0x{r['response']:X}, extended29: {'true' if r['ext'] else 'false'}, "
                f"extended_address: {xaddr}, kind: K::{r['kind']}, "
                f"name: Text::new({rust(r['de'])}, {rust(r['en'])}) }},")
        if r["note"]:
            line += f"  // {r['note']}"
        lines.append(line)
    lines += [
        "];",
        "",
        "/// The units whose `alarm` column says yes: family and request id.",
        "pub(crate) static ALARM_UNITS: &[(&str, u32)] = &[",
    ]
    lines += [f"    ({rust(r['family'])}, 0x{r['request']:X})," for r in rows if r["alarm"]]
    lines += [
        "];",
        "",
        "/// The units whose `scan` column says no: family and response id.",
        "pub(crate) static NAMED_ONLY: &[(&str, u32)] = &[",
    ]
    lines += [f"    ({rust(r['family'])}, 0x{r['response']:X})," for r in rows if r["named_only"]]
    lines += [
        "];",
        "",
        "/// The units whose `scan` column names a car, which is the only one a scan asks",
        "/// them at: family, response id and brand|model or brand|model|generation.",
        "pub(crate) static ASKED_AT: &[(&str, u32, &str)] = &[",
    ]
    lines += [f"    ({rust(r['family'])}, 0x{r['response']:X}, {rust(m)})," for r in rows for m in r["models"]]
    lines += ["];", ""]
    os.makedirs(os.path.dirname(RUST_TARGET), exist_ok=True)
    io.open(RUST_TARGET, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print(RUST_TARGET)


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    try:
        rows = load_rows()
        one_model = load_one_model(rows)
    except DataError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1

    # Keep the families in the order of the DTC database, which is also the
    # order the ecu_addresses module reports them in.
    rows.sort(key=lambda r: FAMILIES.index(r["family"]))
    families = [f for f in FAMILIES if any(r["family"] == f for r in rows)]

    write_rust(rows, families)
    write_one_model(one_model)
    counts = ", ".join(f"{f} {sum(1 for r in rows if r['family'] == f)}" for f in families)
    print(f"{len(families)} families, {len(rows)} control units ({counts})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
