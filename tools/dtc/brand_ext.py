"""Manufacturer codes from NHTSA bulletins and GM's OBD documents, composed from phrases.

brands.py writes the older manufacturer codes out in full. The codes here
come from the manufacturer communications (technical service bulletins)
that NHTSA publishes as a data set, and their texts are put together from
the shared phrases in phrases.py, like the long tail of the generic codes
(extended.py). Where the summary only names the code, the full bulletin on
NHTSA's server was read. GM also publishes the OBD documents it files for the
emission rules; they list its codes with their meaning. Only the fact is taken
from either: which code the maker names and what part and fault it stands for.
The wording is Caruspex's own. docs/code-sources.md lists every source that was
looked at, with its licence and why it is used or not.

In a bulletin a body, chassis or network code often carries a failure type byte
("B1560-13"). The app reads that byte from the car and shows it on its own, so a
row whose bulletins name such a byte leaves the fault empty and gives the part.

brand_codes.csv, separated by ';', lines starting with '#' are comments:

    family;code;part;args;fault;form;severity;system;detail;tier;source

    family    key of a family in brands.py
    part, args, fault, form, severity, system, detail
              as in extended.csv
    tier      'confirmed' when at least two bulletins with their own number,
              issued in different months, give the same meaning; 'single'
              when one bulletin does (the same text filed once per brand or
              model line or revised later counts once). All GM OBD documents
              together are one source: a code from there is confirmed only when
              a bulletin names the same meaning. The app says "Meaning from one
              source" next to a single code.
    source    up to four sources, comma separated, so a row can be checked
              again: the NHTSA id of a bulletin, or "GM-" and the number of the
              OBD document (GM_DOCS below)

A code that brands.py already lists for the family stays there; this table
may not repeat it.
"""

from __future__ import annotations

import csv
import io
import os
import re

from .brands import BY_KEY
from .extended import Ext, placeholders
from .model import SEVERITIES, SYSTEMS, is_manufacturer
from .phrases import FAULTS, PARTS

HERE = os.path.dirname(os.path.abspath(__file__))
CSV_PATH = os.path.join(HERE, "brand_codes.csv")

# Written into the head of the generated dtc_brands.rs.
SOURCES = [
    "Composed manufacturer codes (tools/dtc/brand_codes.csv): code numbers and meanings as facts,",
    "texts in Caruspex's own words from the phrase table. Sources: the manufacturer communications",
    "(technical service bulletins) in NHTSA's public data set, https://static.nhtsa.gov/odi/ffdd/tsbs/",
    "(TSBS_RECEIVED_1995-1999 to TSBS_RECEIVED_2025-2026, US government data, public domain) and the",
    "full bulletins it links to (https://static.nhtsa.gov/odi/tsbs/), retrieved 2026-11-21 and",
    "2026-12-10; GM's public OBD documents (https://gsi.ext.gm.com/gmspo/mode6/), retrieved",
    "2026-12-10. Only code and meaning are taken, as facts. The documents are for the US market;",
    "on cars for other markets a maker may use a code differently.",
    "Tier 'confirmed': two bulletins with their own number from different months give the meaning,",
    "or a bulletin and a GM OBD document do; tier 'single': one source does, shown with the note",
    "\"Meaning from one source\".",
    "Not used: GPL code lists, unlicensed lists, forums, paid code databases.",
]

# GM OBD documents a row may name, all read on 2026-12-10.
GM_DOCS = {
    "09OBDG01", "13OBDG06", "16OBDG02", "16OBDG03", "18OBDG04", "19OBDG02",
    "21OBDG03", "23OBDG06", "25OBDG03", "25OBDG04", "25OBDG07",
}

_ARG = re.compile(r"^[A-Z0-9]{1,3}$")


def _check_sources(where: str, fam: str, tier: str, refs: list[str]) -> None:
    """Up to four sources, and enough independent ones for a confirmed code."""
    assert 1 <= len(refs) <= 4 and len(set(refs)) == len(refs), f"{where}: sources {refs}"
    bulletins = [r for r in refs if re.match(r"^\d{5,8}$", r)]
    documents = [r for r in refs if r not in bulletins]
    for ref in documents:
        assert ref.startswith("GM-") and ref[3:] in GM_DOCS, f"{where}: unknown source {ref!r}"
        assert fam == "GM", f"{where}: a GM document for another maker"
    independent = len(bulletins) + (1 if documents else 0)
    assert tier == "single" or independent >= 2, f"{where}: a confirmed code needs two sources"


def _load() -> dict[str, dict[str, Ext]]:
    out: dict[str, dict[str, Ext]] = {}
    with io.open(CSV_PATH, encoding="utf-8", newline="") as f:
        rows = [line for line in f if line.strip() and not line.startswith("#")]
    for row in csv.reader(rows, delimiter=";"):
        assert len(row) == 11, f"brand_codes.csv: wrong number of fields in {row}"
        fam, code, part, args, fault, form, sev, sys_, detail, tier, source = row
        where = f"brand_codes.csv {fam} {code}"
        assert fam in BY_KEY, f"{where}: unknown family"
        assert re.match(r"^[PCBU][0-3][0-9A-F]{3}$", code), f"{where}: malformed code"
        assert is_manufacturer(code), f"{where}: not a manufacturer range"
        table = out.setdefault(fam, {})
        assert code not in table, f"{where}: listed twice"
        assert code not in BY_KEY[fam].table.codes, f"{where}: already written out in brands.py"
        assert part in PARTS, f"{where}: part {part!r} missing in phrases.py"
        assert not fault or fault in FAULTS, f"{where}: fault {fault!r} missing in phrases.py"
        assert form in ("-", ":"), f"{where}: form must be '-' or ':'"
        assert form == "-" or fault, f"{where}: ':' needs a fault"
        assert sev in SEVERITIES, f"{where}: severity {sev}"
        assert sys_ in SYSTEMS, f"{where}: system {sys_}"
        assert tier in ("confirmed", "single"), f"{where}: tier {tier}"
        _check_sources(where, fam, tier, source.split(","))
        values = args.split("|") if args else []
        assert all(_ARG.match(v) for v in values), f"{where}: bad args {args!r}"
        assert placeholders(part) == set(range(1, len(values) + 1)), \
            f"{where}: {part!r} does not take {len(values)} args"
        table[code] = Ext(part, args, fault, form == ":", tier == "single", sev, sys_, detail)
    return out


BRAND_EXT: dict[str, dict[str, Ext]] = _load()
