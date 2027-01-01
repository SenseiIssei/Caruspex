"""Fault numbers of BMW control units, composed from phrases.

Newer BMW, Mini and Rolls-Royce control units answer the fault memory request
with a number of their own in the three bytes, shown as six hex digits
("480A10"), not with a P, C, B or U code. The numbers here come from BMW's
service bulletins in the NHTSA data set (see brand_ext.py), read one by one.
Only the fact is taken: which number BMW names and what it stands for. The
wording is Caruspex's own.

They do not apply to the older cars on the K-line (E series), whose units use
shorter numbers of their own (crates/caruspex-data/src/bmw_kline.rs).

bmw_numbers.csv, separated by ';', lines starting with '#' are comments:

    number;unit;part;args;fault;form;severity;system;detail;tier;source

    number    six hex digits, unique: no bulletin gives one number two meanings,
              so the number alone finds the row
    unit      the control unit the bulletin names, empty where it names none;
              only for checking, the app shows the unit it read the number from
    the rest  as in brand_codes.csv; 'confirmed' means two bulletins with their
              own number from different months (the same text for BMW and for
              Mini counts once), source holds NHTSA ids
"""

from __future__ import annotations

import csv
import io
import os
import re

from .brand_ext import _ARG
from .extended import Ext, placeholders
from .model import SEVERITIES, SYSTEMS
from .phrases import FAULTS, PARTS

HERE = os.path.dirname(os.path.abspath(__file__))
CSV_PATH = os.path.join(HERE, "bmw_numbers.csv")

SOURCES = [
    "Source: BMW's service bulletins in NHTSA's public data set (US government data, public domain),",
    "https://static.nhtsa.gov/odi/ffdd/tsbs/TSBS_RECEIVED_2025-2026.zip, retrieved 2026-11-21. Only number and meaning are taken,",
    "as facts; the texts are Caruspex's own words from the phrase table. Not tested on a car.",
]


def _load() -> dict[str, Ext]:
    out: dict[str, Ext] = {}
    with io.open(CSV_PATH, encoding="utf-8", newline="") as f:
        rows = [line for line in f if line.strip() and not line.startswith("#")]
    for row in csv.reader(rows, delimiter=";"):
        assert len(row) == 11, f"bmw_numbers.csv: wrong number of fields in {row}"
        number, _unit, part, args, fault, form, sev, sys_, detail, tier, source = row
        where = f"bmw_numbers.csv {number}"
        assert re.match(r"^[0-9A-F]{6}$", number), f"{where}: not six hex digits"
        assert number not in out, f"{where}: listed twice"
        assert part in PARTS, f"{where}: part {part!r} missing in phrases.py"
        assert not fault or fault in FAULTS, f"{where}: fault {fault!r} missing in phrases.py"
        assert form in ("-", ":"), f"{where}: form must be '-' or ':'"
        assert form == "-" or fault, f"{where}: ':' needs a fault"
        assert sev in SEVERITIES, f"{where}: severity {sev}"
        assert sys_ in SYSTEMS, f"{where}: system {sys_}"
        assert tier in ("confirmed", "single"), f"{where}: tier {tier}"
        refs = source.split(",")
        assert all(re.match(r"^\d{8}$", r) for r in refs) and len(set(refs)) == len(refs), f"{where}: {source}"
        assert len(refs) >= (2 if tier == "confirmed" else 1), f"{where}: a confirmed number needs two sources"
        values = args.split("|") if args else []
        assert all(_ARG.match(v) for v in values), f"{where}: bad args {args!r}"
        assert placeholders(part) == set(range(1, len(values) + 1)), \
            f"{where}: {part!r} does not take {len(values)} args"
        out[number] = Ext(part, args, fault, form == ":", tier == "single", sev, sys_, detail)
    assert list(out) == sorted(out), "bmw_numbers.csv: not sorted"
    return out


BMW_NUMBERS: dict[str, Ext] = _load()
