"""Model lines a meaning was read for (scopes.csv).

Some families have codes whose sources name only a few cars. The app then
says so behind the text: "documented for: Verona 2005". On another car of the
family the code may well mean the same; nobody has read it there.

scopes.csv, separated by ';':

    family;first;last;count;cars

    first, last  a run of codes of the family that name the same cars
    count        how many codes of the family lie in that run, without those
                 that have a note in variants.csv. A code added in between
                 later changes it, so nobody forgets to check its cars
    cars         model names as the sources write them, with the first and
                 the last model year; not translated
"""

from __future__ import annotations

import io
import os
import re

from .brand_ext import BRAND_EXT
from .brands import FAMILIES
from .variants import VARIANTS

_HERE = os.path.dirname(os.path.abspath(__file__))


def _load() -> dict[str, list[tuple[str, str, str]]]:
    codes = {f.key: sorted(set(f.table.codes) | set(BRAND_EXT.get(f.key, {}))) for f in FAMILIES}
    out: dict[str, list[tuple[str, str, str]]] = {}
    with io.open(os.path.join(_HERE, "scopes.csv"), encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            cells = line.split(";")
            assert len(cells) == 5, f"scopes.csv line {n}: five fields separated by ';'"
            key, first, last, count, cars = cells
            assert key in codes, f"scopes.csv line {n}: unknown family {key}"
            assert first in codes[key] and last in codes[key], f"scopes.csv line {n}: {first} or {last} is in no table"
            run = [c for c in codes[key] if first <= c <= last and c not in VARIANTS.get(key, {})]
            assert len(run) == int(count), f"scopes.csv line {n}: {len(run)} codes in the run, not {count}"
            assert re.match(r"^[A-Za-z0-9 ,/-]+$", cars), f"scopes.csv line {n}: cars"
            runs = out.setdefault(key, [])
            assert not runs or runs[-1][1] < first, f"scopes.csv line {n}: not sorted, or runs overlap"
            runs.append((first, last, cars))
    return out


SCOPES = _load()
