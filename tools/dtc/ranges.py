"""Group meanings for codes that are in no table.

SAE J2012 splits every system into number ranges with a fixed topic. A code
we do not know still tells us roughly where the problem sits and how
serious that area tends to be. The first matching rule wins, so narrow
ranges come before wide ones. Bounds are the hex value of the four digits
after the letter (P0A80 -> 0x0A80).

In P1 every maker numbers as it likes. Counted over our known codes, a block
keeps the topic of SAE only where at least five makers have three or more
codes and two thirds of the codes of each of them fit: P17, P18 and P1A. Its
text says "probably". In every other block some maker uses the numbers for
something else, or too few makers are known, so it names no topic. The
runtime adds "manufacturer-specific" and the brand family to the text.
"""

from __future__ import annotations

from collections import Counter

from .model import SEVERITIES, SYSTEMS, check_text, is_manufacturer

# (letter, lo, hi, German, English, severity, system, detail)
RANGES: list[tuple] = []


def rule(letter, lo, hi, de, en, sev, sys, detail=""):
    assert sev in SEVERITIES and sys in SYSTEMS
    check_text("range", de)
    check_text("range", en)
    RANGES.append((letter, lo, hi, de, en, sev, sys, detail))


_POWERTRAIN_GROUPS = [
    (0x000, 0x0FF, "Kraftstoff-/Luftgemisch und Zusatzemission",
     "Fuel/air metering and auxiliary emission controls", "medium", "fuel"),
    (0x100, 0x1FF, "Kraftstoff- und Luftmessung", "Fuel and air metering", "medium", "fuel"),
    (0x200, 0x2FF, "Kraftstoff- und Luftmessung (Einspritzung)", "Fuel and air metering (injector circuit)",
     "medium", "injection"),
    (0x300, 0x3FF, "Zündanlage oder Verbrennungsaussetzer", "Ignition system or misfire", "high", "ignition"),
    (0x400, 0x4FF, "Zusatzemission (AGR, Sekundärluft, Tankentlüftung, Katalysator)",
     "Auxiliary emission controls (EGR, secondary air, EVAP, catalyst)", "medium", "egr"),
    (0x500, 0x5FF, "Geschwindigkeit, Leerlaufregelung, Zusatzeingänge",
     "Vehicle speed, idle control and auxiliary inputs", "low", "engine"),
    (0x600, 0x6FF, "Steuergerät und Ausgänge", "Control module and outputs", "medium", "engine"),
    (0x700, 0x9FF, "Getriebe", "Transmission", "medium", "transmission"),
    (0xA00, 0xFFF, "Hybrid- und Elektroantrieb", "Hybrid and electric propulsion", "high", "hybrid"),
]

for _lo, _hi, _de, _en, _sev, _sys in _POWERTRAIN_GROUPS:
    rule("P", _lo, _hi, _de, _en, _sev, _sys)

rule("P", 0x1700, 0x18FF, "Vermutlich Getriebe", "Probably the transmission", "medium", "transmission")
rule("P", 0x1A00, 0x1AFF, "Vermutlich Hybrid- und Elektroantrieb", "Probably hybrid and electric drive", "high",
     "hybrid")
rule("P", 0x1000, 0x1FFF, "Motor, Getriebe oder Elektroantrieb", "Engine, gearbox or electric drive",
     "medium", "unknown")

rule("P", 0x2000, 0x22FF, "Kraftstoff-/Luftgemisch und Abgasnachbehandlung",
     "Fuel/air metering and exhaust aftertreatment", "medium", "fuel")
rule("P", 0x2300, 0x23FF, "Zündanlage", "Ignition system", "high", "ignition")
rule("P", 0x2400, 0x24FF, "Zusatzemission und Partikelfilter", "Auxiliary emission controls and particulate filter",
     "medium", "egr")
rule("P", 0x2500, 0x25FF, "Zusatzeingänge und Bordnetz", "Auxiliary inputs and charging", "medium", "engine")
rule("P", 0x2600, 0x26FF, "Steuergerät und Ausgänge", "Control module and outputs", "medium", "engine")
rule("P", 0x2700, 0x27FF, "Getriebe", "Transmission", "medium", "transmission")
rule("P", 0x2800, 0x2FFF, "Antrieb und Abgasnachbehandlung", "Powertrain and exhaust aftertreatment",
     "medium", "engine")
rule("P", 0x3000, 0x33FF, "Motor, Getriebe oder Elektroantrieb", "Engine, gearbox or electric drive",
     "medium", "unknown")
rule("P", 0x3400, 0x34FF, "Zylinderabschaltung", "Cylinder deactivation", "medium", "timing", "cyl_deactivation")
rule("P", 0x3500, 0x3FFF, "Motor, Getriebe oder Elektroantrieb", "Engine, gearbox or electric drive",
     "medium", "unknown")

rule("C", 0x0000, 0x0FFF, "Fahrwerk: Bremsen, ABS, ESP, Lenkung", "Chassis: brakes, ABS, stability control, steering",
     "medium", "brakes")
rule("C", 0x1000, 0x2FFF, "Fahrwerk: Bremsen, ABS, ESP, Lenkung", "Chassis: brakes, ABS, stability control, steering",
     "medium", "chassis")
rule("C", 0x3000, 0x3FFF, "Fahrwerk: Bremsen, ABS, ESP, Lenkung", "Chassis: brakes, ABS, stability control, steering",
     "medium", "chassis")

rule("B", 0x0000, 0x00FF, "Rückhaltesysteme: Airbag und Gurtstraffer",
     "Restraint systems: airbags and seat belt pretensioners", "high", "airbag", "airbag")
# From B0100 on the makers do not agree: Toyota, Lexus, GM and Maserati use the first of these
# numbers for airbags, one list has cameras and sensor cleaning there (data/dtc/uncertain.md).
# B0125 and B0126 are cameras in bulletins of several makers.
for _lo, _hi in ((0x0100, 0x0124), (0x0127, 0x014F)):
    rule("B", _lo, _hi, "Bedeutung je nach Hersteller, kann das Airbagsystem betreffen",
         "Meaning depends on the maker, may concern the airbag system", "high", "airbag", "airbag")
rule("B", 0x0125, 0x0126, "Karosserie und Komfortelektronik", "Body and comfort electronics", "low", "body")
# The rest is mostly body and climate, but GM's airbag unit uses B059A.
rule("B", 0x0150, 0x0FFF, "Karosserie, Komfort und Rückhaltesysteme", "Body, comfort and restraint systems",
     "medium", "body")
rule("B", 0x1000, 0x2FFF, "Karosserie, Komfort und Rückhaltesysteme", "Body, comfort and restraint systems",
     "medium", "body")
rule("B", 0x3000, 0x3FFF, "Karosserie, Komfort und Rückhaltesysteme", "Body, comfort and restraint systems",
     "low", "body")

rule("U", 0x0000, 0x00FF, "Datenbus: Leitungen und Busfunktion", "Network: wiring and bus operation", "high",
     "network", "can_bus")
rule("U", 0x0100, 0x02FF, "Keine Verbindung zu einem Steuergerät", "Lost communication with a control module",
     "medium", "network", "lost_comm")
rule("U", 0x0300, 0x03FF, "Software oder Codierung eines Steuergeräts passt nicht",
     "Control module software or coding incompatibility", "medium", "network")
rule("U", 0x0400, 0x05FF, "Unplausible Daten von einem Steuergerät", "Invalid data received from a control module",
     "medium", "network", "invalid_data")
rule("U", 0x0600, 0x06FF, "Keine Verbindung zu einem Sensor oder Steller", "Lost communication with a sensor or actuator",
     "medium", "network", "lost_comm")
rule("U", 0x0700, 0x0FFF, "Datenbus und Vernetzung", "Network and vehicle communication", "medium", "network")
rule("U", 0x1000, 0x2FFF, "Datenbus und Vernetzung", "Network and vehicle communication", "medium", "network")
rule("U", 0x3000, 0x34FF, "Steuergerät: Versorgung, Masse, Aufwecken oder Freigabe",
     "Control module: power supply, ground, wake-up or authentication", "medium", "engine", "ecu_power")
rule("U", 0x3500, 0x3FFF, "Hochvoltsystem und Brennstoffzelle", "High voltage system and fuel cell", "high", "hybrid",
     "hybrid_system")


def fine_rules(known: dict[str, tuple[str, str]]) -> list[tuple]:
    """Rules for single blocks of sixteen codes (the fourth character),
    derived from the codes we know.

    SAE numbers related codes next to each other (P0130 to P013F are all
    oxygen sensor bank 1 sensor 1), so an unknown code most likely concerns
    the same system as its known neighbours. A block gets a rule when at
    least three of its codes are known and at least 70 % of them belong to
    one system; the severity is the median of those codes. Text and help
    stay the ones of the wider range, the system names the area.
    Only SAE ranges: what a maker puts into its own range is unknown.
    """
    blocks: dict[tuple[str, int], list[tuple[str, str]]] = {}
    for code, (sev, sys) in known.items():
        if is_manufacturer(code):
            continue
        number = int(code[1:], 16)
        blocks.setdefault((code[0], number & ~0xF), []).append((sev, sys))
    order = list(SEVERITIES)
    out = []
    for (letter, lo), recs in sorted(blocks.items()):
        if len(recs) < 3:
            continue
        systems = Counter(sys for _, sys in recs)
        sys, n = max(systems.items(), key=lambda kv: (kv[1], kv[0]))
        if n / len(recs) < 0.7:
            continue
        sevs = sorted(order.index(sev) for sev, s in recs if s == sys)
        sev = order[sevs[len(sevs) // 2]]
        wide = next(r for r in RANGES if r[0] == letter and r[1] <= lo <= r[2])
        out.append((letter, lo, lo + 0xF, wide[3], wide[4], sev, sys, wide[7]))
    return out
