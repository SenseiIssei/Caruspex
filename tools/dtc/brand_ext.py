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
              again: the NHTSA id of a bulletin, "GM-" and the number of the OBD
              document (GM_DOCS below), "VOLVO-" and the name of the one
              of Volvo (VOLVO_DOCS), or the number of a paper in a recall or
              an investigation of NHTSA ("RCRIT-14V235-2640", "PE22011-13888",
              which is INRD-PE22011-13888P.pdf there).
              All papers of one recall or investigation count as one source

A code that brands.py already lists for the family stays there; this table
may not repeat it. A few makers use numbers from the ranges SAE keeps for
itself (B3xxx at GM, for example); they are taken only where the generic tables
list no meaning.
"""

from __future__ import annotations

import csv
import io
import os
import re

from .brands import BY_KEY
from .extended import EXT, Ext, placeholders
from .generic import T as GENERIC
from .model import SEVERITIES, SYSTEMS, is_manufacturer
from .phrases import FAULTS, PARTS

HERE = os.path.dirname(os.path.abspath(__file__))
CSV_PATH = os.path.join(HERE, "brand_codes.csv")

# Written into the head of the generated dtc_brands.rs.
SOURCES = [
    "Composed manufacturer codes (tools/dtc/brand_codes.csv): code numbers and meanings as facts,",
    "texts in Caruspex's own words from the phrase table. Sources: the manufacturer communications",
    "(technical service bulletins) in NHTSA's public data set, https://static.nhtsa.gov/odi/ffdd/tsbs/TSBS_RECEIVED_2025-2026.zip",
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

# GM OBD documents a row may name, all read on 2026-12-10. The name is GM's own
# document number; the 2002 and 2006 files have none there, so it is the year and
# the file name.
GM_DOCS = {
    "07GRP11BASECM", "07GRP11BASESCM", "07GRP11BASSGCM", "07GRP16PHTEHPS", "07GRP16PHTESCM",
    "07GRP16PHTHCM", "07GRP16PHTSGCM", "08GRP08AEBCM", "08GRP08AESCM", "08GRP08ASGCM",
    "08GRP11HYBRIDBPCM", "08GRP11HYBRIDEBCM", "08GRP11HYBRIDMCPA", "08GRP11HYBRIDMCPB", "09OBDG01",
    "09OBDG13", "10OBDG10", "11OBDG01", "12OBDG01A", "12OBDG01B", "12OBDG05A", "12OBDG05B",
    "12OBDG06", "12OBDG07", "12OBDG08", "12OBDG09", "12OBDG1B", "12OBDGS1", "13OBDG05C",
    "13OBDG06", "14OBDG01", "15OBDG01", "15OBDG04", "15OBDG05", "15OBDG06", "15OBDG08B",
    "15OBDG09", "15OBDG10", "15OBDG12", "16OBDG01", "16OBDG02", "16OBDG03", "17OBDG01", "18OBDG01",
    "18OBDG02", "18OBDG03A", "18OBDG03B", "18OBDG04", "19OBDG01", "19OBDG02", "2000FILE18",
    "2000FILE8", "2001FILE4", "2001FILE7", "2002FILE2", "2002FILE3", "2002FILE4", "2002FILE5",
    "2002FILE6", "2002FILE7", "2002TRANS10", "2002TRANS11", "2002TRANS2", "2002TRANS4",
    "2002TRANS5", "2002TRANS6", "2002TRANS7", "2003FILE6", "2003FILE7", "2003FILE9", "2004FILE9",
    "2006FILE11EHPS", "2006FILE11ESCMBECM", "2006FILE11HCM", "2006FILE11PCM", "2006FILE11SGCM",
    "2006FILE13", "2006FILE15", "2006FILE17", "2006FILE3B", "2006FILE4", "2006FILE8", "2006FILE9",
    "2006FILEAVEOAT", "2006FILEAVEOMT", "2006TRANS13C", "2006TRANS14", "2006TRANS1A",
    "2006TRANS3B", "2006TRANS4B", "2006TRANS4T65E", "2006TRANS5A", "20OBDG03B", "20OBDG03C",
    "20OBDG03D", "20OBDG03E", "20OBDG04", "20OBDG06", "20OBDG07", "21OBDG03", "23OBDG03A",
    "23OBDG03B", "23OBDG03C", "23OBDG03D", "23OBDG04A", "23OBDG04B", "23OBDG06", "23OBDG07",
    "24OBDG03A", "24OBDG03B", "24OBDG03C", "24OBDG03D", "24OBDG04A", "24OBDG04B", "24OBDG06A",
    "24OBDG06B", "24OBDG06C", "24OBDG07", "25OBDG03", "25OBDG04", "25OBDG07", "97C57GYYE",
    "99T65FHDYE", "L5D23HDOBDL5D",
}

# Saab belonged to GM until 2010, so GM's server also has the documents of Saab's
# own engines. They describe Saab cars only, so their codes go to the Saab family
# and never to GM.
SAAB_DOCS = {
    "2006FILE18", "2006FILE3A", "2006FILE7", "2006TRANS18", "2006TRANS3A",
}

# GM also hosts the OBD documents of the Toyota built Chevrolet Prizm and Pontiac Vibe
# (Toyota engines and gearboxes, 1996 to 2003). Their codes go to the Toyota family.
TOYOTA_DOCS = {"Toyota_Prizm_Vibe"}

# Volvo publishes the same kind of document for its engines (Mode 06, model years 2005 to 2007,
# S40, V50, C30 and C70 with the B5254T), open to anyone at
# https://cdn.volvotechinfo.com/resources/mode06/MY05-07B5254T-S40V50C70C30.pdf
VOLVO_DOCS = {"MODE06-MY05-07-B5254T"}

# A paper of a recall (kind, campaign, number) or of an investigation at NHTSA.
_CASE = re.compile(r"^(?:RC[A-Z]+-|RMISC-)?(\d{2}V\d{3}|(?:PE|EA)\d{5})-\d{4,5}$")

# Codes of the throttle itself. The throttle page looks for them, like for those
# that brands.py marks.
THROTTLE = {("FORD", code) for code in ("P1120", "P1121", "P1124", "P1125")}

_ARG = re.compile(r"^[A-Z0-9]{1,3}$")


def _check_sources(where: str, fam: str, tier: str, refs: list[str]) -> None:
    """Up to four sources, and enough independent ones for a confirmed code."""
    assert 1 <= len(refs) <= 4 and len(set(refs)) == len(refs), f"{where}: sources {refs}"
    bulletins = [r for r in refs if re.match(r"^\d{5,8}$", r)]
    cases = {m[1] for r in refs if (m := _CASE.match(r))}
    documents = [r for r in refs if r not in bulletins and not _CASE.match(r)]
    for ref in documents:
        prefix, allowed = {
            "GM": ("GM-", GM_DOCS), "SAAB": ("GM-", SAAB_DOCS), "TOYOTA": ("GM-", TOYOTA_DOCS),
            "VOLVO": ("VOLVO-", VOLVO_DOCS),
        }.get(fam, ("GM-", set()))
        assert ref.startswith(prefix) and ref[len(prefix):] in allowed, f"{where}: unknown source {ref!r}"
    independent = len(bulletins) + len(cases) + (1 if documents else 0)
    assert tier == "single" or independent >= 2, f"{where}: a confirmed code needs two sources"


# Codes the generic tables know, but the maker's own bulletins use for something
# else. Only for texts read in the bulletin; the brand table is looked up first.
CONTRADICTED = {
    ("MASERATI", "P2A18"), ("MASERATI", "P2A19"),
}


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
        # Some makers use numbers that SAE keeps for itself. That is taken as the
        # maker writes it, but only where the standard tables give no meaning.
        assert is_manufacturer(code) or (code not in GENERIC.codes and code not in EXT) \
            or (fam, code) in CONTRADICTED, \
            f"{where}: the generic tables already give this code a meaning"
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
