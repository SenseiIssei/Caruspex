"""Written-out codes without any source for their meaning (unconfirmed.csv)."""

from __future__ import annotations

import io
import os

from .brand_ext import BRAND_EXT
from .brands import FAMILIES

_HERE = os.path.dirname(os.path.abspath(__file__))


def _load() -> dict[str, set[str]]:
    families = {f.key: f for f in FAMILIES}
    out: dict[str, set[str]] = {}
    with io.open(os.path.join(_HERE, "unconfirmed.csv"), encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            key, code = line.split(";")
            assert key in families, f"unconfirmed.csv line {n}: unknown family {key}"
            assert code in families[key].table.codes, f"unconfirmed.csv line {n}: {key} {code} is not in brands.py"
            assert code not in BRAND_EXT.get(key, {}), f"unconfirmed.csv line {n}: {key} {code} has a source in brand_codes.csv"
            assert code not in out.setdefault(key, set()), f"unconfirmed.csv line {n}: {key} {code} twice"
            out[key].add(code)
    return out


UNCONFIRMED = _load()
