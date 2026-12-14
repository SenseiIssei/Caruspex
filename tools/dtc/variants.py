"""Notes for codes whose meaning depends on the model line (variants.csv)."""

from __future__ import annotations

import io
import os
import re

from .brand_ext import BRAND_EXT, GM_DOCS, SAAB_DOCS, TOYOTA_DOCS
from .brands import FAMILIES
from .model import _FORBIDDEN

_HERE = os.path.dirname(os.path.abspath(__file__))
_DOCS = GM_DOCS | SAAB_DOCS | TOYOTA_DOCS


def _load() -> dict[str, dict[str, tuple[str, str]]]:
    families = {f.key: f for f in FAMILIES}
    out: dict[str, dict[str, tuple[str, str]]] = {}
    with io.open(os.path.join(_HERE, "variants.csv"), encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            cells = line.split(";")
            assert len(cells) == 5, f"variants.csv line {n}: five fields separated by ';'"
            key, code, de, en, source = cells
            assert key in families, f"variants.csv line {n}: unknown family {key}"
            assert code in families[key].table.codes or code in BRAND_EXT.get(key, {}), \
                f"variants.csv line {n}: {key} {code} is in no table"
            assert code not in out.setdefault(key, {}), f"variants.csv line {n}: {key} {code} twice"
            assert de and en and not any(c in de + en for c in _FORBIDDEN), f"variants.csv line {n}: text"
            refs = source.split(",")
            assert len(refs) >= 2, f"variants.csv line {n}: a note needs the sources of both meanings"
            for ref in refs:
                assert re.match(r"^\d{5,8}$", ref) or (ref.startswith("GM-") and ref[3:] in _DOCS), \
                    f"variants.csv line {n}: unknown source {ref!r}"
            out[key][code] = (de, en)
    return out


VARIANTS = _load()
