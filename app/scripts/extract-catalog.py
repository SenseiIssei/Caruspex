# Extracts the vehicle catalog, the WMI table and the manufacturer fault code
# tables from the Rust sources into JSON for the browser preview
# (src/api/mock/data/catalog.json, dtc-brands.json and dtc-help.json). The real backend reads
# the same tables; the preview only needs a faithful copy. Sources:
# crates/caruspex-vehicles/src/generated/catalog.rs, crates/caruspex-vehicles/src/vin.rs
# with generated/wmi_cc_by_sa.rs, generated/dimensions.rs, generated/shapes.rs
# crates/caruspex-data/src/generated/dtc_brands.rs and src/dtc/help.rs.
#
# Run from anywhere:  py -I app/scripts/extract-catalog.py
# Re-run it whenever tools/gen_vehicles.py, tools/gen_shapes.py, tools/gen_dtc.py or vin.rs change.
import ast
import base64
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
VEHICLES = ROOT / "crates" / "caruspex-vehicles" / "src"
DTC_HELP = ROOT / "crates" / "caruspex-data" / "src" / "dtc" / "help.rs"
DTC_PART = ROOT / "crates" / "caruspex-data" / "src" / "dtc" / "part.rs"
DTC_LOCATION = ROOT / "crates" / "caruspex-data" / "src" / "dtc_location.rs"
DTC_BRANDS = ROOT / "crates" / "caruspex-data" / "src" / "generated" / "dtc_brands.rs"
OUT = HERE.parent / "src" / "api" / "mock" / "data"

# Enum orders of catalog.rs, vin.rs, severity.rs and dtc/mod.rs.
BODY = ["Hatchback", "Sedan", "Estate", "Suv", "Van", "Coupe", "Convertible", "Pickup", "Mpv", "Microcar", "Roadster", "Motorcycle",
        "Truck"]
CONNECTOR = ["None", "Obd2", "Vag2x2", "Bmw20", "Mb38", "Other", "Moto", "J1939"]
LOCATION = ["Unknown", "UnderDashLeft", "UnderSteeringColumn", "FootwellCover", "FuseBox", "CentreConsole",
            "BehindAshtray", "PassengerSide", "EngineBay", "RearConsole", "UnderSeat"]
SPOT = ["Unknown", "DashLeftOfColumn", "DashRightOfColumn", "AbovePedals", "BelowColumn", "FootwellLeft",
        "FuseBoxLower", "ConsoleFront", "ConsoleSide", "Passenger", "RearConsole", "EngineBay", "UnderSeat"]
BUS = ["KLine", "Can", "Pwm", "Vpw", "Mixed"]
POWERTRAIN = {"PT_PETROL": 1, "PT_DIESEL": 2, "PT_HYBRID": 4, "PT_PLUG_IN": 8, "PT_ELECTRIC": 16, "PT_GAS": 32}
YEAR_RULE = {"STD": 0, "UNK": 1, "NO_YEAR": 2}
CODE_RULE = {"NO_CODE": 0, "VAG": 1, "MB": 2, "POR": 3, "TESLA": 4, "JLR": 5}
SEVERITY = ["Info", "Low", "Medium", "High", "Critical"]
SYSTEM = ["Unknown", "FuelAir", "AirIntake", "Throttle", "Ignition", "ValveTiming", "Injection", "Turbo", "Cooling",
          "Lubrication", "Exhaust", "Egr", "Evap", "DieselAftertreatment", "Charging", "EngineControl",
          "Transmission", "Hybrid", "Network", "Brakes", "Steering", "Chassis", "Airbag", "Body", "Immobilizer",
          "Climate"]

STR = r'"((?:[^"\\]|\\.)*)"'


def unescape(s):
    return s.encode("utf-8").decode("unicode_escape").encode("latin-1").decode("utf-8") if "\\" in s else s


def catalog():
    text = (VEHICLES / "generated" / "catalog.rs").read_text(encoding="utf-8")
    brand_re = re.compile(r"^\s*BrandInfo \{ name: " + STR + r", country: Text::new\(" + STR + r", " + STR
                          + r"\), group: " + STR + r" \},\s*$")
    gen_re = re.compile(
        r"^\s*VehicleGeneration \{ brand: " + STR + r", model: " + STR + r", generation: " + STR
        + r", year_from: (\d+), year_to: (\d+), body: B::(\w+), powertrains: ([\w |]+), connector: C::(\w+), "
        r"late_connector: C::(\w+), connector_change: (\d+), assumed_until: (\d+), bus: K::(\w+), protocol_order: " + STR
        + r", location: L::(\w+), spot: S::(\w+), spot_cover: (true|false), note: Text::new\(" + STR + r", " + STR + r"\), vin_model_codes: " + STR
        + r", aliases: " + STR + r", us_market: (true|false), sold_elsewhere: (true|false) \},\s*$")
    brands, gens = [], []
    for line in text.splitlines():
        m = gen_re.match(line)
        if m:
            g = m.groups()
            pt = 0
            for flag in g[6].split("|"):
                pt |= POWERTRAIN[flag.strip()]
            # The exact spot with its cover, an assumed socket and cars sold
            # elsewhere go last, so the older indices stay.
            assumed, elsewhere = int(g[10]), g[21] == "true"
            g = g[:10] + g[11:21]
            spot, cover = SPOT.index(g[13]), g[14] == "true"
            g = g[:13] + g[15:]
            gens.append([unescape(g[0]), unescape(g[1]), unescape(g[2]), int(g[3]), int(g[4]), BODY.index(g[5]), pt,
                         CONNECTOR.index(g[7]), CONNECTOR.index(g[8]), int(g[9]), BUS.index(g[10]), g[11],
                         LOCATION.index(g[12]), unescape(g[13]), unescape(g[14]), unescape(g[15]), unescape(g[16]),
                         g[17] == "true", spot, cover, assumed, elsewhere])
            continue
        m = brand_re.match(line)
        if m:
            brands.append([unescape(x) for x in m.groups()])
    rows = (text.count("BrandInfo { name:"), text.count("VehicleGeneration { brand:"))
    if not gens or rows != (len(brands), len(gens)):
        sys.exit(f"catalog parse mismatch: {len(brands)} brands, {len(gens)} generations, the table has {rows}")
    return brands, gens


def vin_tables():
    text = (VEHICLES / "vin.rs").read_text(encoding="utf-8")
    texts = {}
    for m in re.finditer(r"^const (\w+): Text = Text::new\(" + STR + r", " + STR + r"\);", text, re.M):
        texts[m.group(1)] = [m.group(2), m.group(3)]
    wmi_re = re.compile(r"^\s*w\(" + STR + r", " + STR + r", " + STR + r", (\w+), (\w+), (\w+)\),")
    country_re = re.compile(r"^\s*cr\('(.)', '(.)', '(.)', " + STR + r", " + STR + r"\),")
    wmi, countries = [], []
    # The codes after the Wikibooks list (CC BY-SA, data/wmi) are included by
    # vin.rs from a generated file; the browser preview needs both parts.
    extra = (VEHICLES / "generated" / "wmi_cc_by_sa.rs").read_text(encoding="utf-8")
    for line in text.splitlines() + extra.splitlines():
        m = wmi_re.match(line)
        if m:
            g = m.groups()
            country = texts[g[5]] if g[5] != "NO_COUNTRY" else None
            wmi.append([g[0], g[1], g[2], YEAR_RULE[g[3]], CODE_RULE[g[4]], country])
            continue
        m = country_re.match(line)
        if m:
            countries.append(list(m.groups()))
    if len(wmi) < 300 or len(countries) < 70:
        sys.exit(f"vin parse looks short: {len(wmi)} WMI entries, {len(countries)} ranges")
    return wmi, countries


def brand_dtcs():
    text = (DTC_BRANDS).read_text(encoding="utf-8")
    rec_re = re.compile(r"^\s*([ru])\(" + STR + r", " + STR + r", " + STR + r", Severity::(\w+), DtcSystem::(\w+), (\w+), (true|false)\),")
    # Composed records keep their phrase references (the indices of
    # dtc_phrases.rs, which gen_dtc.py also writes into data/dtc.json), so the
    # preview puts them together in the active language like Rust does.
    comp_re = re.compile(r"^\s*(throttle\()?q\(" + STR + r", (\d+), " + STR + r", (\d+|NO_PHRASE), (true|false), (true|false), "
                         r"Severity::(\w+), DtcSystem::(\w+), (\w+)\)\)?,")
    fam_re = re.compile(r"^\s*Family \{ key: " + STR + r", label: Text::new\(" + STR + r", " + STR + r"\), brands: " + STR
                        + r", records: (\w+|&\[\]), variants: (\w+|&\[\]), scopes: (\w+|&\[\]) \},")
    # Notes for codes whose meaning depends on the model line (tools/dtc/variants.csv).
    var_re = re.compile(r"^\s*Variant \{ code: " + STR + r", note: Text::new\(" + STR + r", " + STR + r"\) \},")
    # Runs of codes whose sources name only some cars (tools/dtc/scopes.csv).
    scope_re = re.compile(r"^\s*Scope \{ first: " + STR + r", last: " + STR + r", cars: " + STR + r" \},")
    variants, current_var = {}, None
    scopes, current_scope = {}, None
    tables, current = {}, None
    families = []
    for line in text.splitlines():
        m = re.match(r"^static (\w+): &\[Variant\] = &\[", line)
        if m:
            current, current_var = None, m.group(1)
            variants[current_var] = {}
            continue
        m = re.match(r"^static (\w+): &\[Scope\] = &\[", line)
        if m:
            current, current_scope = None, m.group(1)
            scopes[current_scope] = []
            continue
        m = scope_re.match(line)
        if m and current_scope:
            scopes[current_scope].append([unescape(x) for x in m.groups()])
            continue
        m = var_re.match(line)
        if m and current_var:
            variants[current_var][m.group(1)] = [unescape(m.group(2)), unescape(m.group(3))]
            continue
        m = re.match(r"^static (\w+): &\[Record\] = &\[", line)
        if m:
            current_var = current_scope = None
            current = m.group(1)
            tables[current] = []
            continue
        if line.startswith("pub(crate) static FAMILIES"):
            current = None
            continue
        m = rec_re.match(line)
        if m and current:
            unconfirmed, g = m.group(1) == "u", m.groups()[1:]
            detail = -1 if g[5] == "NO_DETAIL" else int(g[5])
            # [code, de, en, severity, system, detail, throttle], an eighth
            # element true when no source for the meaning was found
            tables[current].append([g[0], unescape(g[1]), unescape(g[2]), SEVERITY.index(g[3]), SYSTEM.index(g[4]), detail, g[6] == "true"]
                                   + ([True] if unconfirmed else []))
            continue
        m = comp_re.match(line)
        if m and current:
            throttle, g = bool(m.group(1)), m.groups()[1:]
            detail = -1 if g[8] == "NO_DETAIL" else int(g[8])
            how = -1 if g[3] == "NO_PHRASE" else int(g[3])
            # [code, "", "", severity, system, detail, throttle, single source, part, args, fault, lead]
            tables[current].append([g[0], "", "", SEVERITY.index(g[6]), SYSTEM.index(g[7]), detail, throttle, g[5] == "true",
                                    int(g[1]), unescape(g[2]), how, g[4] == "true"])
            continue
        m = fam_re.match(line)
        if m:
            g = m.groups()
            # [key, label de, label en, brands, records], a sixth element
            # {code: [note de, note en]} when the family has notes, a seventh
            # [[first code, last code, cars]] when it has model lines
            has_notes, has_scopes = g[5] != "&[]", g[6] != "&[]"
            families.append([g[0], unescape(g[1]), unescape(g[2]), g[3], tables.get(g[4], []) if g[4] != "&[]" else []]
                            + ([variants[g[5]] if has_notes else {}] if has_notes or has_scopes else [])
                            + ([scopes[g[6]]] if has_scopes else []))
    total = sum(len(f[4]) for f in families)
    header = re.search(r"(\d+) manufacturer-specific codes in (\d+) brand families", text)
    if len(re.findall(r"^\s*(?:throttle\()?[rqu]\(", text, re.M)) != total:
        sys.exit(f"dtc parse mismatch: read {total} records, the file has more")
    if not header or int(header.group(1)) != total or int(header.group(2)) != len(families):
        sys.exit(f"dtc parse mismatch: {total} codes in {len(families)} families")
    return families


def measured(gens):
    """The dimensions of generated/dimensions.rs (makers' data and Wikidata)
    by "brand|model|generation": [length, width, height, wheelbase, track,
    mass, item, doc]. By name, not by index: a new model changes no other line."""
    text = (VEHICLES / "generated" / "dimensions.rs").read_text(encoding="utf-8")
    row_re = re.compile(r"^\s*M \{ brand: " + STR + r", model: " + STR + r", generation: " + STR
                        + r", length: (\d+), width: (\d+), height: (\d+), wheelbase: (\d+), track: (\d+), mass: (\d+), item: "
                        + STR + r", doc: " + STR + r" \},\s*$")
    known = {(g[0], g[1], g[2]) for g in gens}
    out = {}
    for line in text.splitlines():
        m = row_re.match(line)
        if m:
            g = m.groups()
            key = (unescape(g[0]), unescape(g[1]), unescape(g[2]))
            if key not in known:
                sys.exit(f"dimensions: {key} is not in the catalog")
            out["|".join(key)] = [int(v) for v in g[3:9]] + [g[9], unescape(g[10])]
    if not out or text.count("M { brand:") != len(out):
        sys.exit(f"dimensions parse mismatch: {len(out)} rows")
    return out


def write_lines(path, tables):
    """JSON with one line per row, so two branches that add different models
    can be merged."""
    def dump(v):
        return json.dumps(v, ensure_ascii=False, separators=(",", ":"))
    parts = []
    for name, rows in tables.items():
        if isinstance(rows, dict):
            parts.append(f"{dump(name)}:{{\n" + ",\n".join(f"{dump(k)}:{dump(v)}" for k, v in rows.items()) + "\n}")
        else:
            parts.append(f"{dump(name)}:[\n" + ",\n".join(dump(r) for r in rows) + "\n]")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("{\n" + ",\n".join(parts) + "\n}\n")


def shapes(gens):
    """The body shapes of generated/shapes.rs: how a field is read, and the
    packed rows of each generation (without their number) as base64, by
    "brand|model|generation" like the dimensions."""
    text = (VEHICLES / "generated" / "shapes.rs").read_text(encoding="utf-8")
    fields = []
    for name, low, step, words in re.findall(
            r'^    \("([\w.]+)", Kind::(?:Number \{ low: (\S+), step: (\S+) \}|Word\(&(\[.*\])\))\),$', text, re.M):
        fields.append([name, ast.literal_eval(words)] if words else [name, float(low), float(step)])
    data = text[text.index("pub(crate) static DATA"):]
    entries = re.findall(r"^    ([\d, ]+), // ", data, re.M)
    if len(entries) != len(gens) or not fields:
        sys.exit(f"shapes parse mismatch: {len(entries)} entries, {len(fields)} fields")
    rows = {}
    for g, entry in zip(gens, entries):
        numbers = [int(n) for n in entry.split(",")]
        if numbers[0]:
            rows["|".join(g[:3])] = base64.b64encode(bytes(numbers[1:])).decode("ascii")
    return fields, rows


def fault_help():
    """What a fault can come from by its kind (dtc/help.rs): the words of a
    description that give the kind, and the causes and checks of each."""
    text = DTC_HELP.read_text(encoding="utf-8")
    texts = {name: [unescape(de), unescape(en)] for name, de, en in re.findall(
        r"const (\w+): Text = Text::new\(\s*" + STR + r",\s*" + STR + r",?\s*\);", text)}
    words = text[text.index("static WORDS"):text.index("pub fn kind_of_text")]
    words = [[kind, re.findall(STR, found)] for kind, found in re.findall(
        r"\(\s*FaultKind::(\w+),\s*&\[(.*?)\],?\s*\)", words, re.S)]
    body = text[text.index("fn lines("):text.index("pub fn help_for(")]
    kinds = {}
    for kind, causes, checks in re.findall(
            r"FaultKind::(\w+) => \{?\s*\(\s*&\[([\w,\s]*)\],\s*&\[([\w,\s]*)\],?\s*\)", body):
        kinds[kind] = [[texts[n] for n in re.findall(r"\w+", names)] for names in (causes, checks)]
    declared = re.search(r"pub enum FaultKind \{(.*?)\n\}", text, re.S).group(1)
    declared = re.findall(r"^    (\w+),", declared, re.M)
    if sorted(kinds) != sorted(declared) or not words:
        sys.exit(f"fault help parse mismatch: {sorted(set(declared) ^ set(kinds))}")
    return {"words": words, "kinds": kinds, "seat": texts["SEAT"], "handsOff": texts["HANDS_OFF"], "parts": fault_parts()}


def fault_parts():
    """The parts a fault can speak of (dtc/part.rs): id, zone, names, words."""
    zones = re.search(r"pub enum CarZone \{(.*?)\n\}", DTC_LOCATION.read_text(encoding="utf-8"), re.S).group(1)
    zones = re.findall(r"^    (\w+)(?: = \d+)?,", zones, re.M)
    text = DTC_PART.read_text(encoding="utf-8")
    rows = [[id_, zones.index(zone), unescape(de), unescape(en), re.findall(STR, words), re.findall(STR, weak)]
            for id_, zone, de, en, words, weak in re.findall(
                r'part\("(\w+)", CarZone::(\w+), Text::new\(' + STR + ", " + STR + r"\), &\[(.*?)\], &\[(.*?)\]\),", text)]
    if len(rows) != text.count("Text::new("):
        sys.exit(f"fault part parse mismatch: {len(rows)}")
    return rows


def main():
    brands, gens = catalog()
    wmi, countries = vin_tables()
    dims = measured(gens)
    OUT.mkdir(parents=True, exist_ok=True)
    fields, rows = shapes(gens)
    write_lines(OUT / "catalog.json",
                {"brands": brands, "generations": gens, "wmi": wmi, "countries": countries, "measured": dims,
                 "shapeFields": fields, "shapes": rows})
    families = brand_dtcs()
    with open(OUT / "dtc-brands.json", "w", encoding="utf-8", newline="\n") as f:
        json.dump({"families": families}, f, ensure_ascii=False, separators=(",", ":"))
    with open(OUT / "dtc-help.json", "w", encoding="utf-8", newline="\n") as f:
        json.dump(fault_help(), f, ensure_ascii=False, separators=(",", ":"))
    print(f"{len(brands)} brands, {len(gens)} generations, {len(wmi)} WMI entries, {len(countries)} country ranges, "
          f"{sum(len(x[4]) for x in families)} brand codes in {len(families)} families")


if __name__ == "__main__":
    main()
