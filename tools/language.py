"""Translate one of the later languages (translations/<code>/language.json).

    py -I tools/language.py todo sv [count]    the next texts without a translation, as JSON
    py -I tools/language.py put sv answers.json    check answers and store them
    py -I tools/language.py check [sv]    how much is there, and what is wrong in it

`todo` prints {"key": {"en": ..., "de": ...}, ...}; the answer is {"key":
"translation", ...} with the same keys. A text that stands in several places
is asked once. Texts with plural forms say so; their answer is the list of
forms in the order zero, one, two, few, many, other, only those the language
has. Nothing wrong is stored: `put` names it and keeps the rest.
"""

from __future__ import annotations

import collections
import glob
import json
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "translations")
NEW = os.path.join(os.path.dirname(ROOT), "app", "src", "i18n")
# Placeholders, control units of formulas and the like have to survive.
HOLDERS = re.compile(r"%\d+|%n|\{\w*\}|\[[0-9A-F]{2,}\]|\b(?:val|car|spn)\{[^}]*\}")
LONG_DASH = re.compile("[\u2013\u2014]")


def read(path: str):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def sources() -> list[tuple[str, str, dict]]:
    """(file kind, id there, source entry) of every text, the interface first."""
    ui, core = ([(kind, e["id"], e) for path in sorted(glob.glob(os.path.join(ROOT, "source", f"{kind}_*.json")))
                 for e in read(path)] for kind in ("ui", "core"))
    out = ui
    for path in [os.path.join(NEW, "new-texts.json"), *sorted(glob.glob(os.path.join(NEW, "new-texts", "*.json")))]:
        out += [("new", f"{e['context']}|{e['de']}", e) for e in read(path)]
    return out + core


def file_of(code: str, kind: str) -> str:
    return os.path.join(ROOT, code, "new.json" if kind == "new" else f"{kind}_all.json")


def stored(code: str) -> dict[str, dict]:
    return {kind: read(p) if os.path.exists(p := file_of(code, kind)) else {} for kind in ("ui", "core", "new")}


def flat(text) -> str:
    return " ".join(text) if isinstance(text, list) else text


def grouped() -> dict[str, list[tuple[str, str, dict]]]:
    """The places of every text, by the key `todo` gives it."""
    groups: dict[tuple, list] = collections.OrderedDict()
    for kind, name, entry in sources():
        if not entry.get("en"):
            continue
        groups.setdefault((flat(entry["en"]), entry["de"], bool(entry.get("plural"))), []).append((kind, name, entry))
    return {f"{places[0][0]}:{places[0][1]}": places for places in groups.values()}


def wrong(entry: dict, text) -> str:
    if entry.get("plural"):
        if not isinstance(text, list) or not text or not all(isinstance(x, str) and x.strip() for x in text):
            return "needs a list of plural forms"
    elif not isinstance(text, str) or not text.strip():
        return "is empty"
    en, own = flat(entry["en"]), flat(text)
    if re.search(r"[\x00-\x08\x0b-\x1f]", own):
        return "has a control character"
    if LONG_DASH.search(own) and not LONG_DASH.search(en):
        return "has a long dash"
    forms = text if isinstance(text, list) else [text]
    need = collections.Counter(HOLDERS.findall(entry["en"][-1] if isinstance(entry["en"], list) else en))
    for form in forms:
        have = collections.Counter(HOLDERS.findall(form))
        # A plural form may say "one" instead of the number.
        if have != need and not (entry.get("plural") and have <= need):
            return f"placeholders {sorted(have.elements())} instead of {sorted(need.elements())}"
    if not entry.get("plural") and own.count("\n") != en.count("\n"):
        return "has other line breaks"
    return ""


def todo(code: str, count: int) -> None:
    have = stored(code)
    out = {}
    for key, places in grouped().items():
        if all(have[kind].get(name) for kind, name, _ in places):
            continue
        entry = places[0][2]
        out[key] = {"en": entry["en"], "de": entry["de"], **({"plural": True} if entry.get("plural") else {})}
        if len(out) == count:
            break
    print(json.dumps(out, ensure_ascii=False, indent=0))


def put(code: str, path: str) -> int:
    have, groups = stored(code), grouped()
    bad = 0
    answers = read(path)
    for key, text in answers.items():
        reason = "is no key" if key not in groups else wrong(groups[key][0][2], text)
        if reason:
            bad += 1
            print(f"{key}: {reason}")
            continue
        for kind, name, _ in groups[key]:
            have[kind][name] = text
    for kind, texts in have.items():
        with open(file_of(code, kind), "w", encoding="utf-8", newline="\n") as f:
            json.dump(texts, f, ensure_ascii=False, indent=0, sort_keys=True)
            f.write("\n")
    print(f"{code}: {len(answers) - bad} stored, {bad} refused")
    return 1 if bad else 0


def check(codes: list[str]) -> int:
    codes = codes or sorted(os.path.basename(os.path.dirname(p)) for p in glob.glob(os.path.join(ROOT, "*", "language.json")))
    all_texts = [s for s in sources() if s[2].get("en")]
    bad = 0
    for code in codes:
        have = stored(code)
        there, shown = 0, 0
        for kind, name, entry in all_texts:
            text = have[kind].get(name)
            if not text:
                continue
            there += 1
            shown += kind != "core"
            if reason := wrong(entry, text):
                bad += 1
                print(f"{code} {kind}:{name}: {reason}")
        interface = sum(kind != "core" for kind, _, _ in all_texts)
        print(f"{code}: {there} of {len(all_texts)} texts, {shown} of {interface} in the interface")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    match sys.argv[1:]:
        case ["todo", code]:
            todo(code, 250)
        case ["todo", code, count]:
            todo(code, int(count))
        case ["put", code, path]:
            sys.exit(put(code, path))
        case ["check", *codes]:
            sys.exit(check(codes))
        case _:
            sys.exit(__doc__)
