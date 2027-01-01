"""The cars and adapters Caruspex has really been tried with.

    py -I tools/tested.py        check data/tested.json

data/tested.json has one entry per car and interface. A car only gets in with
a report: the issue where its owner wrote what Caruspex itself did on it. What
another program read on the car does not count, and neither does a simulated
control unit. What did not work is listed too.

    car        make, model, year, engine as in the report (no VIN, no plate)
    interface  kkl, enet or adapter (then only the adapter is shown)
    adapter    what the report calls it
    version    the version that was tried; `commit` for a build between two versions
    date       day of the last run on the car
    works      what worked, open: what did not; each is [phrase, unit, unit ...]
    ways       for the page "Functions", where the words above do not say it:
               [way, function, address, address ...], without an address when
               the way has none. Not shown in the table
    issues     the reports
    log        true when the report shows the log or the output of the run
    note       for us, in English, not shown

The words are in tools/readme_blocks.json ("tested_words"), one set per
language. tools/readme_languages.py puts the table into the READMEs and
docs/site/build.py onto the website.
"""

from __future__ import annotations

import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FILE = os.path.join(ROOT, "data", "tested.json")
REPO = "https://github.com/SenseiIssei/Caruspex"
UNITS = {"engine", "abs", "airbag", "cluster", "immobilizer", "climate", "comfort"}
WITH_UNITS = {"faults", "cleared", "answers", "not_found", "sometimes"}
WITH_VALUE = {"count": r"\d+", "fixed": r"\d+\.\d+\.\d+"}
WORKS = {"faults", "cleared", "answers", "count", "groups", "battery", "obd", "obd_no_vin"}
OPEN = {"not_found", "sometimes", "fixed", "single", "no_obd", "own_build"}
FIELDS = {"car", "interface", "adapter", "version", "commit", "date", "works", "ways", "open", "issues", "log", "note"}
# The keys of crates/caruspex-protocols/src/functions.rs; "kline" stands for
# both protocols there.
WAYS = {"obd", "uds", "tp20", "kline", "bmw", "j1939"}
FUNCTIONS = {"identify", "faults", "clear", "measure", "basic", "output"}


def problems_of(entry: dict) -> list[str]:
    """Everything that is wrong with one entry."""
    found = [f"unknown field '{key}'" for key in sorted(set(entry) - FIELDS)]
    for key, pattern in (
        ("car", r"[^|\n]+"),
        ("version", r"\d+\.\d+\.\d+"),
        ("date", r"\d{4}-\d\d-\d\d"),
        ("interface", r"kkl|enet|adapter"),
    ):
        if not re.fullmatch(pattern, str(entry.get(key, ""))):
            found.append(f"'{key}' is missing or malformed")
    if entry.get("interface") == "adapter" and not entry.get("adapter"):
        found.append("the adapter has no name")
    if not re.fullmatch(r"[0-9a-f]{8}", entry.get("commit", "0" * 8)):
        found.append("'commit' needs 8 hex digits")
    issues = entry.get("issues")
    if not issues or not all(type(n) is int for n in issues):
        found.append("a car needs the issue with the report")
    if type(entry.get("log")) is not bool:
        found.append("'log' must be true or false")
    # A VIN has 17 characters without I, O and Q, letters and digits mixed.
    if re.search(r"\b(?=\w*\d)(?=\w*[A-Z])[A-HJ-NPR-Z0-9]{17}\b", json.dumps(entry)):
        found.append("this looks like a VIN")
    if not entry.get("works"):
        found.append("nothing worked, so the car was not confirmed")
    for key, allowed in (("works", WORKS), ("open", OPEN)):
        for phrase, *rest in entry.get(key, []):
            if phrase not in allowed:
                found.append(f"'{phrase}' does not belong into '{key}'")
            elif phrase in WITH_UNITS:
                if not rest or not set(rest) <= UNITS:
                    found.append(f"'{phrase}' needs known control units")
            elif phrase in WITH_VALUE:
                if len(rest) != 1 or not re.fullmatch(WITH_VALUE[phrase], rest[0]):
                    found.append(f"'{phrase}' has the wrong value")
            elif rest:
                found.append(f"'{phrase}' takes no value")
    for done in entry.get("ways", []):
        way, function, *addresses = done if len(done) > 1 else ("", "")
        if way not in WAYS or function not in FUNCTIONS:
            found.append(f"'ways' does not know {done}")
        if not all(re.fullmatch(r"[0-9A-F]{2}", a) for a in addresses):
            found.append(f"'ways' needs addresses of two hex digits, not {addresses}")
    return found


def load() -> list[dict]:
    with open(FILE, encoding="utf-8") as f:
        entries = json.load(f)
    bad = [f"{e.get('car', '?')}: {p}" for e in entries for p in problems_of(e)]
    if entries != sorted(entries, key=lambda e: e.get("car", "")):
        bad.append("the cars are not in alphabetical order")
    if bad:
        raise SystemExit("data/tested.json: " + "; ".join(bad))
    return entries


def phrases(items: list[list[str]], words: dict, comma: str) -> str:
    def one(phrase: str, *rest: str) -> str:
        if phrase in WITH_UNITS:
            return words[phrase].replace("{u}", comma.join(words[u] for u in rest))
        return words[phrase].replace("{n}", rest[0]).replace("{v}", rest[0]) if rest else words[phrase]

    # A dot in front of each only where there is more than one.
    dot = "\u2022 " if len(items) > 1 else ""
    return "<br>".join(dot + one(*item) for item in items)


def table(words: dict) -> str:
    """The Markdown table in the language of `words`."""
    comma = words["comma"]
    rows = [
        [words[k] for k in ("car", "interface", "works", "open", "report")],
        ["---"] * 5,
    ]
    for e in load():
        name = words.get(e["interface"], "")
        version = e["version"]
        if "commit" in e:
            version += f" ([{e['commit']}]({REPO}/commit/{e['commit']}))"
        report = comma.join([version] + [f"[#{n}]({REPO}/issues/{n})" for n in e["issues"]])
        if e["log"]:
            report += comma + words["log"]
        rows.append(
            [
                e["car"],
                comma.join(part for part in (name, e.get("adapter", "")) if part),
                phrases(e["works"], words, comma),
                phrases(e["open"], words, comma),
                report,
            ]
        )
    rows.append([words["no_car"], words["stn"], words["stn_ok"], "", ""])
    rows.append(["", words["others"], "", words["untested"], ""])
    return "\n".join("| " + " | ".join(row) + " |" for row in rows)


def sentence(words: dict) -> str:
    """One sentence with the names of the cars, for the pages of the website."""
    cars = dict.fromkeys(e["car"].split(",")[0] for e in load())
    text = words["cars"].replace("{cars}", words["comma"].join(cars))
    return f"{text} [{words['list']}](interfaces.md#tested){text[-1]}"


if __name__ == "__main__":
    print(f"{len(load())} cars checked")
    sys.exit(0)
