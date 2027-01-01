"""Generates crates/caruspex-vehicles/src/generated/catalog.rs from data/vehicles/*.csv.

brands.csv lists every brand once:

    name,country_de,country_en,group,market

group is one of vag, bmw, mb, ford, gm, chrysler or empty. It decides which
manufacturer plug older cars have and which OBD-II protocol a US car of the
1990s speaks. market (eu or na) is the default for the rows of that brand.

Every other CSV holds one model generation per row:

    brand,model,generation,from,to,body,power,vin,connector,location,
    aliases,note_de,note_en,bus,protocols,source

Only the first seven columns are required. Empty columns are filled in from
the brand group, the market and the years, the same rules a person would
apply. Fill them in by hand only where a model differs from the rule.

    from, to     production years, to = 0 or empty while still built
    body         hatch sedan estate suv van coupe cabrio pickup mpv micro roadster moto truck
    power        letters: P petrol, D diesel, H hybrid, X plug-in, E electric, G gas
    vin          model codes from the VIN, space separated (VAG "1J", Mercedes "203")
    connector    none obd2 vag2x2 bmw20 mb38 other moto j1939, optionally with a later
                 connector: "vag2x2>obd2@1996" means round plugs, from about
                 1996 the 16-pin socket. "obd2?" is a socket nobody documents:
                 no rule asked for the standard readout where the car was sold.
                 It may stand on either side: "none>obd2?@2001", "obd2?>obd2@2017"
    location     dashleft (driver side under the dashboard, near the steering
                 column), column, footwell, fusebox, console, ashtray,
                 passenger, engine, rear, seat (motorcycles); empty if not known
    aliases      extra search words separated by '|'
    bus          kline can pwm vpw mixed
    protocols    ELM327 protocol digits in the order to try
    source       where the row comes from: a free register or data set with the
                 entry that shows the model and its first year, for example
                 "RDW e4*2018/858*00310, 2026-04" (type approval and month of
                 the first registrations, tools/gen_rdw.py --lookup) or "EPA
                 2025" (first model year at fueleconomy.gov). Not shipped. Every
                 new row needs it (CHECKED_FROM)

Motorcycles (moto.csv) have body moto and connector moto: the maker's
diagnostic plug with an adapter cable to OBD-II (crates/caruspex-vehicles/src/moto.rs).

Trucks (trucks.csv) have body truck and are diagnosed over SAE J1939, not
OBD-II, so they get no ELM327 protocol order: connector j1939 is the round
9-pin socket of North American trucks, obd2 the 16-pin socket European
trucks have since Euro 6 (crates/caruspex-vehicles/src/truck.rs).

data/obd_sockets.csv names the exact spot of the socket for the most common
generations (brand,model,generation,spot,cover) and overrides the location
column for them; spot is one of the codes in SPOT, cover is yes when a flap
or cover hides the socket.

data/search_names.csv adds names of versions (RS 6, GTI) to the search words
of a generation (brand,model,generation,names,source).

The files world_*.csv are under CC BY-SA 4.0, mostly after Wikipedia
(ATTRIBUTION.md in that folder). They come last, and their rows are cars sold
outside Europe and North America: a car sold here is offered before one of
the same name sold elsewhere. "#@ sold=here" says that the following rows of
such a file were sold here, "#@ sold=elsewhere" goes back.

A comment line "#@ market=na" switches the market for the following rows of
that file, "#@ market=" goes back to the brand default.

    py -I tools/gen_vehicles.py
"""

from __future__ import annotations

import csv
import io
import os
import sys

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(HERE, "data", "vehicles")
TARGET_RS = os.path.join(HERE, "crates", "caruspex-vehicles", "src", "generated", "catalog.rs")

COLUMNS = ["brand", "model", "generation", "from", "to", "body", "power", "vin",
           "connector", "location", "aliases", "note_de", "note_en", "bus", "protocols", "source"]
# Files under their own licence, by default with cars sold elsewhere.
WORLD = "world_"
# A generation that starts in or after this year
# must name its source.
CHECKED_FROM = 2026

BODY = {
    "hatch": "Hatchback", "sedan": "Sedan", "estate": "Estate", "suv": "Suv",
    "van": "Van", "coupe": "Coupe", "cabrio": "Convertible", "pickup": "Pickup",
    "mpv": "Mpv", "micro": "Microcar", "roadster": "Roadster", "moto": "Motorcycle",
    "truck": "Truck",
}
POWER = {"P": "PtPetrol", "D": "PtDiesel", "H": "PtHybrid", "X": "PtPlugIn",
         "E": "PtElectric", "G": "PtGas"}
CONNECTOR = {"none": "None", "obd2": "Obd2", "vag2x2": "Vag2x2", "bmw20": "Bmw20",
             "mb38": "Mb38", "other": "Other", "moto": "Moto",
             "j1939": "J1939"}
LOCATION = {
    "": "Unknown", "dashleft": "UnderDashLeft", "column": "UnderSteeringColumn",
    "footwell": "FootwellCover", "fusebox": "FuseBox", "console": "CentreConsole",
    "ashtray": "BehindAshtray", "passenger": "PassengerSide", "engine": "EngineBay",
    "rear": "RearConsole", "seat": "UnderSeat",
}
# Exact spots of data/obd_sockets.csv: spot code -> (SocketSpot, location code).
SPOT = {
    "dash_left": ("DashLeftOfColumn", "dashleft"), "dash_right": ("DashRightOfColumn", "dashleft"),
    "above_pedals": ("AbovePedals", "dashleft"), "below_column": ("BelowColumn", "column"),
    "footwell_left": ("FootwellLeft", "footwell"), "fusebox_lower": ("FuseBoxLower", "fusebox"),
    "console_front": ("ConsoleFront", "console"), "console_side": ("ConsoleSide", "console"),
    "passenger": ("Passenger", "passenger"), "rear_console": ("RearConsole", "rear"),
    "engine": ("EngineBay", "engine"), "seat": ("UnderSeat", "seat"),
}
SOCKETS = os.path.join(HERE, "data", "obd_sockets.csv")
SEARCH_NAMES = os.path.join(HERE, "data", "search_names.csv")
BUS = {"kline": "KLine", "can": "Can", "pwm": "Pwm", "vpw": "Vpw", "mixed": "Mixed"}

# ELM327 protocol numbers: 1 J1850 PWM, 2 J1850 VPW, 3 ISO 9141-2,
# 4 KWP 5-baud, 5 KWP fast, 6-9 CAN. Same orders as crates/caruspex-vehicles/src/vehicles.rs.
ORDER = {
    "kline": "5436789",
    "can": "6789543",
    "pwm": "1265439",
    "vpw": "2165439",
    "mixed": "6543789",
    "mixed-ford": "615437892",
    "mixed-gm": "625437891",
    "mixed-chrysler": "623547891",
    "kline-chrysler": "325467891",
}

CURRENT_YEAR = 2026


class DataError(Exception):
    pass


def default_connector(group: str, market: str, y0: int, y1: int) -> str:
    """Connector after the usual rules, as "early" or "early>late@year"."""
    if y0 >= 1996:
        return "obd2"
    if market == "na":
        early, switch = "other", 1996
    elif group == "vag":
        if y0 < 1990:
            return "none>vag2x2@1990" if y1 >= 1991 else "none"
        early, switch = "vag2x2", 1996
    elif group == "bmw":
        if y0 < 1987:
            return "none>bmw20@1987" if y1 >= 1988 else "none"
        early, switch = "bmw20", 2001
    elif group == "mb":
        early = "mb38" if y0 >= 1993 else "other"
        switch = 2001
    else:
        if y0 < 1987:
            # Long runners got a socket with EOBD, the others at least a
            # manufacturer plug once fuel injection with fault memory came.
            if y1 >= 2002:
                return "none>obd2@2001"
            if y1 >= 1991:
                return "none>other@1990"
            return "none"
        early, switch = "other", 1996
    if y1 >= switch + 1:
        return f"{early}>obd2@{switch}"
    return early


def default_bus(group: str, market: str, power: str, obd_from: int, y1: int) -> str:
    if power == "E" or obd_from >= 2008:
        return "can"
    if group == "vag" and market != "na" and obd_from <= 2001:
        # VAG stayed with K-Line for the whole life of these generations.
        return "kline"
    if market == "na":
        if y1 <= 2003:
            return {"ford": "pwm", "gm": "vpw", "chrysler": "kline"}.get(group, "kline")
        return "mixed"
    if y1 <= 2003:
        return "kline"
    return "mixed"


def default_order(group: str, market: str, bus: str) -> str:
    if market == "na" and group in ("ford", "gm", "chrysler"):
        key = f"{bus}-{group}"
        if key in ORDER:
            return ORDER[key]
    return ORDER[bus]


# Later than any model year: no year of the generation has a documented socket.
ASSUMED_ALWAYS = 9999


def parse_connector(text: str) -> tuple[str, str, int, int]:
    """Early and late connector, the year of the change (0 = none) and the year
    up to which an OBD-II socket is only assumed (0 = never, ASSUMED_ALWAYS)."""
    early, arrow, rest = text.partition(">")
    late, _, year = rest.partition("@")
    if not arrow:
        late, year = early, "0"
    name_early, name_late = early.removesuffix("?"), late.removesuffix("?")
    if name_early not in CONNECTOR or name_late not in CONNECTOR or not year.isdigit() or (arrow and year == "0"):
        raise DataError(f"bad connector '{text}', expected like vag2x2>obd2@1996")
    for name in (early, late):
        if name.endswith("?") and name != "obd2?":
            raise DataError(f"'{name}': only obd2 can be assumed")
    if (early, late) == ("obd2", "obd2?"):
        raise DataError("a documented socket does not become an assumed one")
    until = ASSUMED_ALWAYS if late == "obd2?" else int(year) if early == "obd2?" else 0
    return name_early, name_late, int(year), until


def check_text(text: str, where: str) -> None:
    for bad in ("\u2014", "\u2013"):  # em dash, en dash
        if bad in text:
            raise DataError(f"{where}: no long dashes in user-visible text")
    if '"' in text or "\\" in text:
        raise DataError(f"{where}: quotes and backslashes are not allowed")


def rust(text: str) -> str:
    return '"' + text + '"'


def rust_power(power: str) -> str:
    """Powertrain flags as Rust constants, from the table names (PtPetrol -> PT_PETROL)."""
    out = []
    for name in power.split(" | "):
        out.append("PT_" + "".join("_" + c if c.isupper() else c.upper() for c in name[2:]).lstrip("_"))
    return " | ".join(out)


def write_rust(brands: dict, rows: list[dict]) -> None:
    lines = [
        "// Generated by tools/gen_vehicles.py from data/vehicles/*.csv, do not edit by hand.",
        "// No counts here: two branches that add models would always collide.",
        "",
        "use crate::catalog::{",
        "    BodyType as B, BrandInfo, Connector as C, PT_DIESEL, PT_ELECTRIC, PT_GAS, PT_HYBRID,",
        "    PT_PETROL, PT_PLUG_IN, SocketLocation as L, SocketSpot as S, VehicleGeneration,",
        "};",
        "use crate::vehicles::BusKind as K;",
        "use caruspex_i18n::Text;",
        "",
        "#[rustfmt::skip]",
        "pub(crate) static BRANDS: &[BrandInfo] = &[",
    ]
    for name in sorted(brands, key=str.casefold):
        b = brands[name]
        lines.append(
            f"    BrandInfo {{ name: {rust(name)}, country: Text::new({rust(b['de'])}, {rust(b['en'])}), "
            f"group: {rust(b['group'])} }},")
    lines += ["];", "", "#[rustfmt::skip]", "pub(crate) static GENERATIONS: &[VehicleGeneration] = &["]
    world = False
    for r in rows:
        if r["world"] and not world:
            world = True
            lines += ["    // From here on under CC BY-SA 4.0, mostly after Wikipedia: data/vehicles/world_*.csv,",
                      "    // see data/vehicles/ATTRIBUTION.md."]
        lines.append(
            f"    VehicleGeneration {{ brand: {rust(r['brand'])}, model: {rust(r['model'])}, "
            f"generation: {rust(r['generation'])}, year_from: {r['from']}, year_to: {r['to']}, "
            f"body: B::{r['body']}, powertrains: {rust_power(r['power'])}, "
            f"connector: C::{r['early']}, late_connector: C::{r['late']}, connector_change: {r['switch']}, "
            f"assumed_until: {r['assumed_until']}, "
            f"bus: K::{r['bus']}, protocol_order: {rust(r['order'])}, location: L::{r['location']}, "
            f"spot: S::{r['spot']}, spot_cover: {r['cover']}, "
            f"note: Text::new({rust(r['note_de'])}, {rust(r['note_en'])}), "
            f"vin_model_codes: {rust(r['vin'])}, aliases: {rust(r['aliases'])}, us_market: {r['us']}, "
            f"sold_elsewhere: {'true' if r['elsewhere'] else 'false'} }},")
    lines += ["];", ""]
    os.makedirs(os.path.dirname(TARGET_RS), exist_ok=True)
    io.open(TARGET_RS, "w", encoding="utf-8", newline="\n").write("\n".join(lines))


def load_brands() -> dict[str, dict[str, str]]:
    brands: dict[str, dict[str, str]] = {}
    with io.open(os.path.join(DATA, "brands.csv"), encoding="utf-8", newline="") as f:
        rows = [r for r in csv.reader(f) if r and not r[0].startswith("#")]
    header = rows[0]
    if header != ["name", "country_de", "country_en", "group", "market"]:
        raise DataError("brands.csv: unexpected header")
    for r in rows[1:]:
        r = (r + [""] * 5)[:5]
        name, de, en, group, market = (c.strip() for c in r)
        if name in brands:
            raise DataError(f"brands.csv: {name} twice")
        if group not in ("", "vag", "bmw", "mb", "ford", "gm", "chrysler"):
            raise DataError(f"brands.csv: {name}: unknown group {group}")
        if market not in ("eu", "na"):
            raise DataError(f"brands.csv: {name}: market must be eu or na")
        check_text(de + en, f"brands.csv {name}")
        brands[name] = {"de": de, "en": en, "group": group, "market": market}
    return brands


def load_rows(brands: dict[str, dict[str, str]]) -> list[dict]:
    out: list[dict] = []
    seen: set[tuple] = set()
    files = sorted((n for n in os.listdir(DATA) if n.endswith(".csv") and n != "brands.csv"),
                   key=lambda n: (n.startswith(WORLD), n))
    for name in files:
        path = os.path.join(DATA, name)
        market_override = ""
        elsewhere = name.startswith(WORLD)
        header_seen = False
        with io.open(path, encoding="utf-8", newline="") as f:
            for lineno, raw in enumerate(csv.reader(f), start=1):
                if not raw or not "".join(raw).strip():
                    continue
                first = raw[0].strip()
                if first.startswith("#@"):
                    key, _, value = first[2:].strip().partition("=")
                    if (key.strip(), value.strip()) in (("sold", "here"), ("sold", "elsewhere")) and name.startswith(WORLD):
                        elsewhere = value.strip() == "elsewhere"
                        continue
                    if key.strip() != "market" or value.strip() not in ("", "eu", "na"):
                        raise DataError(f"{name}:{lineno}: unknown directive {first}")
                    market_override = value.strip()
                    continue
                if first.startswith("#"):
                    continue
                if not header_seen:
                    if [c.strip() for c in raw] != COLUMNS[:len(raw)] or len(raw) < 7:
                        raise DataError(f"{name}: header must be {','.join(COLUMNS)}")
                    header_seen = True
                    continue
                where = f"{name}:{lineno}"
                if len(raw) > len(COLUMNS):
                    raise DataError(f"{where}: too many columns")
                r = dict(zip(COLUMNS, [c.strip() for c in raw] + [""] * (len(COLUMNS) - len(raw))))
                try:
                    out.append(build_row(r, brands, market_override, where))
                    out[-1]["world"] = name.startswith(WORLD)
                    out[-1]["elsewhere"] = elsewhere
                except DataError as e:
                    raise DataError(f"{where}: {e}") from None
                key = (r["brand"], r["model"], r["generation"], r["from"])
                if key in seen:
                    raise DataError(f"{where}: duplicate row {key}")
                seen.add(key)
    return out


def build_row(r: dict, brands: dict, market_override: str, where: str) -> dict:
    brand = r["brand"]
    if brand not in brands:
        raise DataError(f"brand '{brand}' missing in brands.csv")
    info = brands[brand]
    group = info["group"]
    market = market_override or info["market"]
    if not r["model"]:
        raise DataError("model is empty")
    try:
        y0 = int(r["from"])
        y1 = int(r["to"] or "0")
    except ValueError:
        raise DataError("years must be numbers") from None
    if not 1930 <= y0 <= CURRENT_YEAR + 1:
        raise DataError(f"implausible start year {y0}")
    if y1 and (y1 < y0 or y1 > CURRENT_YEAR + 1):
        raise DataError(f"implausible end year {y1}")
    y1eff = y1 or CURRENT_YEAR
    if r["body"] not in BODY:
        raise DataError(f"unknown body '{r['body']}'")
    power = r["power"]
    if not power or any(c not in POWER for c in power):
        raise DataError(f"bad power '{power}'")

    connector = r["connector"] or default_connector(group, market, y0, y1eff)
    # "obd2?": the car probably has the socket, but no source says so.
    early, late, switch, assumed_until = parse_connector(connector)
    if switch and not (y0 < switch <= y1eff):
        raise DataError(f"connector change {switch} outside {y0}-{y1eff}")

    if r["body"] == "truck" or "j1939" in (early, late):
        if r["body"] != "truck":
            raise DataError("connector j1939 only on trucks")
        if r["protocols"]:
            raise DataError("trucks speak J1939, no ELM327 protocol order")
        bus = r["bus"] or "can"
        if bus != "can":
            raise DataError("J1939 runs on CAN")
        order = ""
    elif "moto" in (early, late):
        bus = r["bus"] or "mixed"
        if bus not in BUS:
            raise DataError(f"unknown bus '{bus}'")
        # CAN 500 kbit first (ISO 15765), then KWP2000 fast init (ISO 14230).
        order = r["protocols"] or "65"
    elif "obd2" in (early, late):
        obd_from = y0 if early == "obd2" else switch
        bus = r["bus"] or default_bus(group, market, power, obd_from, y1eff)
        if bus not in BUS:
            raise DataError(f"unknown bus '{bus}'")
        order = r["protocols"] or default_order(group, market, bus)
    else:
        if r["bus"] or r["protocols"]:
            raise DataError("bus and protocols make no sense without an OBD-II socket")
        bus = "kline"
        order = ""
    if any(c not in "123456789" for c in order) or len(set(order)) != len(order):
        raise DataError(f"bad protocol order '{order}'")

    location = r["location"]
    if location not in LOCATION:
        raise DataError(f"unknown location '{location}'")
    if not location and early in ("bmw20", "mb38") and late == early:
        location = "engine"

    if bool(r["note_de"]) != bool(r["note_en"]):
        raise DataError("note needs German and English")
    if y0 >= CHECKED_FROM and not r["source"]:
        raise DataError("a new generation needs its source")
    for col in ("model", "generation", "note_de", "note_en", "aliases", "vin", "source"):
        check_text(r[col], where)

    return {
        "brand": brand, "model": r["model"], "generation": r["generation"],
        "from": y0, "to": y1, "body": BODY[r["body"]],
        "power": " | ".join(POWER[c] for c in "PDHXEG" if c in power),
        "assumed_until": assumed_until,
        "early": CONNECTOR[early], "late": CONNECTOR[late], "switch": switch,
        "bus": BUS[bus], "order": order, "location": LOCATION[location],
        "note_de": r["note_de"], "note_en": r["note_en"],
        "vin": " ".join(r["vin"].split()), "aliases": r["aliases"],
        "us": "true" if market == "na" else "false",
        "spot": "Unknown", "cover": "false",
    }


def apply_sockets(rows: list[dict]) -> int:
    """Exact spots from data/obd_sockets.csv; returns how many rows got one."""
    by_key = {(r["brand"], r["model"], r["generation"]): r for r in rows}
    done = set()
    with io.open(SOCKETS, encoding="utf-8", newline="") as f:
        lines = [line for line in f if line.strip() and not line.startswith("#")]
    reader = csv.reader(lines)
    if next(reader) != ["brand", "model", "generation", "spot", "cover"]:
        raise DataError("obd_sockets.csv: header must be brand,model,generation,spot,cover")
    for number, cells in enumerate(reader, start=2):
        if len(cells) != 5:
            raise DataError(f"obd_sockets.csv row {number}: expected 5 columns")
        brand, model, generation, spot, cover = (c.strip() for c in cells)
        key = (brand, model, generation)
        if key not in by_key:
            raise DataError(f"obd_sockets.csv row {number}: {brand} {model} {generation} is not in the catalog")
        if key in done:
            raise DataError(f"obd_sockets.csv row {number}: {brand} {model} {generation} twice")
        if spot not in SPOT:
            raise DataError(f"obd_sockets.csv row {number}: unknown spot '{spot}'")
        if cover not in ("yes", "no"):
            raise DataError(f"obd_sockets.csv row {number}: cover must be yes or no")
        r = by_key[key]
        if "Obd2" not in (r["early"], r["late"]) and "Moto" not in (r["early"], r["late"]):
            raise DataError(f"obd_sockets.csv row {number}: {brand} {model} {generation} has no OBD socket")
        r["spot"], location = SPOT[spot]
        r["location"] = LOCATION[location]
        r["cover"] = "true" if cover == "yes" else "false"
        done.add(key)
    return len(done)


def apply_search_names(rows: list[dict]) -> int:
    """Names of versions from data/search_names.csv, added to the search words."""
    by_key = {(r["brand"], r["model"], r["generation"]): r for r in rows}
    done = set()
    with io.open(SEARCH_NAMES, encoding="utf-8", newline="") as f:
        reader = csv.reader(line for line in f if line.strip() and not line.startswith("#"))
        if next(reader) != ["brand", "model", "generation", "names", "source"]:
            raise DataError("search_names.csv: header must be brand,model,generation,names,source")
        for cells in reader:
            if len(cells) != 5 or not all(c.strip() for c in cells):
                raise DataError(f"search_names.csv: {','.join(cells)}: expected 5 filled columns")
            key = tuple(c.strip() for c in cells[:3])
            where = f"search_names.csv: {' '.join(key)}"
            if key not in by_key:
                raise DataError(f"{where} is not in the catalog")
            if key in done:
                raise DataError(f"{where} twice")
            check_text(cells[3], where)
            r = by_key[key]
            r["aliases"] = "|".join(filter(None, [r["aliases"], cells[3].strip()]))
            done.add(key)
    return len(done)


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    try:
        brands = load_brands()
        rows = load_rows(brands)
        spots = apply_sockets(rows)
        named = apply_search_names(rows)
    except DataError as e:
        print(f"error: {e}", file=sys.stderr)
        return 1

    used = {r["brand"] for r in rows}
    unused = sorted(set(brands) - used)
    if unused:
        print(f"note: brands without rows: {', '.join(unused)}")

    write_rust(brands, rows)
    print(f"{TARGET_RS}\n{len(brands)} brands, {len(rows)} generations, {spots} with the exact socket spot, "
          f"{named} with names of versions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
