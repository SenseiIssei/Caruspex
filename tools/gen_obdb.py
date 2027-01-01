"""Turns the OBDb signal sets into Caruspex PID packs.

OBDb (github.com/OBDb, CC BY-SA 4.0) keeps one repository per car model
("Toyota-Prius", "Hyundai-IONIQ-5") with the manufacturer values the car
answers: which control unit to ask (header, receive address), what to ask
(service 01, 21 or 22 with an identifier) and where each value sits in the
answer (bit index, length, byte order, sign, scaling), each command limited
to model years where needed.

    py -I tools/gen_obdb.py --fetch      download or refresh the signal sets into .cache/obdb/
    py -I tools/gen_obdb.py              convert the cache into data/obdb/
    py -I tools/gen_obdb.py --fixtures   convert the test fixtures only (offline, used by the CI)

The download needs network and a GitHub token for the API rate limit (GH_TOKEN,
GITHUB_TOKEN or `gh auth token`); a repository whose last push did not change
is not downloaded again. The cache (about 50 MB) is not committed, so the CI
cannot rebuild the packs; it only checks the conversion on the fixtures. To
refresh the packs: --fetch, then convert, run the tests, commit data/obdb/.
CARUSPEX_CACHE moves the cache from .cache/ to another folder (it gets an
obdb/ inside). The commit of every repository is recorded in the cache and
named in ATTRIBUTION.md.

Make fallback. OBDb keeps one repository per make too ("BYD", "Skoda"),
merged by OBDb from that make's model repositories, and its tools use it
for a model whose own signal sets are empty. Such a model may have recorded
answers of a real car in tests/test_cases/<year>/commands/. Those answers
show that the car answers a command and that its bytes decode, but the
meaning still comes from other models of the make, and merged sets of
large makes read the same identifier differently for different models.
So the fallback is used only for the models in FALLBACK, whose recorded
values were checked by hand for being consistent with each other and with
the car (the reason is written next to each), and only as far as the
answers confirm it: a command of the make set is taken when the model has
answers for it and the make set reads its bytes in one way only, a signal
of it when OBDb's test cases give its value and the port of OBDb's decoder
below gives the same value on every recorded answer. Everything else of
the make set stays out ("fallback unconfirmed", "fallback ambiguous").

Conversion. Every OBDb signal becomes a Torque equation over the data bytes
A, B, ... of the answer (A is the first byte after the echoed service and
identifier, which is where OBDb's bit index 0 is too). The bits are taken
exactly as OBDb's reference decoder does (.schemas/python/can/signals.py):
bit 0 is the top bit of A, blsb reverses the bytes of a value longer than 8
bits, sign is two's complement over the length, the value is
raw * mul / div + add. There are two differences.

OBDb clamps a value to [min, max]: an answer far beyond is shown as the
limit, a wheel speed of 255 km/h on a parked car or a battery current of
100 A where 140 A flow. Of the 864,242 values in OBDb's recorded answers of
December 2026, 7,866 lie outside the limits. Here a value that is a little
beyond is shown as it is, and one that is far beyond is no value
(far_beyond below).

OBDb's decoder takes 0 as the lower bound when a signal names none. Where
the signal's own formula goes below 0 (a signed field, a negative offset or
factor), that 0 is not the author's: a temperature of -10 C or a fuel trim
of -5 % would read 0. There the lower end of the formula is taken instead
(formula_min below), and the check uses the same bounds. Every converted
signal is checked against a port of that decoder on eight answers; the
conversion stops on the first difference. A signal that cannot be written
exactly is skipped and counted, never approximated:

    enumeration   the value is a text from a list (fmt.map)
    ascii         the value is text
    no value      OBDb shows no value on any answer (its range lies wholly on
                  a null bound)
    too long      more than 40 bits, or a byte beyond ZZ
    extended      extended addressing (eax) with 29-bit ids, or with a receive
                  address that does not fit the target
    session       the command needs a diagnostic session (din, dout), except
                  the extended session (din 03) of a Volkswagen group engine
                  at 7E0 or a Fiat engine at DA10: those commands are taken, their C line names the
                  session "03" and the app switches the engine into it only
                  while such a value is read (SESSION_MAKES below)
    k-line        the command is for ISO 9141 or 14230
    functional    asked at DB33, the 29-bit broadcast address, but answered by
                  one control unit (rax); OBDb has none at the moment
    inexact       the raw value times mul can pass 2**53, where the equation
                  (doubles) and OBDb (whole numbers) round apart, and the
                  check below found an answer on which they differ

No value. Many control units answer with a fixed pattern (all bits set, or
zero) when they have nothing to say: a tire sensor that has not reported yet,
a sensor the car does not have. OBDb writes that as a bound (nullmin,
nullmax): a value on it or beyond it is no value. An equation cannot say
that, so the bounds go into the data next to it and the app shows "no value"
there, never the number. They are written only where the field can reach them.

Extended addressing (eax): the control unit is named by a byte in front of
every frame. BMW, Mini, Rolls-Royce and the Toyota GR Supra ask at 6F1 with
the unit's address, the unit answers at 6xx with the tester's address F1 in
front. Toyota's unit 2A at 750 answers at 758 and repeats its own byte (the
mixed addressing of ISO 15765-2). OBDb names that byte (tst) for most of these
commands and leaves it out for some; its recorded answers show 2A there too
(750.758.2116 of the RAV4, model years 2014, 2015 and 2019).

Broadcast address. For MG and a few Fords OBDb asks at 7DF, the address
every control unit listens to, and names the one whose answer counts (rax,
7E8 to 7EF). The packs keep both, header 7DF and response 7ED for example:
the app asks the same way and takes the answer of that unit only. Asking the
unit at its own address (rax minus 8) would be a guess, no source shows that
it answers there.

    unproven      OBDb's scaling is refuted for a sister model and nothing shows
                  the right one for this car (CORRECTIONS)

Model years: each command may hold a year filter, and a repository may hold
signal sets for single years ("2017-2017.json"). The years a repository
covers (its generations.yaml and the years of its test cases) are cut into
ranges in which the same commands apply, and every range becomes a pack
"obdb-<repo>-<from>-<to>" (x = open). Of commands with the same address and
request that apply in the same year, the last one in the file wins, as in
OBDb. Three kinds of years are not taken over (repo_years): years before the
OBD-II socket, recorded answers filed under a year before the model existed,
and years to come.

Matching: the OBDb make and model are mapped to the brand and model of the
vehicle catalog (data/vehicles/): by name, by a search alias of the catalog,
or without trim words at the end, and through data/obdb_aliases.csv where
the names differ. The app offers the packs whose catalog brand, model and
years fit the detected car.

Output, all under CC BY-SA 4.0 and kept apart from the MIT code:
data/obdb/obdb-packs.z, read by crates/caruspex-record/src/obdb.rs, and
data/obdb/ATTRIBUTION.md. The cars share most of their commands (of some
110,000 commands only a tenth are different), so every command is stored once
and the cars point at them. The app keeps only the index in memory and
unpacks no more than the parts the chosen car needs. The file:

    "OBDB3\\n", the length of the index (32 bit, least significant byte
    first), the index, then the parts; offsets count from the end of the index.
    The index and every part are zlib streams of their own.

Lines of the index, tab separated:

    O <vehicles> <repositories> <signals> <skipped> <packs>     once, the totals
    B <offset> <length> <commands>                               one block of commands
    R <repo> <make> <model> <from-to,...> <brand|model;...> <flags>
      <offset> <length> <values of the car> <values per pack,...>  one car, its packs

<flags> is a number: bit 0 set when the car is electric or a hybrid, bit
1 + i set when OBDb has no recorded answer of a car (tests/test_cases) in
the model years of pack i.

A block is text, its commands numbered on through all blocks:

    C <request> <header> <response> [<session> [<target and tester>]]
    V <name> <ev short name> <equation> <min> <max> <unit> [<nullmin> <nullmax>]

The part of a car lists its commands in the order of OBDb's file, as numbers
of seven bits a byte, lowest first, the top bit set on all but the last:
twice the distance to the command after the one before (0, -1, 1, -2, ... as
0, 1, 2, 3, ...), plus 1 when two new pack masks follow. Bit i of the first
says whether the command is in the i-th pack of the car, bit i of the second
whether no car has confirmed it there: OBDb marks it "dbg", or "dbgfilter"
for all the years of the pack. The app says so next to the value.
"""

from __future__ import annotations

import collections
import concurrent.futures
import csv
import decimal
import fnmatch
import io
import json
import math
import os
import random
import re
import subprocess
import unicodedata
import sys
import urllib.parse
import urllib.request
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CACHE = os.path.join(os.environ.get("CARUSPEX_CACHE") or os.path.join(ROOT, ".cache"), "obdb")
DATA = os.path.join(ROOT, "data", "obdb")
TARGET = os.path.join(DATA, "obdb-packs.z")
ALIASES = os.path.join(ROOT, "data", "obdb_aliases.csv")
LEFT_OUT = os.path.join(DATA, "left-out.csv")
ATTRIBUTION = os.path.join(DATA, "ATTRIBUTION.md")
VEHICLES = os.path.join(ROOT, "data", "vehicles")

API = "https://api.github.com"
RAW = "https://raw.githubusercontent.com"
ORG = "OBDb"


# ---------------------------------------------------------------------------
# Download
# ---------------------------------------------------------------------------

def token() -> str:
    for name in ("GH_TOKEN", "GITHUB_TOKEN"):
        if os.environ.get(name):
            return os.environ[name]
    try:
        out = subprocess.run(["gh", "auth", "token"], capture_output=True, text=True, timeout=30)
        return out.stdout.strip() if out.returncode == 0 else ""
    except (OSError, subprocess.SubprocessError):
        return ""


def fetch(url: str, auth: str = "") -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "Caruspex OBDb import"})
    if auth and url.startswith(API):
        request.add_header("Authorization", f"Bearer {auth}")
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                return response.read()
        except urllib.error.HTTPError as e:
            if e.code == 404 or attempt == 3:
                raise
        except (urllib.error.URLError, TimeoutError):
            if attempt == 3:
                raise
    raise RuntimeError("unreachable")


def list_repos(auth: str) -> list[dict]:
    repos = []
    page = 1
    while True:
        batch = json.loads(fetch(f"{API}/orgs/{ORG}/repos?per_page=100&type=public&page={page}", auth))
        if not batch:
            break
        repos += [{"name": r["name"], "branch": r["default_branch"], "pushed_at": r["pushed_at"],
                   "archived": r.get("archived", False)} for r in batch]
        page += 1
    return sorted(repos, key=lambda r: r["name"].lower())


def is_vehicle_repo(name: str) -> bool:
    # Make-Model; the make repositories ("Toyota"), SAEJ1979 and the tools
    # have no model part.
    return bool(re.match(r"^[A-Za-z0-9]+(-[A-Za-z0-9.]+)+$", name)) and name not in ("vscode-obdb",)


def is_make_repo(name: str) -> bool:
    # "BYD", "Skoda", "Land-Rover": the merged make sets used as fallback.
    return (bool(re.match(r"^[A-Za-z]+$", name)) or name in MULTI_WORD_MAKES) and name != "SAEJ1979"


def safe_name(path: str) -> str:
    return re.sub(r"[^A-Za-z0-9._-]", "_", path)


def has_commands(folder: str, signalsets: list[str]) -> bool:
    for path in signalsets:
        data = json.load(io.open(os.path.join(folder, safe_name(path)), encoding="utf-8"))
        if data.get("commands"):
            return True
    return False


# Signals whose definition in OBDb is wrong, with the proof. "was" is OBDb's
# fmt at the time: when OBDb changes it the run stops, so that the entry is
# looked at again. "now" is the fmt to use instead, None leaves the signal out;
# "name", where given, replaces OBDb's name.
CORRECTIONS: dict[tuple[str, str], dict] = {
    # Battery current at 7E4, 22 490C. OBDb reads it as a signed number, but
    # the control unit counts from 8000 (no current). The 14 answers OBDb
    # recorded on I-PACEs of 2019, 2020, 2021 and 2023 show it: 8001, 8004,
    # 80F4, 8193, 88B6, ... are 0.025, 0.1, 6.1, 10 and 56 A that way; read as
    # signed numbers every one of them ends at the limit of -500 A, and 76DE
    # and 6FEA, -58 and -103 A, become 761 and 716 A. OVMS computes
    # (value - 0x8000) / 40 for the I-PACE (ipace_poll_becm.cpp, MIT, commit
    # 0d4f8b941f2a).
    ("Jaguar-I-PACE", "IPACE_HVB_CURR"): {
        "was": {"len": 16, "max": 1000, "min": -500, "div": 40, "sign": True, "unit": "amps"},
        "now": {"len": 16, "min": -819.2, "max": 819.175, "div": 40, "add": -819.2, "unit": "amps"},
    },
    # The same line stands in OBDb for six more models of Jaguar and Land
    # Rover. OBDb has no recorded answer of any of them, and lists the
    # identifier as not supported by the E-PACE of 2021, the F-PACE of 2017,
    # the Defenders of 2023, 2025 and 2026, the Evoque of 2025 and the Velars
    # of 2024 and 2026. So nothing shows which scaling is right there.
    ("Jaguar-E-PACE", "EPACE_HVB_CURR"): {
        "was": {"len": 16, "max": 1000, "min": -500, "div": 40, "sign": True, "unit": "amps"},
        "now": None,
    },
    ("Jaguar-F-PACE", "FPACE_HVB_CURR"): {
        "was": {"len": 16, "max": 819.175, "min": -500, "div": 40, "sign": True, "unit": "amps"},
        "now": None,
    },
    ("Land-Rover-Defender", "DEFENDER_HVB_CURR"): {
        "was": {"len": 16, "max": 819.175, "min": -500, "div": 40, "sign": True, "unit": "amps"},
        "now": None,
    },
    ("Land-Rover-Discovery", "DISCO_HVB_CURR"): {
        "was": {"len": 16, "max": 819.175, "min": -500, "div": 40, "sign": True, "unit": "amps"},
        "now": None,
    },
    ("Land-Rover-Range-Rover-Evoque", "EVOQUE_HVB_CURR"): {
        "was": {"len": 16, "max": 819.175, "min": -500, "div": 40, "sign": True, "unit": "amps"},
        "now": None,
    },
    ("Land-Rover-Range-Rover-Velar", "VELAR_HVB_CURR"): {
        "was": {"len": 16, "max": 819.175, "min": -500, "div": 40, "sign": True, "unit": "amps"},
        "now": None,
    },
    # OBDb puts the first battery module of the MG5 at 7EC, the charge control.
    # On the EHS, the MG3 and the MG4 OBDb itself has it at 7ED, the battery management, like all other modules of the MG5; OVMS
    # reads it there on the MG5 (vehicle_mg5.cpp). What 7EC answers to 22 B001
    # is the charge current, two bytes: 0802 would be shown as a cell voltage
    # of 2.03 V. The right one is in data/pids/mg-mg5.csv.
    ("MG-MG5", "MG5_HVBAT_CMU01_MINVOLT"): {
        "was": {"len": 16, "max": 10, "div": 2000, "add": 1, "unit": "volts"},
        "now": None,
    },
    ("MG-MG5", "MG5_HVBAT_CMU01_MAXVOLT"): {
        "was": {"bix": 16, "len": 16, "max": 10, "div": 2000, "add": 1, "unit": "volts"},
        "now": None,
    },
    ("MG-MG5", "MG5_HVBAT_CMU01_MINTEMP"): {
        "was": {"bix": 32, "len": 8, "max": 87.5, "div": 2, "add": -40, "unit": "celsius"},
        "now": None,
    },
    ("MG-MG5", "MG5_HVBAT_CMU01_MAXTEMP"): {
        "was": {"bix": 40, "len": 8, "max": 87.5, "div": 2, "add": -40, "unit": "celsius"},
        "now": None,
    },
}

# The vehicle speed of the air conditioning at 688, 21 13. OBDb divides the
# two bytes by 128 for the ASX and the Lancer, and not for these models. The
# answers OBDb recorded on a Montero Sport of 2016 and a Triton of 2018 give
# 1F87, 2EFF, 3A79 and 2BC2, 2F5D, 20FE there: 63, 94, 117, 88, 95 and 66 km/h
# divided by 128, and 250, the upper limit, for every one of them as written
# (OBDb's own test cases say 250). The other five have no recorded answer;
# they have the same unit at the same address with the same request, so they
# get the same scaling, which only a test on such a car can confirm
# (docs/coverage.md).
for _repo, _id in (("Mitsubishi-Montero-Sport", "MONTERO_AC_VSS"), ("Mitsubishi-Triton", "TRITON_AC_VSS"),
                   ("Mitsubishi-Eclipse-Cross", "ECLIPSE_CROSS_AC_VSS"),
                   ("Mitsubishi-Outlander", "OUTLANDER_AC_VSS"), ("Mitsubishi-Outlander-PHEV", "OPHEV_AC_VSS"),
                   ("Mitsubishi-Outlander-Sport", "OSPORT_AC_VSS"), ("Mitsubishi-RVR", "RVR_AC_VSS"),
                   ("Mitsubishi", "MITSUBISHI_CROSS_AC_VSS")):
    CORRECTIONS[(_repo, _id)] = {
        "was": {"bix": 24, "len": 16, "max": 250, "unit": "kilometersPerHour"},
        "now": {"bix": 24, "len": 16, "max": 250, "div": 128, "unit": "kilometersPerHour"},
    }

# Rear tires of the Kona Electric and the Niro EV at 7A0, 22 C00B. OBDb has
# rear left at bytes M and N and rear right at Q and R. OVMS (Kona and Niro
# EV, vehicle_kianiroev/src/kn_can_poll.cpp, MIT, commit 230e2de9956b) and
# evDash (e-Niro and Kona, src/CarKiaEniro.cpp, MIT, commit 0f4ca249ff10,
# marked as checked there) both read rear right at M and N and rear left at
# Q and R. Both name the first generation; OBDb has one layout for all years.
for _repo, _p, _null in (("Hyundai-Kona-Electric", "KONAEV", True), ("Kia-Niro-EV", "NIROEV", False)):
    for _kind, _fmt in (("TP", {"len": 8, "max": 51, "div": 5, "unit": "psi"}),
                        ("TT", {"len": 8, "max": 205, "min": -50, "add": -50, "unit": "celsius"})):
        if _kind == "TP" and _null:
            _fmt = {"len": 8, "max": 51, "div": 5, "nullmin": 0, "unit": "psi"}
        _left = 96 if _kind == "TP" else 104
        _right = _left + 32
        CORRECTIONS[(_repo, f"{_p}_{_kind}_RL")] = {"was": {"bix": _left, **_fmt}, "now": {"bix": _right, **_fmt}}
        CORRECTIONS[(_repo, f"{_p}_{_kind}_RR")] = {"was": {"bix": _right, **_fmt}, "now": {"bix": _left, **_fmt}}

# "Average voltage of cells" at 18DADBF1, 22 9006, value / 69632. On the
# answers OBDb recorded on an R5 of 2025 and a Scenic of 2023 that is 5.19 to
# 5.68 V, which no lithium cell has. Divided by 1024 the same answers are the
# voltage of the whole pack (0005DC00 is 375.0 V, as 22 9005 of the same R5
# says), and since December 2026 OBDb reads them so for the R5, the Scenic
# and the Spring. The other three have no recorded answer and still the old
# line; their pack voltage is in 22 9005.
for _repo, _p in (("Renault-Clio", "CLIO"), ("Renault-Captur", "CAPTUR"), ("Renault-Symbioz", "SYMBIOZ"),
                  ("Renault", "RENAULT")):
    CORRECTIONS[(_repo, f"{_p}_AVG_V_CELLS")] = {
        "was": {"len": 32, "max": 30840, "min": -30840, "div": 69632, "sign": True, "unit": "volts"},
        "now": None,
    }

# 22 B048 of the battery management of an MG is a state, not a set of flags:
# 1 idle, 3 ignition on, 6 charging, 7 charging on CCS, 8 about to sleep,
# 0A connected (OVMS, vehicle_mgev/src/mg_poll_bms.cpp, enum BmsStatus, MIT,
# commit 230e2de9956b; asked at 781 on the ZS EV and at 7E5 on the later
# ones). OBDb reads single bits of it as "charging": bit 0 is set when idle
# and when the ignition is on, and not while charging normally. The answers
# OBDb recorded show the states: 01, 02, 03, 06 on an EHS of 2024, 01, 03,
# 06, 07 at 781 on a ZS EV of 2020, where its test case says "is charging" 0
# at 01 and "DC fast charging" 1 at 01 and 03. On the MG3 and the HS the
# answer is two bytes of another kind; nothing there is changed.
for _repo, _id, _fmt in (
        ("MG-EHS", "EHS_HVBAT_CHARGING", {"bix": 7, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG-HS", "HS_IS_CHARGING", {"bix": 6, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG-HS", "HS_IS_DCFC", {"bix": 7, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG", "MG_IS_CHARGING", {"bix": 6, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG", "MG_IS_DCFC", {"bix": 7, "len": 1, "max": 1, "unit": "yesno"})):
    CORRECTIONS[(_repo, _id)] = {"was": _fmt, "now": None}
# The air conditioning (750) of the MG-ZS, 22 E013 and E01C. OBDb gives the
# raw number in C for the face vent and value / 100 - 40 for the cabin
# heater; for the HS, the ZS EV and the make it gives value / 10 - 30 and
# value / 10 - 40, as OVMS does (vehicle_mgev/src/mg_poll_atc.cpp, MIT,
# commit 230e2de9956b). The raw number would be 230 C for 20 C.
CORRECTIONS[("MG-ZS", "ZS_FL_FACE_OUTLET_T")] = CORRECTIONS[("MG", "MG_FL_FACE_OUTLET_T")] = {
    "was": {"len": 16, "max": 65535, "unit": "celsius"},
    "now": {"len": 16, "max": 6523.5, "min": -30, "div": 10, "add": -30, "unit": "celsius"},
}
CORRECTIONS[("MG-ZS", "ZS_PTC_T")] = {
    "was": {"len": 16, "max": 615, "min": -40, "div": 100, "add": -40, "unit": "celsius"},
    "now": {"len": 16, "max": 6513.5, "min": -40, "div": 10, "add": -40, "unit": "celsius"},
}

# Speed at the steering of the BYD Atto 3 (783, 22 FD07). OBDb multiplies by
# 11 / 16. The answers it recorded on a car of 2023 (commit 44fa8e9e9647),
# 03B4 and 024C, are 651.75 and 404.25 km/h that way, while 22 FD00 at 782
# gives 65.3 and 40.3 km/h (03B6, 024B). So the factor is 11 / 160.
CORRECTIONS[("BYD-Atto-3", "ATTO3_VSS_783")] = {
    "was": {"len": 16, "max": 45055, "mul": 11, "div": 16, "unit": "kilometersPerHour"},
    "now": {"len": 16, "max": 4505, "mul": 11, "div": 160, "unit": "kilometersPerHour"},
}
# Cell groups 11 to 13 of its battery (7E7, 22 01BC to 01D3). The same car
# answers for the groups 1 to 10 and refuses these, and OBDb has no answer of
# them from any year. Asking would only cost time.
for _group in (11, 12, 13):
    for _end in ("MIN", "MAX"):
        for _kind, _fmt in (
                ("V_CELL", {"len": 8, "max": 256, "add": 1, "unit": "scalar"}),
                ("V", {"len": 16, "blsb": True, "max": 65.53, "div": 1000, "unit": "volts"}),
                ("T_CELL", {"len": 8, "max": 256, "add": 1, "unit": "scalar"}),
                ("T", {"len": 8, "max": 215, "min": -40, "add": -40, "unit": "celsius"})):
            CORRECTIONS[("BYD-Atto-3", f"ATTO3_PACK{_group}_{_end}_{_kind}")] = {"was": _fmt, "now": None}

# Battery current of the Toyota bZ4X at 747, 22 1F9A. OBDb reads it without a
# sign there and with one at 7D2, the same identifier. It recorded FFFF, FFEE
# and FF3B at 747 on cars of 2023 and 2024: -0.1, -1.8 and -19.7 A, not 6553,
# 6551.8 and 6533.9 A.
CORRECTIONS[("Toyota-bZ4X", "BZ4X_HYBRID_BAT_CURRENT")] = {
    "was": {"bix": 32, "len": 16, "max": 6553, "div": 10, "unit": "amps"},
    "now": {"bix": 32, "len": 16, "max": 3276.7, "min": -3276.8, "div": 10, "sign": True, "unit": "amps"},
}

# The same value of the Toyota and Lexus hybrids, without a sign in these
# repositories. With one it stands in Lexus-NX, Lexus-NX-350h and
# Toyota-Mirai. OBDb recorded answers above 8000 (charging), all read as about
# 6500 A, for UX, Camry Hybrid, Corolla Hybrid, Prius, Prius Prime,
# RAV4 Hybrid and Venza. C-HR, Corolla, GR Corolla, Prius v and Tacoma have no
# recording, but the same unit, identifier and field.
for _repo, _id in (
        ("Lexus-UX", "UX"), ("Toyota-C-HR", "CHR"), ("Toyota-Camry-Hybrid", "CAMRYH"),
        ("Toyota-Corolla", "COROLLA"), ("Toyota-Corolla-Hybrid", "COROLLAHYBRID"),
        ("Toyota-GR-Corolla", "GRCOROLLA"), ("Toyota-Prius", "PRIUS"),
        ("Toyota-Prius-Prime", "PRIUSPRIME"), ("Toyota-Prius-v", "PRIUSV"),
        ("Toyota-RAV4-Hybrid", "RAV4HYBRID"), ("Toyota-Tacoma", "TACOMA"), ("Toyota-Venza", "VENZA")):
    CORRECTIONS[(_repo, f"{_id}_HYBRID_BAT_CURRENT")] = CORRECTIONS[("Toyota-bZ4X", "BZ4X_HYBRID_BAT_CURRENT")]

# Jeep Cherokee, steering angle. OBDb recorded 0000, 0055, 00FF, FE6D, FF00 and
# FFD5 among others: as written 0000 is -720 degrees and all from 3840 on is the
# limit of 720. It looks like a signed number, but no source says so.
CORRECTIONS[("Jeep-Cherokee", "CHEROKEE_STEER_ANGLE")] = {
    "was": {"len": 16, "max": 720, "min": -720, "div": 10, "add": -720, "unit": "degrees"},
    "now": None,
}
# Ram 2500, recordings of 2023. These cannot be: 0000 and 0001 as -40 and
# -39.9 bar, 3E00 as 7936 F, and three fields that start in the middle of a
# word (000D 0012 read as 0D00, 1C35 1C35 as 351C).
for _id, _fmt in (
    ("MAIN_CYL_P", {"len": 16, "max": 6513, "min": -40, "div": 10, "add": -40, "unit": "bars"}),
    ("FUEL_P", {"bix": 200, "len": 16, "max": 6553, "div": 10, "unit": "kilopascal"}),
    ("EXH_GAS_T_1_7E0", {"bix": 112, "len": 16, "max": 32767, "div": 2, "unit": "fahrenheit"}),
    ("EXH_GAS_T_2_7E0", {"bix": 288, "len": 16, "max": 32767, "div": 2, "unit": "fahrenheit"}),
    ("SOOT_LOAD", {"bix": 8, "len": 16, "max": 511, "div": 128, "unit": "gravity"}),
    ("BOOST_P_ESTIMATE", {"bix": 32, "len": 16, "max": 148, "div": 441, "unit": "psi"}),
):
    CORRECTIONS[("Ram-2500", f"RAM2500_{_id}")] = {"was": _fmt, "now": None}
# Only FFFF is recorded of these four, and as written it shows as the upper
# limit: it is no value. The bound lies half a step below it.
for _id, _fmt in (
    ("REGEN_CNT", {"bix": 152, "len": 16, "max": 65535, "unit": "scalar"}),
    ("CRANKCASE_P", {"bix": 96, "len": 16, "max": 37.21, "div": 1761, "unit": "psi"}),
    ("CHG_T", {"bix": 144, "len": 16, "max": 953, "mul": 10, "div": 711, "add": 32, "unit": "fahrenheit"}),
    ("CHG_P", {"bix": 160, "len": 16, "max": 296, "div": 221, "unit": "psi"}),
):
    _top, _null = (round(_raw * _fmt.get("mul", 1) / _fmt.get("div", 1) + _fmt.get("add", 0), 4)
                   for _raw in (65535.4, 65534.5))
    CORRECTIONS[("Ram-2500", f"RAM2500_{_id}")] = {"was": _fmt, "now": {**_fmt, "max": _top, "nullmax": _null}}
# The EX30 of 2024 answers 00146FA2 to the charge of the 12 V battery: 1.3 %.
CORRECTIONS[("Volvo-EX30", "VOLVO_12V_BAT_ST_CHG")] = {
    "was": {"len": 16, "max": 4294, "mul": 1024, "div": 15625, "unit": "percent"},
    "now": None,
}
# Cell flags of the Ariya at 18DADBF1, 22 9256: bit 176 is cell 80, 179 is
# cell 77, and OBDb names bit 177 "Cell 78" and leaves 178 out. In 22 927A of
# the same signal set the same bits are cells 80, 79, 78, 77 in order, so bit
# 177 is cell 79. The flag of cell 78 stays missing, as in OBDb.
CORRECTIONS[("Nissan-ARIYA", "ARIYA_CELL_NUMBER_78")] = {
    "was": {"bix": 177, "len": 1, "max": 1, "unit": "scalar"},
    "now": {"bix": 177, "len": 1, "max": 1, "unit": "scalar"},
    "name": "Cell 79 flag",
}

# The identifiers 22 F4xx repeat the standard OBD values (service 01, PID
# xx) with their scaling: in OBDb F404 is the load in 1/255, F405 the coolant
# minus 40, F40C the engine speed in quarters, F410 the air mass in 1/100 g/s,
# on hundreds of models, as in the table of standard PIDs (Wikipedia, "OBD-II
# PIDs", CC BY-SA). A few signal sets write four of them otherwise; the
# request and OBDb's fmt name them, the fmt after it is the standard one.
# Other signal sets of OBDb already have the standard one for the first three.
STANDARD_DIDS: dict[tuple[str, str], dict] = {
    # PID 2C, commanded EGR: 100/255 * A %, not the raw byte (100 would
    # read 100 % instead of 39 %).
    ("22F42C", '{"len": 8, "max": 100, "unit": "percent"}'):
        {"len": 8, "max": 100, "mul": 100, "div": 255, "unit": "percent"},
    # PID 5E, engine fuel rate: litres per hour, not litres.
    ("22F45E", '{"len": 16, "max": 3276.75, "div": 20, "unit": "liters"}'):
        {"len": 16, "max": 3276.75, "div": 20, "unit": "litersPerHour"},
    # PID 23, fuel rail gauge pressure: 10 kPa per step. OBDb writes 100 per
    # step without a unit, which is the same pressure in hPa.
    ("22F423", '{"len": 16, "max": 6553500, "mul": 100, "unit": "unknown"}'):
        {"len": 16, "max": 655350, "mul": 10, "unit": "kilopascal"},
    # PID 0A, fuel pressure: 3 kPa per step, up to 765 kPa.
    ("22F40A", '{"len": 8, "max": 255, "unit": "kilopascal"}'):
        {"len": 8, "max": 765, "mul": 3, "unit": "kilopascal"},
}


def standard_did(request: str, fmt: dict):
    """The standard fmt for a 22 F4xx signal OBDb writes otherwise, or None."""
    return STANDARD_DIDS.get((request.upper(), json.dumps(fmt, sort_keys=False)))


# Fields of the control units of Peugeot, Citroen and DS (6A2, 6A6, 6A8, 6B4),
# which Opel, Fiat and Jeep use too. OBDb copied the same lines into all of
# these models, so they are named by header, request and fmt here and not one
# by one. Proof are the answers OBDb recorded on a 208 of 2021, on an e-208 of
# 2020 and 2022 and on a Mokka-e of 2023 (tests/test_cases), read at the
# commits 3413cc2, ae65106 and 9bcbb1a. No car was at hand.
_LITTLE = {"len": 16, "blsb": True}
_ODO32 = {"len": 32, "max": 4294967295, "unit": "kilometers"}
_ODO24 = {"len": 24, "max": 16777215, "unit": "kilometers"}
_FIELD_FIXES: list[tuple[str, str, dict, dict | None, dict]] = [
    # The particulate filter (6A8) sends the high byte first like every other
    # unit. OBDb reads the low byte first there: 0DFC and 0E02 are 223.75 and
    # 224.1 km since the last regeneration, not 4032 and 33 km.
    ("6A8", "22D519", {**_LITTLE, "max": 4095, "div": 16, "unit": "kilometers"},
     {"len": 16, "max": 4096, "div": 16, "unit": "kilometers"}, {}),
    # 0B10, 0BA5: 177 and 186 km; the other way 257 and 2641 km.
    ("6A8", "22D525", {**_LITTLE, "max": 4095, "div": 16, "unit": "kilometers"},
     {"len": 16, "max": 4096, "div": 16, "unit": "kilometers"}, {}),
    # 0016: 2.1 %, not 550 %.
    ("6A8", "22D52F", {**_LITTLE, "max": 6399, "div": 10.24, "unit": "percent"},
     {"len": 16, "max": 6400, "div": 10.24, "unit": "percent"}, {}),
    # 493E: 300000 km to the exchange of the filter, not 255120.
    ("6A8", "22D530", {**_LITTLE, "max": 524272, "min": -524288, "mul": 16, "sign": True, "unit": "kilometers"},
     {"len": 16, "max": 524272, "min": -524288, "mul": 16, "sign": True, "unit": "kilometers"}, {}),
    # 04DF, 04FB, 180B: 1.2, 1.2 and 6 g/l; the other way 56, 63 and 11 g/l.
    ("6A8", "22D54A", {**_LITTLE, "max": 63.99, "div": 1024, "unit": "gramsPerLiter"},
     {"len": 16, "max": 64, "div": 1024, "unit": "gramsPerLiter"}, {}),
    # 0409 to 0678: 1033 to 1656, a charge pressure in mbar. The unit stays open.
    ("6A8", "22D556", {**_LITTLE, "max": 65535, "unit": "unknown"},
     {"len": 16, "max": 65535, "unit": "unknown"}, {}),
    # The same byte order in three more fields without a recorded answer.
    # Nothing shows which way is right there, so they are left out.
    ("6A8", "22D509", {**_LITTLE, "max": 327, "min": -327, "div": 100.0000022352, "sign": True, "unit": "percent"},
     None, {}),
    ("6A8", "22D545", {**_LITTLE, "max": 3276, "min": -3276, "div": 10, "sign": True, "unit": "scalar"}, None, {}),
    ("6A8", "22D54F", {**_LITTLE, "max": 327, "min": -327, "div": 100.0000022352, "sign": True, "unit": "percent"},
     None, {}),
    # The odometer. On the e-208 of 2020 the units 6A2, 6A6 and 6B4 say the
    # same: 01526D (three bytes), 0001526D and 0549B400 / 1024 are 86637 km.
    # Divided by 10 or by 1000 it is 8663.7 or 88716 km. The Mokka-e agrees.
    ("6A2", "22D49C", _ODO32, {**_ODO24, "nullmax": 16777215}, {}),
    ("6A2", "22D49C", _ODO24, {**_ODO24, "nullmax": 16777215}, {}),
    ("6A6", "22D49C", {"len": 32, "max": 429496729, "div": 10, "unit": "kilometers"},
     {**_ODO32, "nullmax": 4294967295}, {}),
    # FFFFFFFF, recorded at 6A6 of the e-208 of 2022, is no value.
    ("6A6", "22D49C", _ODO32, {**_ODO32, "nullmax": 4294967295}, {}),
    ("6A8", "22D49C", _ODO32, {**_ODO32, "nullmax": 4294967295}, {}),
    ("6B4", "22D49C", {"len": 32, "max": 4294967, "div": 1000, "unit": "kilometers"},
     {"len": 32, "max": 4194303, "div": 1024, "nullmax": 4194303, "unit": "kilometers"}, {}),
    ("6B4", "22D49C", {"len": 32, "max": 4194303, "div": 1024, "unit": "kilometers"},
     {"len": 32, "max": 4194303, "div": 1024, "nullmax": 4194303, "unit": "kilometers"}, {}),
    # Speed: 2A4B on the e-208 is 84.6 km/h by 128, and 1083 by 10.
    ("6A2", "22D402", {"len": 16, "max": 1000, "div": 10, "unit": "kilometersPerHour"},
     {"len": 16, "max": 511, "div": 128, "unit": "kilometersPerHour"}, {}),
    # Desired torque: FEFF and FF34 stand next to the actual torque FEFD and
    # FF39 (22 D8D0), which OBDb divides by 10.
    ("6A2", "22D880", {"len": 16, "max": 327, "min": -327, "div": 100, "sign": True, "unit": "newtonMeters"},
     {"len": 16, "max": 3276, "min": -3276, "div": 10, "sign": True, "unit": "newtonMeters"}, {}),
    # Temperatures below 0. OBDb reads 22 D496 with a sign at 6A8; without
    # one -5 C is 251 C in 22 D8EF.
    ("6A2", "22D496", {"len": 16, "max": 32767, "div": 2, "unit": "celsius"},
     {"len": 16, "max": 16383, "min": -16384, "div": 2, "sign": True, "unit": "celsius"}, {}),
    ("6A2", "22D8EF", {"len": 8, "max": 255, "unit": "celsius"},
     {"len": 8, "max": 127, "min": -128, "sign": True, "unit": "celsius"}, {}),
    # 0F12 to 0FE3 are 3.86 to 4.07 V: the lowest and the highest cell, not
    # "high voltage". 3881 is 14.47 V: the 12 V battery, no cell.
    ("6B4", "22D86F", {"len": 16, "max": 65535, "unit": "millivolts"},
     {"len": 16, "max": 65.53, "div": 1000, "unit": "volts"},
     {"name": "Lowest cell voltage", "suggestedMetric": "lowestCellVoltage"}),
    ("6B4", "22D870", {"len": 16, "max": 65535, "unit": "millivolts"},
     {"len": 16, "max": 65.53, "div": 1000, "unit": "volts"},
     {"name": "Highest cell voltage", "suggestedMetric": "highestCellVoltage"}),
    ("6B4", "22D822", {"len": 16, "max": 65.53, "div": 1000, "unit": "volts"},
     {"len": 16, "max": 65.53, "div": 1000, "unit": "volts"},
     {"name": "12 V battery voltage", "suggestedMetric": "starterBatteryVoltage"}),
]
# Additive (22 D526, 013A to 0701: 2.5 to 14 g, not 2 to 502) and exhaust
# pressure (22 D544, 03CE to 0400: 0.97 to 1.02 bar, not -0.77) come in two
# spellings.
for _unit in ("scalar", "gravity"):
    _FIELD_FIXES.append(("6A8", "22D526", {**_LITTLE, "max": 511, "div": 128, "unit": _unit},
                         {"len": 16, "max": 512, "div": 128, "unit": "grams"}, {}))
for _div in (1000, 999.9999525026):
    _FIELD_FIXES.append(("6A8", "22D544",
                         {**_LITTLE, "max": 32.76, "min": -32.76, "div": _div, "sign": True, "unit": "bars"},
                         {"len": 16, "max": 32.76, "min": -32.76, "div": 1000, "sign": True, "unit": "bars"}, {}))
# The list of the cells (22 D440) has room for 120. The cars have fewer, 108
# on every recorded answer of the Mokka-e, and send 0 for the rest: no value.
for _cell in range(120):
    _at = {"bix": 16 * _cell} if _cell else {}
    _FIELD_FIXES.append(("6B4", "22D440", {**_at, "len": 16, "max": 65.53, "div": 1000, "unit": "volts"},
                         {**_at, "len": 16, "max": 65.53, "div": 1000, "nullmin": 0, "unit": "volts"}, {}))
FIELD_FIXES = {(header, request, json.dumps(was, sort_keys=True)): (now, changes)
               for header, request, was, now, changes in _FIELD_FIXES}


# The same for fields that are wrong only in some repositories: pattern of the
# repository names, request, "was", "now" and other changes. The first entry
# that fits counts. "bix" stands in "was" like everywhere.
_VOLTS_1E33 = {"len": 16, "max": 15.997, "mul": 2441, "div": 10000, "unit": "volts"}
_TRANS_T = {"len": 16, "max": 921, "mul": 9, "div": 640, "unit": "fahrenheit"}
_EGR_T = {"bix": 16, "len": 16, "max": 921, "mul": 9, "div": 640, "unit": "percent"}
_BYD_BOOST = {"len": 16, "max": 5119, "mul": 5, "div": 64, "unit": "unknown"}
_AIWAYS_CELL = {"len": 16, "max": 5, "div": 1000, "add": 1, "unit": "volts"}
_HAVAL_RPM = {"len": 16, "max": 32767, "sign": True, "unit": "rpm"}
_POLESTAR_A = {"len": 16, "max": 3316, "min": -3236, "div": 10, "add": 40, "sign": True, "unit": "amps"}
REPO_FIXES: list[tuple[str, str, dict, dict | None, dict]] = [
    # Highest and lowest cell voltage at 17FC007B. Every real answer ends at
    # the limit of 15.997 V. The same signal sets divide the same identifier
    # by 10000 at 7E5 for the e-tron GT and the RS e-tron, and
    # etron-gt-obd-reference (CC BY 4.0, commit 42d95bb) checked that on a
    # car of 2022. For the A3 e-tron and the Q5 nothing shows the scaling.
    *((repo, request, _VOLTS_1E33, now, {})
      for request in ("221E33", "221E34")
      for repo, now in (("Audi-e-tron-GT", {"len": 16, "max": 6.5535, "div": 10000, "unit": "volts"}),
                        ("Audi-RS-e-tron", {"len": 16, "max": 6.5535, "div": 10000, "unit": "volts"}),
                        ("*", None))),
    # Energy content of the traction battery (710): value * 50 is Wh, not W.
    # 17 other signal sets read it as value * 50 / 1000 kWh.
    ("*", "222AB2", {"len": 16, "max": 3276750, "mul": 50, "unit": "watts"},
     {"len": 16, "max": 3276.75, "mul": 50, "div": 1000, "unit": "kilowattHours"}, {}),
    # "Max RPM reached" of Fiat and its sisters is given in C. That it is
    # rpm is likely, but nothing proves it.
    ("*", "222005", {"len": 8, "max": 5080, "min": -5120, "mul": 40, "sign": True, "unit": "celsius"}, None, {}),
    # Chrysler, Dodge, Jeep and Ram, 7E0. The Ram 2500 (answers recorded in
    # 2014 and 2016) sends C times 128: the oil temperature lacks the 32 of
    # Fahrenheit, and the exhaust gas temperature is given in percent. No
    # other model has a recorded answer, and nothing shows the scaling of the
    # converter and of the DEF temperature.
    ("Ram-2500", "22A0A3", _TRANS_T,
     {"len": 16, "max": 953.58, "min": 32, "mul": 9, "div": 640, "add": 32, "unit": "fahrenheit"}, {}),
    ("Ram-2500", "22A0DC", _EGR_T, {"bix": 16, "len": 16, "max": 511.99, "div": 128, "unit": "celsius"}, {}),
    ("*", "22A0A3", _TRANS_T, None, {}),
    ("*", "22A0DC", _EGR_T, None, {}),
    ("*", "22A0A4", {"len": 16, "max": 1843, "mul": 9, "div": 320, "unit": "fahrenheit"}, None, {}),
    ("*", "22A004", {"bix": 24, "len": 8, "max": 127, "min": -128, "sign": True, "unit": "percent"}, None, {}),
    # Oil pressure of BMW and Mini (unit 12): the raw number without a unit.
    # OBDb itself has kPa, value / 10, since commit 661ef73f6d of the 1 Series.
    ("*", "224436", {"len": 16, "max": 65535, "nullmin": 0, "unit": "scalar"},
     {"len": 16, "max": 6553.5, "div": 10, "nullmin": 0, "unit": "kilopascal"}, {}),
    # Cell voltages of the Aiways U5: 0EF9 is 3.833 V. The pack had 367.5 to
    # 384.8 V in the same recordings, and with 1 V more that is 76 cells,
    # while cell numbers up to 85 were recorded.
    ("*", "221000", _AIWAYS_CELL, {"len": 16, "max": 5, "div": 1000, "unit": "volts"}, {}),
    ("*", "221001", _AIWAYS_CELL, {"len": 16, "max": 5, "div": 1000, "unit": "volts"}, {}),
    # Motor speeds of the Haval Jolion HEV count from 8000, as OBDb reads them
    # for the H6 HEV. Recorded standing still: 7FF7, 7FFF, 8000.
    *(("*", request, _HAVAL_RPM, {"len": 16, "max": 32767, "min": -32768, "add": -32768, "unit": "rpm"}, {})
      for request in ("221110", "222110")),
    # BYD Sealion 6, no recorded answer. The Haval H6 HEV and Jolion have the
    # same identifiers at the same unit: boost pressure is value / 128 kPa.
    # As written the oil is always at -273 C, the fuel flow never above 0.039
    # and one misfire 0.078.
    *(("BYD*", request, _BYD_BOOST, {"len": 16, "max": 511.99, "div": 128, "unit": "kilopascal"}, {})
      for request in ("22010F", "220112")),
    *(("BYD*", request, _BYD_BOOST, None, {}) for request in ("220180", "220181", "220182", "220183")),
    ("BYD*", "220107", {"len": 16, "max": -273, "min": -273, "mul": 3, "div": 1280000, "add": -273.15,
                        "unit": "celsius"}, None, {}),
    ("BYD*", "220111", {"len": 16, "max": 0.039, "mul": 149, "div": 250000000, "unit": "unknown"}, None, {}),
    # Motor inverters of the Polestar 2: 0FC7 is 403.9 A, not 443.9, and
    # 000003FE is -0.2 Nm, not -2. From one car of 2022
    # (github.com/martti/polestar-diag, commit 3d8bfb049883): the two drives
    # together 809 A at a battery current of 822 A, -0.1 A standing still.
    ("*", "229861", _POLESTAR_A,
     {"len": 16, "max": 3276, "min": -3276, "div": 10, "sign": True, "unit": "amps"}, {}),
    ("*", "2249D4", {"len": 32, "max": 2147482623, "min": -2147484672, "add": -1024, "sign": True,
                     "unit": "newtonMeters"},
     {"len": 32, "max": 214748262.3, "min": -214748467.2, "div": 10, "add": -102.4, "sign": True,
      "unit": "newtonMeters"}, {}),
    # Wheel speeds of the Crosstrek without the factor OBDb has for the other
    # Subaru; the recorded raw values reach 2858 there and 2875 here.
    *(("Subaru-Crosstrek", request, {"len": 16, "max": 65535, "unit": "scalar"},
       {"len": 16, "max": 3686.34, "mul": 0.05625, "unit": "kilometersPerHour"}, {})
      for request in ("221024", "221025", "221026", "221027")),
]
# "Transmission fluid temperature" of the Mitsubishi with a CVT is none: the
# byte of 21 03 jumps between -52 and 198 C on one car and follows the input
# torque (correlation 0.81 to 0.92 per car), the one of 21 02 lies at 133 to
# 137 C (recorded answers of ASX, Lancer and Outlander Sport). The Montero
# Sport and Triton with their other gearbox read 48 and 76 C there.
REPO_FIXES.append(("Mitsubishi*", "2103", {"bix": 72, "len": 8, "max": 200, "min": -55, "add": -55,
                                           "unit": "celsius"}, None, {}))
# Their fuel level is the byte minus 16: below that the tank is empty, not negative.
REPO_FIXES.append(("Mitsubishi*", "21A3", {"bix": 16, "len": 8, "max": 100, "add": -16, "unit": "percent"},
                   {"bix": 16, "len": 8, "max": 100, "min": 0, "add": -16, "unit": "percent"}, {}))
REPO_FIXES += [(_repo, "2102", {"bix": 40, "len": 8, "max": 215, "min": -40, "add": -40, "unit": "celsius"},
                None, {})
               for _repo in ("Mitsubishi-ASX", "Mitsubishi-Eclipse-Cross", "Mitsubishi-Lancer",
                             "Mitsubishi-Outlander", "Mitsubishi-Outlander-Sport", "Mitsubishi-RVR")]
# Tires of the Solterra, bZ4X and RZ (750, unit 2A). The four places are
# sensors and no wheels: which wheel a sensor sits on stands in 22 2021 and
# changes when the sensors are taught in (github.com/kezarjg/etnga-obd,
# ecus/tpms.md, commit 817da3e, CC BY 4.0). OBDb names the same places other
# wheels for the pressure than for the temperature.
for _repo in ("Subaru-Solterra", "Toyota-bZ4X", "Lexus-RZ-450e"):
    for _place in range(4):
        _was = {"bix": 8 + 16 * _place, "len": 8, "max": 56.1212, "div": 4.125, "add": -5.6969697,
                "nullmin": 0, "unit": "psi"}
        REPO_FIXES.append((_repo, "221005", _was, _was,
                           {"name": f"Tire sensor {_place + 1} pressure", "suggestedMetric": ""}))
        _was = {**({"bix": 8 * _place} if _place else {}), "len": 8, "max": 100, "min": -30, "add": -40,
                "nullmin": -30, "unit": "celsius"}
        REPO_FIXES.append((_repo, "221004", _was, _was,
                           {"name": f"Tire sensor {_place + 1} temperature", "suggestedMetric": ""}))

# The efficiency of the charger is a percentage, 89.1 to 100.4 in OBDb's
# recordings, not a current.
REPO_FIXES.append(("Porsche-Taycan", "2215D6",
                   {"len": 8, "max": 100.5, "min": 75, "div": 10, "add": 75, "unit": "amps"},
                   {"len": 8, "max": 100.5, "min": 75, "div": 10, "add": 75, "unit": "percent"}, {}))
# FE at the charge the charger shows (127 of 100 %) is no value. Neither is
# the energy total of 146771532 kWh in one of 16 recordings.
REPO_FIXES.append(("Porsche-Taycan", "221DD0", {"len": 8, "max": 100, "div": 2, "unit": "percent"},
                   {"len": 8, "max": 127.5, "div": 2, "nullmax": 100.5, "unit": "percent"}, {}))
REPO_FIXES.append(("Porsche-Taycan", "2215EF", {"len": 32, "max": 4294967295, "unit": "kilowattHours"},
                   {"len": 32, "max": 4294967295, "nullmax": 10000000, "unit": "kilowattHours"}, {}))
REPO_FIXES.append(("Porsche-Taycan", "22192B", {"len": 8, "max": 127.5, "div": 2, "unit": "percent"},
                   {"len": 8, "max": 127.5, "div": 2, "unit": "percent"}, {"name": "Cooling pump power set point"}))
# Recorded answers of the charger that cannot be: -511 to -120 A and 631 to
# 2155 V on the low side of the booster, always 511 A commanded, and 0 to
# 2 V at the output.
_AMPS_744 = {"len": 16, "max": 15871.75, "min": -512, "div": 4, "add": -512, "unit": "amps"}
for _request, _was in (("221529", {"len": 16, "max": 65535, "unit": "millivolts"}), ("221557", _AMPS_744),
                       ("221558", {"len": 16, "max": 16383.75, "div": 4, "unit": "volts"}),
                       ("22155A", _AMPS_744)):
    REPO_FIXES.append(("Porsche-Taycan", _request, _was, None, {}))
# FFFF in the cell voltages of a module (22 1850 to 186F) is no value; as
# written it reads 6.5 V.
for _module in range(32):
    for _cell in range(6):
        _was = {"bix": 8 + 56 * _cell, "len": 16, "max": 6.5, "div": 10000, "unit": "volts"}
        REPO_FIXES.append(("Porsche-Taycan", f"22{0x1850 + _module:04X}", _was,
                           {**_was, "max": 6.5535, "nullmax": 6.5535}, {}))


def _nulls(repos: tuple, request: str, was: dict, **bounds) -> None:
    """The field as it is, but with the answers that are no value."""
    REPO_FIXES.extend((repo, request, was, {**was, **bounds}, {}) for repo in repos)


# Volvo and Polestar, units at 1DD01xxx. Checked against the 3745 answers of
# real cars in OBDb's test cases (2026-12-23): what is changed here gave
# impossible numbers there.
_VOLVOS = ("Volvo*", "Polestar*")
_CELSIUS_16 = {"len": 16, "max": 32767, "min": -32768, "sign": True, "unit": "celsius"}
_KELVIN = {"len": 16, "max": 6280, "min": -273, "div": 10, "add": -273.14, "unit": "celsius"}
# Highest battery temperature. The electric cars send one byte, C - 40: 4 to
# 29 C, as warm as their coolant; read as two bytes it was -49.6 C in all 24
# answers of the Polestar 2. The hybrids read right, 13 to 30 C.
_BATTERY_T = {"bix": 8, "len": 16, "max": 605, "min": -50, "div": 100, "add": -50, "unit": "celsius"}
REPO_FIXES += [(_repo, "224945", _BATTERY_T,
                {"bix": 16, "len": 8, "max": 215, "min": -40, "add": -40, "unit": "celsius"}, {})
               for _repo in ("Polestar-2", "Volvo-XC40-Recharge")]
_nulls(("Volvo*",), "224945", _BATTERY_T, nullmin=-45)
# Battery voltage of the hybrids in 1/100 V, 297 to 390 V. An electric car
# sends whole volts: 0166 is 358 V and was 3.58 V.
_nulls(("Volvo*",), "224803", {"len": 16, "max": 655, "div": 100, "unit": "volts"}, nullmin=10)
_nulls(("Volvo*",), "224804", {"len": 8, "max": 205, "min": -50, "add": -50, "unit": "celsius"}, nullmin=-49)
REPO_FIXES += [
    # Transmission: 0106 is 26.2 C as in the sets of the S60 and XC40, not 262000 C.
    ("Volvo*", "22D900", {"len": 16, "max": 32767000, "min": -32768000, "mul": 1000, "sign": True, "unit": "celsius"},
     {"len": 16, "max": 3276.7, "min": -3276.8, "div": 10, "sign": True, "unit": "celsius"}, {}),
    # A 32 bit floating point number, 410D47AE is 8.83 bar; read as a whole number it means nothing.
    *((_repo, "22EE48", {"len": 32, "max": 2147483647, "min": -2147483648, "sign": True, "unit": "unknown"},
       None, {}) for _repo in _VOLVOS),
    # Oil pressure in 1/10 kPa, 90 to 488 kPa. Some cars send a floating point number, that is above 1000.
    ("Volvo*", "22EE37", {"len": 16, "max": 32767, "min": -32768, "sign": True, "unit": "kilopascal"},
     {"len": 16, "max": 6553.5, "div": 10, "nullmax": 1000, "unit": "kilopascal"}, {}),
    # Oil temperature in 1/100 C: 28 to 89 C in 22 answers, before up to 573 C. 61A4 to 61A6 is no value.
    ("Volvo*", "22EE58", _KELVIN, {"len": 16, "max": 655.35, "div": 100, "nullmax": 249, "unit": "celsius"}, {}),
    # Air conditioning in 1/10 kPa: 4.0 to 13.1 bar in 28 answers, before up to 262 bar.
    ("Volvo*", "22EE34", {"len": 16, "max": 65534, "min": -65536, "mul": 2, "sign": True, "unit": "kilopascal"},
     {"len": 16, "max": 6553.5, "div": 10, "nullmax": 6553, "unit": "kilopascal"}, {}),
    # In 1/10 K like 22 EE36 to EE47 next to it: 21.7 and 30.5 C, before 2948 and 3036 C.
    ("Volvo*", "22EF73", _CELSIUS_16, {**_KELVIN, "nullmin": -273}, {}),
    # Four bytes, 92.6 to 100.3 %; the first two alone gave 0.98 %.
    *((_repo, "224946", {"len": 16, "max": 4294, "mul": 1024, "div": 15625, "unit": "percent"},
       {"len": 32, "max": 429496.7295, "div": 10000, "nullmax": 110, "unit": "percent"}, {}) for _repo in _VOLVOS),
]
# Engine torque: the XC40 sends a signed number, 0000, 01FE and FF06 are 0, 51
# and -25 Nm. Of the S60, XC60 and XC90 some model years do that and others
# count from 512 Nm, so it is left out there.
_TORQUE = {"len": 16, "max": 6041, "min": -512, "div": 10, "add": -512, "unit": "newtonMeters"}
REPO_FIXES.append(("Volvo-XC40", "22DA89", _TORQUE,
                   {"len": 16, "max": 3276.7, "min": -3276.8, "div": 10, "sign": True, "unit": "newtonMeters"}, {}))
REPO_FIXES += [(_repo, "22DA89", _TORQUE, None, {}) for _repo in ("Volvo-S60", "Volvo-XC60", "Volvo-XC90")]
_nulls(_VOLVOS, "22EE38", _KELVIN, nullmax=6280)
for _place in ({}, {"bix": 8}):  # FF: this heater is not in the car
    _nulls(_VOLVOS, "2243BE", {**_place, "len": 8, "max": 215, "min": -40, "add": -40, "unit": "celsius"}, nullmax=215)
    _nulls(_VOLVOS, "224344", {**_place, "len": 8, "max": 215, "min": -40, "add": -40, "unit": "celsius"}, nullmax=215)
_nulls(_VOLVOS, "229843", {"len": 8, "max": 144, "min": -60, "mul": 4, "div": 5, "add": -60, "unit": "celsius"},
       nullmin=-60)
# A longer answer to these is a series of measurements.
_nulls(("Volvo*",), "22D940", _CELSIUS_16, nullmin=-60, nullmax=250)
_nulls(("Volvo*",), "22D96B", _CELSIUS_16, nullmin=-60, nullmax=250)
for _request in ("224A00", "224A01"):  # something else in model year 2024
    _nulls(_VOLVOS, _request, {"len": 32, "max": 214748364, "min": -214748364, "div": 10, "sign": True,
                               "unit": "celsius"}, nullmin=-60, nullmax=250)
_nulls(_VOLVOS, "22DD01", {"len": 24, "max": 16777215, "unit": "kilometers"}, nullmax=16777215)

# Porsche: values that gave impossible numbers with OBDb's own recorded
# answers (2026-12-23). No factor explains a clutch between -29947 and 31752 C or a
# gear selector at 653 %: these cars have another meaning there, so they are
# left out.
_SELECTOR = {"blsb": True, "len": 16, "max": 655.35, "mul": 100, "div": 10000, "unit": "percent"}
_SYNCHRO = {"blsb": True, "len": 16, "max": 327.67, "div": 100, "sign": True, "unit": "percent"}
_CLUTCH = {**_CELSIUS_16, "blsb": True}
_KELVIN_1 = {"len": 16, "max": 6280.4, "min": -273.1, "div": 10, "add": -273.1, "unit": "celsius"}
REPO_FIXES += [(f"Porsche-{_model}", f"22{_did}", _was, None, {}) for _model, _was, _dids in (
    ("911", _CLUTCH, "102A 1064"),
    ("911", _SELECTOR, "1138 1149 114A 114B"),
    ("Panamera", _SELECTOR, "1138"),
    ("Macan", _SELECTOR, "1139 113A 113B 113C 113D 113E 1140 1143"),
    ("Macan", _SYNCHRO, "1179 117C 117D 117F"),
    ("Macan", _CLUTCH, "1064"),
    ("Macan", _CELSIUS_16, "120F"),
    ("Macan", _KELVIN_1, "1135"),
    ("Macan", {"len": 16, "max": 3276.7, "min": -3276.8, "div": 10, "sign": True, "unit": "celsius"}, "2976"),
    ("Macan", {"len": 16, "max": 3003.6, "min": -273.1, "mul": 1000, "div": 10000, "add": -273.1, "sign": True,
               "nullmin": -273.1, "unit": "celsius"}, "1798"),
    ("718", _KELVIN_1, "1135"),
    ("718", {"len": 16, "max": 1310.7, "div": 50, "unit": "volts"}, "105E"),
    ("718", {"len": 16, "max": 65535, "unit": "scalar"}, "11BE"),
    ("911", {"len": 16, "max": 65535, "unit": "scalar"}, "11BE"),
) for _did in _dids.split()]
# Oil temperature of the Cayenne to 2018, 42.0 to 95.9 C in six answers; the
# one from 2021 on sends 0, 1, 9 or 65534 there.
REPO_FIXES.append(("Porsche-Cayenne", "2211BE", {"len": 16, "max": 65535, "unit": "scalar"},
                   {**_KELVIN_1, "nullmin": -200, "nullmax": 200}, {}))
# The end of the scale or a raw 0 is no temperature, level or speed.
_nulls(("Porsche-*",), "221001", {"len": 8, "max": 143, "min": -48, "mul": 3, "div": 4, "add": -48, "unit": "celsius"},
       nullmin=-48)
_nulls(("Porsche-911",), "221008", {"len": 8, "max": 255, "unit": "percent"}, nullmax=127)
for _request in ("2211CD", "22F446"):
    _nulls(("Porsche-*",), _request, {"len": 8, "max": 215, "min": -40, "add": -40, "unit": "celsius"}, nullmax=215)
_nulls(("Porsche-Taycan",), "2227D6", {"len": 8, "max": 76500, "mul": 300, "unit": "rpm"}, nullmax=76200)
_nulls(("Porsche-Taycan",), "221DDA", {"bix": 8, "len": 16, "max": 6498.5, "min": -55, "div": 10, "add": -55,
                                       "unit": "celsius"}, nullmin=-55)
for _request in ("221511", "221512"):
    _nulls(("Porsche-Macan",), _request, {"len": 8, "max": 143.25, "min": -48, "mul": 3, "div": 4, "add": -48,
                                          "unit": "celsius"}, nullmin=-48)
_nulls(("Porsche-Panamera",), "22109B", {"len": 16, "max": 6280, "min": -273, "div": 10, "add": -273.1,
                                         "unit": "celsius"}, nullmin=-200)
_nulls(("Porsche-718",), "221290", {"len": 16, "max": 1262.793, "min": -273.15, "mul": 234.37, "div": 10000,
                                    "add": -273.15, "unit": "celsius"}, nullmin=-273)
_nulls(("Porsche-Macan",), "22028D", {"len": 16, "max": 6280.4, "min": -273.1, "div": 10, "add": -273.1,
                                      "nullmin": -273.1, "unit": "celsius"}, nullmin=-100)
# The speed of the electric motor was cut off at 100 rpm; the Taycan has the same field in full.
REPO_FIXES += [(_repo, _request, {"len": 16, "max": 100, "min": -100, "div": 2, "sign": True, "unit": "rpm"},
                {"len": 16, "max": 16383.5, "min": -16384, "div": 2, "sign": True, "unit": "rpm"}, {})
               for _repo, _request in (("Porsche-Panamera", "221151"), ("Porsche-Panamera", "221152"),
                                       ("Porsche-718", "221151"))]

_PUMP = {"len": 16, "max": 327, "min": -327, "div": 100.0000022352, "sign": True, "unit": "percent"}
# Peugeot and its sisters. 6A9, 22 D653 is a speed as it stands, as OBDb reads
# it for the 208: 0DFF is 3583 rpm next to the same 3583 in 22 D652 (508 of
# 2023), 0B01 is 2817 (2008 of 2021); with OBDb's factor 221184 and 172160.
REPO_FIXES += [
    ("*", "22D653", {"len": 16, "max": 4186112, "min": -8128, "mul": 64, "add": -8128, "unit": "rpm"},
     {"len": 16, "max": 65535, "unit": "rpm"}, {}),
    # Oil pressure: right for the 508 (2.5 to 4.4 bar), but 18 to 30 bar in
    # the answers of the 208, 2008 and 308. No answer of the others.
    ("Peugeot-508", "22D429", {"len": 16, "max": 65.53, "div": 1000, "unit": "bars"},
     {"len": 16, "max": 65.53, "div": 1000, "unit": "bars"}, {}),
    ("*", "22D429", {"len": 16, "max": 65.53, "div": 1000, "unit": "bars"}, None, {}),
    # Accelerator pedal: right for the 308, 287 and 326 % for the 508.
    *(("Peugeot-508", _request, {"len": 16, "max": 399, "min": -399, "div": 81.92000625, "sign": True,
                                 "unit": "percent"}, None, {}) for _request in ("22D491", "22D492")),
    # Set speed of cruise control and limiter: FF, the answer of the 208, 2008
    # and 308 with none set, is no value and not 255 km/h.
    *(("*", _request, {"len": 8, "max": 255, "unit": "kilometersPerHour"},
       {"len": 8, "max": 255, "nullmax": 255, "unit": "kilometersPerHour"}, {}) for _request in ("22D475", "22D476")),
    # Low pressure pump: 14 to 34 % on the 508, but 211 to 284 % on the 2008.
    # The raw number for the others, as OBDb has it for the 208, 308 and 3008.
    ("Peugeot-508", "22D472", _PUMP, _PUMP, {}),
    ("*", "22D472", _PUMP, {"len": 16, "max": 65535, "unit": "scalar"},
     {"name": "Low pressure fuel pump actuator duty cycle, raw"}),
]

# Toyota and Lexus, 21 29. The fuel of nine models was read as A litres: up to
# 123 on the Avalon Hybrid, whose tank holds 64. All other models with
# a unit have A / 2. The set temperature is none in C: 9 to 17 or 32 to 59
# were recorded on most of 17 models, and nothing shows what a step means.
REPO_FIXES += [
    ("*", "2129", {"len": 8, "max": 255, "unit": "liters"}, {"len": 8, "max": 127.5, "div": 2, "unit": "liters"}, {}),
    ("*", "2129", {"len": 8, "max": 255, "unit": "celsius"}, {"len": 8, "max": 255, "unit": "scalar"},
     {"name": "Set temperature, driver side, raw"}),
]

# Odometer of Renault. Cars from about 2019 on answer with four bytes, 00 01
# 66 DD is 91869 km (Zoe of 2020) and was read as 358; 00 00 E1 5B is 57691 km
# (Clio of 2022), and its recordings rise by as much as the distance since the
# codes were cleared. 00000000 is no value. The older ones answer with three
# bytes and give no value here, which is better than a wrong odometer.
REPO_FIXES += [(f"Renault-{_model}", "220207", {"len": 24, "max": 16777215, "unit": "kilometers"},
                {"len": 32, "max": 16777215, "nullmin": 0, "unit": "kilometers"}, {})
               for _model in ("Captur", "Clio", "Megane-E-Tech", "Scenic", "ZOE")]

# Nissan Ariya, after github.com/natwilson/open-ariya (one car of 2024, commit
# d4cf98a1f1). The current is a signed number in 1/4 A, plus is charging: FFF0
# is -4 A and was -15880 A. Health, charge and capacity are answered by the battery (18DADBF1);
# OBDb asks the vehicle control for them and has no recorded answer.
REPO_FIXES += [
    ("Nissan-ARIYA", "2221CC", {"len": 16, "max": 500, "min": -15883, "mul": -1, "div": 4, "add": 500, "unit": "amps"},
     {"len": 16, "max": 8191.75, "min": -8192, "div": 4, "sign": True, "unit": "amps"},
     {"name": "DC battery current, plus is charging"}),
    *(("Nissan-ARIYA", _request, {"len": 16, "max": 655, "div": 100, "unit": "percent"}, None, {})
      for _request in ("229002", "229003")),
    ("Nissan-ARIYA", "2291C8", {"len": 24, "max": 16777, "div": 1000, "unit": "kilowattHours"}, None, {}),
]

# Odometer of the Qashqai and the Z, given in miles. In OBDb's answers of one
# model year it is the number of 01 A6, which is km: 46436 next to 46412.8 on
# a Qashqai of 2021, 5703 next to 5701.9 on a Z of 2025. Other Nissan do send
# miles there (Altima, Frontier, Titan, Infiniti QX80 of 2023).
REPO_FIXES += [(_repo, "220E01", {"len": 24, "max": 16777215, "unit": "miles"},
                {"len": 24, "max": 16777215, "unit": "kilometers"}, {}) for _repo in ("Nissan-Qashqai", "Nissan-Z")]

# Battery of the Renault and its sisters (18DADBF1), names only. 22 9012 and
# 22 91C8 are the average temperature and the available energy in OBDb's own
# sets of the ZOE, Scenic and Spring: 15 C and 26.5 kWh on a ZOE, 61.1 kWh on
# a Scenic. The bits of 22 912F are faults of the temperature sensors, as OBDb
# names them for the Renault 5. In 22 9256 every bit is one cell, in order,
# but bit 177 stands between the cells 80 and 77 with the number 78: it is 79,
# as in 22 927A of the Ariya. The flag of cell 78 stays missing.
for _repo in ("Renault-Captur", "Renault-Clio", "Renault-Symbioz"):
    _was = {"len": 16, "max": 4055, "min": -40, "div": 16, "add": -40, "unit": "celsius"}
    REPO_FIXES.append((_repo, "229012", _was, _was, {"name": "High voltage battery average temperature"}))
    _was = {"len": 24, "max": 16777, "div": 1000, "unit": "kilowattHours"}
    REPO_FIXES.append((_repo, "2291C8", _was, _was, {"name": "High voltage battery available energy"}))
    for _module in range(1, 13):
        _was = {"bix": 32 - _module, "len": 1, "max": 1, "unit": "scalar"}
        REPO_FIXES.append((_repo, "22912F", _was, _was, {"name": f"Temperature sensor fault, module #{_module}"}))
for _repo, _name in (("Renault-Captur", "CELL, number 79"), ("Renault-Clio", "CELL, number 79"),
                     ("Renault-Symbioz", "CELL, number 79"), ("Renault-R-5-E-Tech", "Cell, number 79")):
    _was = {"bix": 177, "len": 1, "max": 1, "unit": "scalar"}
    REPO_FIXES.append((_repo, "229256", _was, _was, {"name": _name}))

# "Current gear" of BMW at unit 63 is 1 or 2 and no gear: 2 in park, else 1
# on a 520d driven for days (github.com/Vladimir3261/f10-dashboard, commit
# 3e911e740f), and only 1 and 2 in OBDb's answers of a 330e.
REPO_FIXES += [("BMW*", "22D031", _was, None, {}) for _was in (
    {"len": 8, "max": 255, "unit": "scalar"}, {"len": 8, "max": 255, "nullmax": 255, "unit": "scalar"},
    {"len": 8, "max": 254, "nullmax": 254, "unit": "scalar"})]


# Wrong or missing units, found in December 2026 by comparing all signal sets
# with each other and with OBDb's recorded answers. The unit follows from the
# name of the value together with another set of the same make that reads the
# same bits with it, unless something else is said.
_C16 = {"len": 16, "max": 6280, "min": -273, "div": 10, "add": -273, "unit": "celsius"}
REPO_FIXES += [
    # Block voltages of the hybrid battery were in F; 3.4 to 4.1 were recorded,
    # and the Lexus NX and the Mirai have volts.
    *(("*", "221819", {**({"bix": _bix} if _bix else {}), "len": 16, "max": 4.99, "mul": 5, "div": 65536,
                       "unit": "fahrenheit"},
       {**({"bix": _bix} if _bix else {}), "len": 16, "max": 4.99, "mul": 5, "div": 65536, "unit": "volts"}, {})
      for _bix in range(0, 80, 16)),
    # Efficiency of the charger, in A.
    ("*", "2215D6", {"len": 8, "max": 100.5, "min": 75, "div": 10, "add": 75, "unit": "amps"},
     {"len": 8, "max": 100.5, "min": 75, "div": 10, "add": 75, "unit": "percent"}, {}),
    # Temperature before the diesel particulate filter, in seconds.
    ("*", "2220F8", {"len": 16, "max": 6513.5, "min": -40, "div": 10, "add": -40, "unit": "seconds"},
     {"len": 16, "max": 6513.5, "min": -40, "div": 10, "add": -40, "nullmin": -40, "unit": "celsius"}, {}),
    # Odometer of the transmission, in C.
    ("*", "22DD01", {"len": 24, "max": 16777215, "unit": "celsius"},
     {"len": 24, "max": 16777215, "nullmin": 0, "unit": "kilometers"}, {}),
    # Ignition angle, in Nm. No other set has it, but an angle is in degrees,
    # and -34 to 34 were recorded.
    ("*", "22137A", {"len": 8, "max": 60, "min": -35.625, "mul": 0.375, "add": -35.625, "unit": "newtonMeters"},
     {"len": 8, "max": 60, "min": -35.625, "mul": 0.375, "add": -35.625, "unit": "degrees"}, {}),
    # Wheel speeds in km.
    *(("*", _request, {"len": 16, "max": 6553.5, "div": 10, "unit": "kilometers"},
       {"len": 16, "max": 6553.5, "div": 10, "unit": "kilometersPerHour"}, {})
      for _request in ("221800", "221801", "221802", "221803")),
    # The formula A * 9 / 5 - 40 gives F. Every recorded answer is 00.
    ("*", "222614", {"bix": 176, "len": 8, "max": 419, "min": -40, "mul": 9, "div": 5, "add": -40, "unit": "celsius"},
     {"bix": 176, "len": 8, "max": 419, "min": -40, "mul": 9, "div": 5, "add": -40, "nullmin": -40,
      "unit": "fahrenheit"}, {}),
    # Engine speed at the four-wheel drive, in bar.
    ("*", "2201A3", {"bix": 112, "len": 16, "blsb": True, "max": 16383.5, "min": -16384, "div": 2, "sign": True,
                     "unit": "bars"},
     {"bix": 112, "len": 16, "blsb": True, "max": 16383.5, "min": -16384, "div": 2, "sign": True, "unit": "rpm"}, {}),
    # 0B54 is 17 C, not 6563: plus 6273 instead of minus 273.
    ("*", "22240D", {"len": 16, "max": 12826, "div": 10, "add": 6273, "unit": "celsius"}, _C16, {}),
    # Transmission oil: 0441 is 136 F, not 1089.
    ("*", "221674", {"len": 16, "max": 65535, "unit": "fahrenheit"},
     {"len": 16, "max": 4095, "min": -4096, "div": 8, "sign": True, "unit": "fahrenheit"}, {}),
    # Air temperature at the hybrid battery of the Impreza (A / 2 - 40), in %.
    ("*", "222024", {"len": 8, "max": 87.5, "min": -40, "div": 2, "add": -40, "unit": "percent"},
     {"len": 8, "max": 87.5, "min": -40, "div": 2, "add": -40, "unit": "celsius"}, {}),
    # Two temperatures in ms, and nothing shows their scaling.
    *(("*", _request, {"len": 16, "max": 65535, "unit": "milliseconds"}, None, {}) for _request in ("22FE19", "22FE1A")),
    # Energy content of the traction battery: value * 25 is Wh, not W.
    ("*", "222AB8", {"bix": 16, "len": 16, "max": 1000000, "mul": 25, "unit": "watts"},
     {"bix": 16, "len": 16, "max": 1638.37, "mul": 25, "div": 1000, "unit": "kilowattHours"}, {}),
    # Internal resistance of the 12 V battery, without a unit.
    *(("*", "222A0E", {**_was, "unit": _unit}, {**_was, "unit": "milliohms"}, {})
      for _was, _unit in (({"len": 8, "max": 25.4, "min": -25.6, "div": 5, "sign": True}, "scalar"),
                          ({"len": 8, "max": 25.4, "min": -25.6, "div": 5, "sign": True}, "unknown"),
                          ({"len": 8, "max": 51, "mul": 20, "div": 100}, "unknown"))),
    # The unit was only in the name: "Consumption, kwh/100km".
    ("*", "22D12A", {"len": 16, "max": 6553, "div": 10, "unit": "scalar"},
     {"len": 16, "max": 6553, "div": 10, "unit": "kilowattHoursPer100Kilometers"},
     {"name": "Trip average consumption since reset"}),
    # Additive for the particulate filter: "grams" was in the name or read as
    # the acceleration of gravity. 22 D526 is in FIELD_FIXES.
    *(("*", "22D527", {"len": 16, "max": 2047, "div": 32, "unit": _unit},
       {"len": 16, "max": 2047, "div": 32, "unit": "grams"}, {}) for _unit in ("scalar", "gravity")),
    # Fuel level of the big Mazda: 0 and 100 were recorded on each of them in
    # every year, more than any of their tanks holds in litres. The CX-50 has %.
    *((_repo, "2261B1", {"len": 8, "max": 255, "unit": "liters"}, {"len": 8, "max": 100, "unit": "percent"}, {})
      for _repo in ("Mazda-CX-60", "Mazda-CX-70", "Mazda-CX-90")),
    # Power of the air conditioning: always -12500 kW. Other sets of Toyota
    # read A / 20.
    ("*", "22106E", {"len": 8, "max": -12500, "min": -12500, "div": 2000, "add": -12500, "unit": "kilowatts"},
     {"len": 8, "max": 12.75, "div": 20, "unit": "kilowatts"}, {}),
    # Gear of Ford and Mazda, cut off at 6: the CX-60 and CX-90 were recorded in
    # 8th, and other sets of Ford name ten. 46 is P, 80 to 82 no gear.
    ("*", "221E1F", {"len": 8, "max": 6, "unit": "scalar"}, {"len": 8, "max": 10, "unit": "scalar"}, {}),
    # Low fuel pressure of the Lexus IS and RC: 8F3C is 390 kPa as in 14 other
    # sets of Lexus, not -2887.
    ("*", "2210CD", {"len": 16, "max": 3276, "min": -3276, "div": 10, "sign": True, "unit": "kilopascal"},
     {"len": 16, "max": 3276, "min": -3276, "div": 10, "add": -3276.75, "unit": "kilopascal"}, {}),
    # Richness of Renault and Dacia is a ratio: 8000 is 1.00, not 32768 %.
    ("*", "222850", {"len": 16, "max": 65535, "unit": "percent"},
     {"len": 16, "max": 1.33, "div": 98304, "add": 0.666656, "unit": "scalar"}, {}),
    ("*", "222850", {"len": 16, "max": 1.33, "div": 98304, "add": 0.666656, "unit": "percent"},
     {"len": 16, "max": 1.33, "div": 98304, "add": 0.666656, "unit": "scalar"}, {}),
    # Mileage of the Trafic: 84148 km, not 8.4 million.
    ("*", "224B06", {"len": 32, "max": 4294967295, "unit": "kilometers"},
     {"len": 32, "max": 42949672.95, "div": 100, "unit": "kilometers"}, {}),
    # Current of the traction battery: these Audi answer with three bytes,
    # 0245FE is -10 A as in the set of the e-tron. The first two bytes alone
    # were read as -366 A.
    *((f"Audi-{_model}", "221E3D", {"len": 16, "max": 200, "min": -200, "div": 4, "add": -511, "unit": "amps"},
       {"len": 24, "max": 1500, "min": -1500, "div": 100, "add": -1500, "unit": "amps"}, {})
      for _model in ("Q5", "Q7", "Q8", "RS-6", "S4", "S5", "S6")),
    # The speed of the electric motor was cut off at 100 rpm here too.
    *((_repo, _request, {"len": 16, "max": 100, "min": -100, "div": 2, "sign": True, "unit": "rpm"},
       {"len": 16, "max": 16383.5, "min": -16384, "div": 2, "sign": True, "unit": "rpm"}, {})
      for _repo, _request in (("Audi-Q8-e-tron", "221151"), ("Audi-e-tron", "221151"))),
    # Engine data of Toyota (21 01): the raw numbers without their factors.
    # With those of the other sets of Toyota all 140 answers of the Lexus GX
    # with 28 bytes (2011, 2019 to 2023) fit: 0AEC is 699 rpm, 7B is 83 C and
    # 33F4 is 13.3 V.
    ("*", "2101", {"bix": 24, "len": 16, "max": 655.35, "unit": "gramsPerSecond"},
     {"bix": 24, "len": 16, "max": 655.35, "div": 100, "unit": "gramsPerSecond"}, {}),
    ("*", "2101", {"bix": 72, "len": 8, "max": 215, "unit": "celsius"},
     {"bix": 72, "len": 8, "max": 215, "min": -40, "add": -40, "unit": "celsius"}, {}),
    ("*", "2101", {"bix": 80, "len": 16, "max": 16383, "unit": "rpm"},
     {"bix": 80, "len": 16, "max": 16383.75, "div": 4, "unit": "rpm"}, {}),
    ("*", "2101", {"bix": 208, "len": 16, "max": 65.535, "unit": "volts"},
     {"bix": 208, "len": 16, "max": 65.535, "div": 1000, "unit": "volts"}, {}),
]

# High-voltage batteries of the Volkswagen group at 7E5, against the recorded
# answers of December 2026. The current limits have two bytes and OBDb read the
# first: 0 A for 00 5B, 91 A. OVMS reads both on the e-Golf (MIT).
_LIMIT_8 = {"len": 8, "max": 255, "unit": "amps"}
REPO_FIXES += [("Volkswagen-*", _request, _LIMIT_8, {"len": 16, "max": 65535, "unit": "amps"}, {})
               for _request in ("221E1B", "221E1C", "221E1D", "221E1E")]
# Cells: 1/4096 V is right for the e-Golf of 2015 (3.85 to 3.95 V). The e-tron,
# Q7 and S4 answered 0E 89 and the like: 3.721 V in mV, as OBDb has it for the
# Q8 and RS 6, not 0.908 V. No cell in use is below 1.5 V, so a model without a
# recorded answer shows no value where the factor does not fit.
_CELL = {"div": 4096, "len": 16, "max": 15.999, "unit": "volts"}
_CELL_MV = {"div": 1000, "len": 16, "max": 65.535, "unit": "volts"}
_CELLS = [f"221E{_n:02X}" for _n in range(0x40, 0xA6)]
REPO_FIXES += [(_repo, _request, _CELL, _CELL_MV, {})
               for _repo, _count in (("Audi-Q7", 13), ("Audi-S4", 13), ("Audi-e-tron", 102))
               for _request in _CELLS[:_count]]
REPO_FIXES += [("*", _request, _CELL, {**_CELL, "nullmin": 1.5}, {}) for _request in _CELLS]
# Their sum: 06 22 0E is 401.9 V on the e-tron, 00 BD 4C 48.5 V on the S4 (the
# 48 V battery). The e-Golf answers with four bytes, 00 15 43 92: 340.2 V.
_SUM = {"div": 4096, "len": 24, "max": 4095.999, "unit": "volts"}
REPO_FIXES += [(_repo, "221E3C", _SUM, {"div": 1000, "len": 24, "max": 16777.215, "unit": "volts"}, {})
               for _repo in ("Audi-Q7", "Audi-S4", "Audi-e-tron")]
REPO_FIXES.append(("Volkswagen-e-Golf", "221E3C", _SUM,
                   {"div": 4096, "len": 32, "max": 1000, "unit": "volts"}, {}))
_nulls(("Audi-S6",), "221E3C", _SUM, nullmin=15)
_nulls(("*",), "221E3C", _SUM, nullmin=150)
REPO_FIXES += [
    # Current of the e-Golf, cut off at 200 A: 02 B0 is 340 A.
    ("Volkswagen-e-Golf", "221E3D",
     {"add": 512, "div": 4, "len": 16, "max": 200, "min": -200, "mul": -1, "unit": "amps"},
     {"add": 512, "div": 4, "len": 16, "max": 512, "min": -512, "mul": -1, "unit": "amps"}, {}),
    # An odometer that ends at 255 km. The A6 of 2016 answered 02 CB 95, 183189 km.
    ("*", "222203", {"len": 24, "max": 255, "unit": "kilometers"},
     {"len": 24, "max": 16777215, "unit": "kilometers"}, {}),
]

# Commands that need another formula from a model year on: (repository, header,
# requests, first year, was, now). The cells of the e-Golf with the larger
# battery (from 2017): 0A 0D is 3.573 V, not 0.628 V. OBDb recorded one of 2019,
# whose highest and lowest cell (22 1E33 and 22 1E34) and sum fit only this way,
# and OVMS reads it so on a car of 2017 to 2020 (vehicle_vwegolf, MIT).
FROM_YEAR_FMT = [
    ("Volkswagen-e-Golf", "7E5", frozenset(_CELLS[:88]), 2017, _CELL,
     {"div": 1000, "len": 16, "max": 66.535, "min": 1, "add": 1, "unit": "volts", "nullmin": 1.5}),
]

# Commands whose recorded answers have another length than their signal set
# expects, so that every value sits at the wrong place: 21 01 of the Hiace of
# 2015 and the RAV4 Hybrid of 2017 (25 bytes instead of 28) and of the Lexus
# GX of 2015 and 2018 (27). The years for which the command stays, or None.
_GX_YEARS = {"from": 2019, "to": 2011}
COMMAND_YEARS: dict[tuple[str, str, str], dict | None] = {
    ("Toyota-Hiace", "7E0", "2101"): None, ("Toyota-RAV4-Hybrid", "7E0", "2101"): None,
    ("Lexus-GX", "7E0", "2101"): _GX_YEARS, ("Lexus-GX-460", "7E0", "2101"): _GX_YEARS,
    # Tried on one Vitara of 2021, not on the one of the years to 1998.
    ("Suzuki-Vitara", "7E0", "2100"): {"from": 2015},
    # The Swift of 2019 and 2020 answered, those of 1999, 2009, 2023 and 2024
    # refused.
    ("Suzuki-Swift", "7E0", "2128"): {"from": 2019, "to": 2020},
}

# Commands that OBDb asks the wrong unit for, or whose answer it expects at the
# wrong address: (repository, hdr, request) -> what changes, or None to leave
# the command out.
COMMAND_FIXES: dict[tuple[str, str, str], dict | None] = {
    # Values of the engine asked at the gearbox (18DA18F1) of newer Nissan. The
    # Rogue of 2021 and 2022 and the X-Trail of 2025 refuse ten of the twelve
    # there and answer 00 to the EVAP pressure and the oil temperature; the
    # Qashqai of 2021 and 2022 and the Versa answer none.
    **{(_repo, "DA18", f"22{_did}"): None
       for _repo in ("Nissan-Rogue", "Nissan-X-Trail", "Nissan-Qashqai", "Nissan-Versa", "Nissan-Juke")
       for _did in ("1105", "1111", "1114", "1115", "111F", "1207", "120C", "120D", "120E", "120F", "1210",
                    "121F")},
    # The engine (18DA15F1) of a Rogue of 2026 answers 22 111F with its oil
    # temperature, close to 01 5C (github.com/Bronzorg/Rogue-t33-obd-decode,
    # commit c1b4042d67, MIT). The X-Trail since 2022 is the same car;
    # unconfirmed there.
    ("Nissan-Rogue", "DA18", "22111F"): {"hdr": "DA15", "rax": "15", "dbgfilter": {"to": 2025, "from": 2027}},
    ("Nissan-X-Trail", "DA18", "22111F"): {"hdr": "DA15", "rax": "15", "dbg": True},
    # The battery answers at 18DAF1DB, as in the other commands of the same
    # sets and in the recorded answers of the ZOE and the Scenic, not at DA.
    **{(f"Renault-{_model}", "DADB", _request): {"rax": "DAF1DB"}
       for _model in ("Captur", "Clio", "Symbioz") for _request in ("229002", "229003", "2291C8")},
    # The engine answers at 7E8, as in every other set and in the recorded
    # answers of these four. 7D8 is the front radar.
    **{(f"Kia-{_model}", "7E0", _request): {"rax": "7E8"}
       for _model in ("Carens", "Seltos", "Sonet", "Soul") for _request in ("2101", "2118")},
    # The navigation answers at 7D8, as at every other Toyota. 7DA is the
    # hybrid control.
    ("Toyota-RAV4-Hybrid", "7D0", "2162"): {"rax": "7D8"},
    # No unit named. The recorded answers of 2023 and 2025 come from 17FE007B.
    ("Audi-Q4-e-tron", "FC00", "22028C"): {"rax": "FE007B"},
    # Formulas of Toyota at Suzuki. OBDb's lists of what a recorded car
    # supports have ten of these requests as refused by the Splash of 2014, the
    # Jimny of 2022 and 2025, the SX4 of 2010 and the Swift of four years. The
    # Baleno, Vitara and XL7 have the same formulas and no recording.
    **{(f"Suzuki-{_model}", "7E0", f"21{_id}"): None
       for _model in ("Splash", "Jimny", "Baleno", "Vitara", "XL7")
       for _id in ("01", "03", "04", "05", "06", "24", "51", "82", "85", "DA")},
    # Refused by the Splash too, and raw bytes with a unit (coolant without
    # the 40 degrees, engine speed without the quarter).
    ("Suzuki-Splash", "7DF", "2100"): None,
    # Answered with FF only by the Splash of 2014, the Jimny of 2022 and the
    # Swift of 2019 and 2020: every switch on, 6375 1/min. The SX4 of 2010
    # does send values to the first two and the Splash to 21 45.
    **{(f"Suzuki-{_model}", "7E0", f"21{_id}"): None
       for _model in ("Splash", "Jimny", "Swift", "Baleno", "Vitara", "XL7")
       for _id in ("21", "25", "45") if (_model, _id) != ("Splash", "45")},
}


# Values that were impossible in OBDb's recorded answers, for every model:
# header, request, bit index and unit. None: most answers were, so nothing of
# it can be trusted, and the value is left out. Otherwise the results up to
# the first and from the second number on are no value.
IMPOSSIBLE: dict[tuple[str, str, int, str], tuple | None] = {
    # Highest engine speed of the Giulia and Stelvio, which would end at 255.
    ("18DA10F1", "222005", 0, "rpm"): None,
    # Requests of the stability control for torque: -109000 Nm and always 50000.
    ("7E0", "221340", 0, "newtonMeters"): None, ("7E0", "22133F", 0, "newtonMeters"): None,
    # Current of the 12 V battery of Toyota: always about -12500 A.
    ("7D2", "221802", 0, "amps"): None,
    # Exhaust gas recirculation of Ford: the first byte says which sensors
    # there are (30, 40), so it is 1200 or 1598 C on a cold engine.
    ("7E0", "22F46B", 0, "celsius"): None,
    # Heat sink of Hyundai and Kia: 220 to 465 C on hybrids, a constant on
    # electric cars. OBDb's sets of two other models call it a raw count.
    ("7E3", "22E002", 344, "celsius"): None,
    # Chrysler, Dodge, Jeep, Ram: exhaust gas up to 32000 F, line pressure
    # from -40 bar on and a temperature that other sets read as status bits.
    ("7E0", "2148", 112, "fahrenheit"): None, ("7E0", "2148", 288, "fahrenheit"): None,
    ("7E1", "225034", 0, "bars"): None, ("7E0", "220198", 0, "celsius"): None,
    # Gear selectors and pressures of the dual clutch gearboxes: right for
    # some of the gearboxes only, -287 to 653 % and -287 to 155 bar.
    **{("7E1", f"2211{_did:02X}", 0, "percent"): None
       for _did in (0x3A, 0x3B, 0x3C, 0x3D, 0x3E, 0x40, 0x43, 0x79, 0x7A, 0x7B, 0x7C, 0x7D, 0x7E, 0x7F)},
    **{("7E1", f"2211{_did:02X}", 0, "bars"): None for _did in (0x80, 0x81, 0x82)},
    ("7E1", "221196", 0, "celsius"): None,
    ("7E1", "222110", 0, "newtonMeters"): (-2000, 2000),
    ("7E1", "223803", 0, "bars"): (-50, 300),
    # The two byte orders of the odometer differ between years of one model.
    ("7E1", "223841", 0, "kilometers"): (0, 2000000),
    ("7E0", "2251D8", 0, "liters"): (-1, 200),
    # Battery sensor of Hyundai and Kia: other places in the older answers.
    ("7E0", "2127", 48, "amps"): (-1000, 1000), ("7E0", "2127", 64, "volts"): (6, 20),
    ("7E0", "2127", 80, "celsius"): (-40, 120), ("7E0", "2127", 96, "percent"): (-1, 101),
    # 00 while not charging.
    ("7E5", "2101", 304, "volts"): (-100, 600),
}


def impossible_fix(address: tuple, fmt: dict, seen: set):
    """(fmt or None, other changes) of a value in IMPOSSIBLE, or None."""
    key = (address[1], address[0], fmt.get("bix", 0), fmt.get("unit"))
    if key not in IMPOSSIBLE or "map" in fmt:
        return None
    seen.add(key)
    if IMPOSSIBLE[key] is None:
        return None, {}
    low, high = IMPOSSIBLE[key]
    return {**fmt, "nullmin": max(low, fmt.get("nullmin", low)), "nullmax": min(high, fmt.get("nullmax", high))}, {}


def mg_fix(repo: str, request: str, response: str, fmt: dict):
    """Fields of the MG that say "no value" with FFFE or FFFF (a ZS EV of
    2024 and MG4 of 2022 to 2024 did in OBDb's recordings) or 000000, and
    what else is wrong there: the new fmt, None to leave the field out, or
    the fmt itself."""
    size, unit, top = fmt.get("len"), fmt.get("unit"), fmt.get("max")
    if repo == "MG-MG3" and response == "7ED" and request in ("22B001", "22B043", "22B045", "22B048", "22B056",
                                                               "22B061"):
        # The MG3 Hybrid answers these with other lengths, or with two bytes
        # between 33250 and 39500 whose meaning no source gives.
        return None
    if response in ("789", "7ED"):
        if size == 16 and unit == "volts" and top == 10:
            return {**fmt, "nullmax": 10}  # a cell never has 10 V
        if size == 8 and unit == "celsius" and top == 87.5:
            return {**fmt, "nullmax": 87}  # FE
        if request == "22B041" and unit == "volts":
            # Above 1000 V the bus is off (OVMS, vehicle_mgev, mg_poll_bms.cpp, MIT, commit 6fbb011).
            return {**fmt, "max": 1023.75, "nullmax": 1023.5}
        if request == "22B043" and unit in ("amps", "milliamps"):
            # Amperes (the same file); 432 A were recorded on an MG5.
            return {**fmt, "max": 638.375, "unit": "amps"}
        if request == "22B045" and top == 32767.5:
            return {**fmt, "max": 8191.5, "nullmax": 8191}  # 3FFE, 3FFF and FFFE
        if request == "010C":
            return {**fmt, "nullmax": 16383.75}
    if response == "7EC" and request == "22B010" and unit == "volts":
        return {**fmt, "nullmax": 675.6}
    if response == "7EB" and request == "22BB05" and unit == "celsius" and "nullmin" not in fmt:
        return {**fmt, "nullmin": -40}  # 00 in two of nine answers, 7 to 43 C in the others
    if response == "7EB" and request == "22B401" and fmt.get("add") == -32767:
        # 8801, recorded on a ZS EV, would be 2050 Nm. One project divides by
        # ten (github.com/peternixon/MG-EV-OBD-PID), OVMS does not.
        return None
    if request in ("22B921", "22E101") and size == 24 and unit == "kilometers":
        return {**fmt, "nullmin": 0}  # 000000 between real mileages
    return fmt


def repo_fix(repo: str, address: tuple, fmt: dict, seen: set):
    """(fmt or None, other changes) of a field REPO_FIXES or mg_fix changes, or None."""
    for index, (pattern, request, was, now, changes) in enumerate(REPO_FIXES):
        if request == address[0] and fmt == was and fnmatch.fnmatchcase(repo, pattern):
            seen.add(index)
            return now, changes
    if repo == "MG" or repo.startswith("MG-"):
        now = mg_fix(repo, address[0], address[2], fmt)
        if now != fmt:
            return now, {}
    return None


# Models that take the make fallback, with the check that allows it.
FALLBACK = {
    # The BYD set is merged from the Sealion 6 alone. On the recorded
    # answers of the Atto 3 (model years 2022 and 2025) the state of charge
    # of 22 0005 (23 to 92 %) matches the separate nominal state of charge
    # of 22 1FFC (22.9 to 92.2 %), the pack voltage (352 to 431 V) and the
    # cell voltages (2.74 to 3.35 V) fit its LFP pack, the factory capacity
    # (about 150 Ah) fits 60 kWh, and the four wheel speeds agree. OVMS reads
    # the Atto 3 at the same address with the same layout for 22 0005
    # (state of charge), 0008 (voltage), 0009 (current), 002F, 0031 and 0032
    # (cell and pack temperatures) (vehicle_byd_atto3.cpp, MIT, commit
    # 7470869a2db5).
    "BYD-Atto-3": "BYD",
    # One value: 22 4801 of an EX30 of 2024 is 8823, 69.7 % state of charge
    # with the factor that the other Volvo and the Polestar 2 have.
    "Volvo-EX30": "Volvo",
}

TEST_FILE = re.compile(r"^tests/test_cases/\d{4}/commands/[^/]+\.yaml$")


def fetch_repo(repo: dict, auth: str) -> tuple[str, str]:
    """Brings one repository's cache up to date. Returns (name, what happened)."""
    name = repo["name"]
    folder = os.path.join(CACHE, name)
    meta_path = os.path.join(folder, "meta.json")
    old = json.load(open(meta_path, encoding="utf-8")) if os.path.exists(meta_path) else {}
    if old.get("pushed_at") == repo["pushed_at"] and old.get("complete") and old.get("commit"):
        return name, "unchanged"
    # The commit first and the tree of exactly that commit, so the files and
    # the commit named in ATTRIBUTION.md belong together.
    commit = json.loads(fetch(f"{API}/repos/{ORG}/{name}/commits/{repo['branch']}", auth))["sha"]
    tree = json.loads(fetch(f"{API}/repos/{ORG}/{name}/git/trees/{commit}?recursive=1", auth))
    paths = {t["path"]: t["sha"] for t in tree.get("tree", []) if t["type"] == "blob"}
    signalsets = sorted(p for p in paths if re.match(r"^signalsets/v3/[^/]+\.json$", p))
    years = sorted({int(m.group(1)) for p in paths
                    for m in [re.match(r"^tests/test_cases/(\d{4})/", p)] if m})
    wanted = signalsets + [p for p in ("generations.yaml",) if p in paths]
    os.makedirs(folder, exist_ok=True)
    blobs = {}

    def get(path: str) -> None:
        local = os.path.join(folder, safe_name(path))
        if old.get("blobs", {}).get(path) != paths[path] or not os.path.exists(local):
            data = fetch(f"{RAW}/{ORG}/{name}/{commit}/{urllib.parse.quote(path)}")
            with open(local, "wb") as f:
                f.write(data)
        blobs[path] = paths[path]

    for path in wanted:
        get(path)
    # The recorded answers are only needed where the make fallback may apply;
    # they are kept for every model without own signals, so a model added to
    # FALLBACK later has them without a new download.
    tests = []
    if is_vehicle_repo(name) and not has_commands(folder, signalsets):
        tests = sorted(p for p in paths if TEST_FILE.match(p))
        for path in tests:
            get(path)
    meta = {"name": name, "branch": repo["branch"], "pushed_at": repo["pushed_at"], "commit": commit,
            "signalsets": signalsets, "tests": tests, "blobs": blobs, "test_years": years,
            "complete": True}
    with open(meta_path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(meta, f, indent=1)
    return name, "downloaded"


def do_fetch() -> int:
    auth = token()
    if not auth:
        print("warning: no GitHub token (GH_TOKEN or gh auth token), the API allows 60 calls an hour",
              file=sys.stderr)
    os.makedirs(CACHE, exist_ok=True)
    repos = [r for r in list_repos(auth) if is_vehicle_repo(r["name"]) or is_make_repo(r["name"])]
    with open(os.path.join(CACHE, "repos.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(repos, f, indent=1)
    def one(repo: dict) -> tuple[str, str]:
        try:
            return fetch_repo(repo, auth)
        except Exception as e:  # one bad repository must not stop the rest
            return repo["name"], f"failed ({type(e).__name__}: {e})"

    counts: collections.Counter = collections.Counter()
    with concurrent.futures.ThreadPoolExecutor(max_workers=12) as pool:
        for name, what in pool.map(one, repos):
            if what.startswith("failed"):
                print(f"{name}: {what}", file=sys.stderr)
                what = "failed"
            counts[what] += 1
    print(f"{len(repos)} vehicle repositories: " + ", ".join(f"{n} {w}" for w, n in sorted(counts.items())))
    return 0


# ---------------------------------------------------------------------------
# Signals to Torque equations
# ---------------------------------------------------------------------------

MAX_BYTES = 26 + 26 * 26  # A .. ZZ

# OBDb unit -> unit shown. "ascii" (text) has no number and is skipped.
UNITS = {
    "ampereHours": "Ah", "amps": "A", "bars": "bar", "celsius": "°C", "centimeters": "cm",
    "coulombs": "C", "degrees": "°", "fahrenheit": "°F", "feet": "ft", "framesPerSecond": "fps",
    "gallons": "gal", "gallonsPerHour": "gal/h", "gigahertz": "GHz", "grams": "g", "gramsPerLiter": "g/l",
    "gramsPerSecond": "g/s", "gravity": "g", "hertz": "Hz", "hex": "", "hours": "h",
    "inches": "in", "inchPound": "in·lb", "joules": "J", "kelvin": "K", "kiloampereHours": "kAh",
    "kiloamps": "kA", "kilogramsPerHour": "kg/h", "kilohertz": "kHz", "kilojoules": "kJ",
    "kilometers": "km", "kilometersPerHour": "km/h", "kiloohms": "kΩ", "kilopascal": "kPa",
    "kilovolts": "kV", "kilowattHours": "kWh", "kilowattHoursPer100Kilometers": "kWh/100 km",
    "kilowattHoursPer100Miles": "kWh/100 mi", "kilowatts": "kW", "liters": "l",
    "litersPerHour": "l/h", "megahertz": "MHz", "megaohms": "MΩ", "meters": "m",
    "metersPerSecond": "m/s", "metersPerSecondSquared": "m/s²", "microhertz": "µHz",
    "microohms": "µΩ", "miles": "mi", "milesPerKilowattHour": "mi/kWh", "milesPerHour": "mph",
    "milliampereHours": "mAh", "milliamps": "mA", "milligramsPerDeciliter": "mg/dl",
    "milligramsPerStroke": "mg/stroke", "millihertz": "mHz", "millimeters": "mm",
    "milliohms": "mΩ", "milliseconds": "ms", "millivolts": "mV", "milliwatts": "mW",
    "minutes": "min", "nanohertz": "nHz", "newtonMeters": "Nm", "normal": "", "noyes": "",
    "offon": "", "ohms": "Ω", "onoff": "", "percent": "%", "poundFoot": "lb·ft", "psi": "psi",
    "radians": "rad", "rpm": "1/min", "scalar": "", "seconds": "s", "terahertz": "THz",
    "unknown": "", "volts": "V", "watts": "W", "yards": "yd", "yesno": "",
}

# OBDb suggested metric -> the short name the EV battery page looks for, with
# the unit it expects.
EV_METRICS = {
    "stateOfCharge": ("SOC", "percent"),
    "stateOfHealth": ("SOH", "percent"),
    "tractionBatteryVoltage": ("Batt V", "volts"),
    "tractionBatteryCurrent": ("Batt A", "amps"),
    "starterBatteryVoltage": ("12V", "volts"),
    # Not of OBDb, set by FIELD_FIXES.
    "lowestCellVoltage": ("Cell V min", "volts"),
    "highestCellVoltage": ("Cell V max", "volts"),
}
EV_PACK_METRICS = {"stateOfCharge", "stateOfHealth", "tractionBatteryVoltage",
                   "tractionBatteryCurrent", "tractionBatteryCapacity", "isCharging", "pluggedIn"}
# OBDb signals without a suggestedMetric whose name and unit say plainly
# which one it is ("High voltage battery state of charge", %; "Battery total
# voltage", V). The current of the BYD set and of the Atto 3's own set (the
# same field) counts as discharging when positive, as the EV page wants it:
# OVMS reads the same field of the Atto 3 into its battery current, which is
# positive on discharge
# (vehicle/OVMS.V3/components/vehicle_byd_atto3/src/vehicle_byd_atto3.cpp,
# MIT, commit 7470869a2db5). OBDb's own Sealion 6 set says nothing about the
# sign, so its current stays without a short name.
METRIC_BY_ID = {
    "BYD_HVBAT_ST_CHG": "stateOfCharge", "SEALION_HVBAT_ST_CHG": "stateOfCharge",
    "BYD_BAT_TOT_V": "tractionBatteryVoltage", "SEALION_BAT_TOT_V": "tractionBatteryVoltage",
    "BYD_BAT_TOT_CURRENT": "tractionBatteryCurrent",
    "ATTO3_BAT_TOT_V": "tractionBatteryVoltage", "ATTO3_BAT_TOT_CURRENT": "tractionBatteryCurrent",
}

EPSILON = sys.float_info.epsilon


class Skip(Exception):
    def __init__(self, reason: str):
        super().__init__(reason)
        self.reason = reason


def byte_name(index: int) -> str:
    if index < 26:
        return chr(65 + index)
    index -= 26
    return chr(65 + index // 26) + chr(65 + index % 26)


def number_text(value) -> str:
    """A number as the equation parser reads it: digits and a point, no exponent.
    Written from the shortest text that gives back the same double, so the
    parser (correctly rounded) gets exactly OBDb's value."""
    if isinstance(value, bool):
        raise Skip("number")
    if isinstance(value, int):
        return str(value)
    text = format(decimal.Decimal(repr(float(value))), "f")
    if "." in text:
        text = text.rstrip("0").rstrip(".")
    return text or "0"


def signed_text(value) -> str:
    text = number_text(value)
    return f"({text})" if text.startswith("-") else text


def raw_expression(bix: int, length: int, blsb: bool) -> str:
    """The unsigned field as an equation, the way OBDb's _extract_bits reads it.
    Bit 0 is the top bit of A; with blsb the bytes holding a value longer than
    8 bits are reversed first."""
    if length < 1 or bix < 0:
        raise Skip("format")
    first, last = bix // 8, (bix + length - 1) // 8
    start, count = bix // 8, (length + 7) // 8

    def source(i: int) -> int:
        if blsb and length > 8 and start <= i < start + count:
            return start + count - 1 - (i - start)
        return i

    indexes = [source(i) for i in range(first, last + 1)]
    if max(indexes) >= MAX_BYTES:
        raise Skip("too long")
    names = [byte_name(i) for i in indexes]
    keep = 8 - bix % 8  # bits of the first byte that belong to the value
    drop = 7 - (bix + length - 1) % 8  # bits of the last byte below it
    head = names[0]
    if len(names) == 1:
        if length == 1:
            return "{%s:%d}" % (head, drop)
        value = head if keep == 8 else f"({head}-(({head}>{keep})<{keep}))"
        return value if drop == 0 else f"({value}>{drop})"
    if len(names) > 5:
        raise Skip("too long")
    if keep == 8 and len(names) <= 4:
        joined = f"INT{8 * len(names)}({':'.join(names)})"
    else:
        if keep != 8:
            head = f"({head}-(({head}>{keep})<{keep}))"
        rest = names[1:]
        tail = rest[0] if len(rest) == 1 else f"INT{8 * len(rest)}({':'.join(rest)})"
        joined = f"(({head}<{8 * len(rest)})+{tail})"
    return joined if drop == 0 else f"({joined}>{drop})"


def scaled(raw: float, mul, div, add) -> float:
    return raw * mul / div + add


def formula_min(fmt: dict) -> dict:
    """The format with the lower end of its formula as min, where it names no
    min and the formula goes below 0 (see Conversion above). Otherwise the
    format as it is."""
    if "min" in fmt or "map" in fmt or "max" not in fmt or not fmt.get("div", 1):
        return fmt
    length = int(fmt.get("len", 0))
    if length <= 0:
        return fmt
    if fmt.get("sign", False):
        raw_low, raw_high = -(1 << (length - 1)), (1 << (length - 1)) - 1
    else:
        raw_low, raw_high = 0, (1 << length) - 1
    mul, div, add = fmt.get("mul", 1), fmt.get("div", 1), fmt.get("add", 0)
    low = min(scaled(raw_low, mul, div, add), scaled(raw_high, mul, div, add))
    if low >= 0:
        return fmt
    return dict(fmt, min=low)


def far_beyond(fmt: dict) -> tuple:
    """The results from which on a value is so far outside [min, max] that it
    is none: a quarter of the range away. The room is for limits that are a
    little too narrow (an engine torque of 106 %, a charge pressure actuator
    at 122 %); one byte of FF still falls out, as 127.5 of 100 % and 255 of
    200 km/h do. A temperature that starts at -40 has no room below: what lies
    there is the offset of an empty answer. None is colder than -47 C (the
    offsets -48, -50, -60 and -273 of an empty answer) or hotter than 1400.
    (None, None) where OBDb does not clamp either."""
    low, high = fmt.get("min", 0), fmt["max"]
    if high <= low:
        return None, None
    room = (high - low) / 4
    below, above = low - room, high + room
    if fmt.get("unit") in ("celsius", "fahrenheit"):
        cold, coldest, hottest = (-40, -47, 1400) if fmt["unit"] == "celsius" else (-40, -53, 2550)
        if low <= cold:
            below = low - abs(fmt.get("mul", 1) / (fmt.get("div", 1) or 1)) / 2
        below, above = max(below, coldest), min(above, hottest)
    return round(below, 6), round(above, 6)


def convert_signal(signal: dict) -> dict:
    """One OBDb signal as {name, equation, min, max, unit, metric}, or Skip."""
    fmt = formula_min(signal.get("fmt", {}))
    if "map" in fmt:
        raise Skip("enumeration")
    unit = fmt.get("unit", "")
    if unit == "ascii":
        raise Skip("ascii")
    if unit not in UNITS:
        raise Skip("unit")
    length = int(fmt["len"])
    bix = int(fmt.get("bix", 0))
    blsb = bool(fmt.get("blsb", False))
    sign = bool(fmt.get("sign", False))
    mul, div, add = fmt.get("mul", 1), fmt.get("div", 1), fmt.get("add", 0)
    low, high = fmt.get("min", 0), fmt["max"]
    if div == 0:
        raise Skip("format")
    raw = raw_expression(bix, length, blsb)
    if sign:
        if length in (8, 16, 24, 32):
            value = f"SIGNED{length if length != 8 else ''}({raw})"
        else:
            value = f"({raw}-BIT({raw}:{length - 1})*{2 ** length})"
        raw_low, raw_high = -(1 << (length - 1)), (1 << (length - 1)) - 1
    else:
        value = raw
        raw_low, raw_high = 0, (1 << length) - 1
    if mul != 1:
        value += "*" + signed_text(mul)
    if div != 1:
        value += "/" + signed_text(div)
    if add != 0:
        text = number_text(add)
        value += text if text.startswith("-") else "+" + text
    ends = sorted((scaled(raw_low, mul, div, add), scaled(raw_high, mul, div, add)))
    # A value on a null bound is "no value" in OBDb. The equation cannot say
    # that; the bounds the field can reach are kept next to it.
    null_low, null_high = fmt.get("nullmin"), fmt.get("nullmax")
    below, above = far_beyond(fmt)
    if below is not None:
        null_low = below if null_low is None else max(null_low, below)
        null_high = above if null_high is None else min(null_high, above)
    if null_low is not None and ends[0] > null_low + EPSILON:
        null_low = None
    if null_high is not None and ends[1] < null_high - EPSILON:
        null_high = None
    if (null_low is not None and ends[1] <= null_low + EPSILON) or \
            (null_high is not None and ends[0] >= null_high - EPSILON):
        raise Skip("no value")
    metric = ""
    suggested = signal.get("suggestedMetric") or METRIC_BY_ID.get(signal["id"], "")
    wanted = EV_METRICS.get(suggested)
    if wanted and wanted[1] == unit:
        metric = wanted[0]
    name = clean_text(signal.get("name") or signal["id"])
    return {"name": name, "equation": value, "min": number_text(low), "max": number_text(high),
            "unit": UNITS[unit], "metric": metric, "ev": suggested in EV_PACK_METRICS,
            "nullmin": "" if null_low is None else number_text(null_low),
            "nullmax": "" if null_high is None else number_text(null_high)}


def without_null(value: float, converted: dict):
    """The value as the app shows it: None on a null bound. The same
    comparison as crates/caruspex-record/src/custom_pids.rs (NoValue)."""
    low, high = converted["nullmin"], converted["nullmax"]
    if low and value <= float(low) + EPSILON or high and value >= float(high) - EPSILON:
        return None
    return value


def clean_text(text: str) -> str:
    text = text.replace(chr(0x2014), "-").replace(chr(0x2013), "-")
    return " ".join(text.replace("\t", " ").split())


# ---------------------------------------------------------------------------
# Self-check: OBDb's decoder against the equation, on many answers
# ---------------------------------------------------------------------------

def raw_value(fmt: dict, data: bytes) -> float:
    """The value of a field before any limit, as OBDb's decoder reads it."""
    start, length = fmt.get("bix", 0), fmt["len"]
    end = start + length
    if end > len(data) * 8:
        raise ValueError("not enough data")
    array = bytearray(data)
    if fmt.get("blsb", False) and length > 8:
        first = start // 8
        last = min(first + (length + 7) // 8, len(array))
        array[first:last] = bytearray(reversed(array[first:last]))
    raw = 0
    for i in range(start, end):
        if array[i // 8] & (1 << (7 - i % 8)):
            raw |= 1 << (end - i - 1)
    if fmt.get("sign", False) and raw & (1 << (length - 1)):
        raw -= 1 << length
    return raw * fmt.get("mul", 1) / fmt.get("div", 1) + fmt.get("add", 0)


def obdb_decode(fmt: dict, data: bytes):
    """OBDb's Scaling.decode_value (.schemas/python/can/signals.py), None for "no value"."""
    value = raw_value(fmt, data)
    low, high = fmt.get("min", 0), fmt["max"]
    if high > low:
        value = max(low, min(value, high))
    if fmt.get("nullmin") is not None and value <= fmt["nullmin"] + EPSILON:
        return None
    if fmt.get("nullmax") is not None and value >= fmt["nullmax"] - EPSILON:
        return None
    return value


def own_decode(fmt: dict, data: bytes):
    """What the app has to show: OBDb's value within the limits (with the
    lower one of formula_min), outside them the value itself or, far beyond,
    None."""
    fmt = formula_min(fmt)
    value, (below, above) = raw_value(fmt, data), far_beyond(fmt)
    if below is None:
        return obdb_decode(fmt, data)
    if value <= max(below, fmt.get("nullmin", below)) + EPSILON or \
            value >= min(above, fmt.get("nullmax", above)) - EPSILON:
        return None
    return obdb_decode(fmt, data) if fmt.get("min", 0) <= value <= fmt["max"] else value


class Equation:
    """The subset of crates/caruspex-record/src/custom_pids.rs this generator
    writes, evaluated the same way (same operations in the same order)."""

    FUNCTIONS = {"SIGNED": 1, "SIGNED16": 1, "SIGNED24": 1, "SIGNED32": 1, "INT16": 2,
                 "INT24": 3, "INT32": 4, "MIN": 2, "MAX": 2, "BIT": 2}

    def __init__(self, text: str):
        self.s, self.pos = text, 0
        self.tree = self.shift()
        if self.pos != len(self.s):
            raise ValueError(f"trailing text in {text}")

    def peek(self) -> str:
        return self.s[self.pos] if self.pos < len(self.s) else ""

    def shift(self):
        left = self.sum()
        while self.peek() in ("<", ">"):
            op = self.s[self.pos]
            self.pos += 1
            left = (op, left, self.sum())
        return left

    def sum(self):
        left = self.product()
        while self.peek() in ("+", "-"):
            op = self.s[self.pos]
            self.pos += 1
            left = (op, left, self.product())
        return left

    def product(self):
        left = self.unary()
        while self.peek() in ("*", "/"):
            op = self.s[self.pos]
            self.pos += 1
            left = (op, left, self.unary())
        return left

    def unary(self):
        if self.peek() == "-":
            self.pos += 1
            return ("neg", self.unary())
        return self.primary()

    def primary(self):
        m = re.compile(r"[0-9.]+|[A-Z]+[0-9]*|[(){}:]").match(self.s, self.pos)
        if not m:
            raise ValueError(f"bad equation {self.s}")
        token = m.group(0)
        self.pos = m.end()
        if token == "(":
            inner = self.shift()
            self.expect(")")
            return inner
        if token == "{":
            byte = self.primary()
            self.expect(":")
            bit = self.primary()
            self.expect("}")
            return ("BIT", byte, bit)
        if token[0].isdigit() or token[0] == ".":
            return ("num", float(token))
        if token in self.FUNCTIONS:
            self.expect("(")
            args = [self.shift()]
            while self.peek() == ":":
                self.pos += 1
                args.append(self.shift())
            self.expect(")")
            if len(args) != self.FUNCTIONS[token]:
                raise ValueError(f"{token} takes {self.FUNCTIONS[token]} arguments")
            return (token, *args)
        index = ord(token[0]) - 65 if len(token) == 1 else 26 + (ord(token[0]) - 65) * 26 + ord(token[1]) - 65
        return ("byte", index)

    def expect(self, char: str) -> None:
        if self.peek() != char:
            raise ValueError(f"expected {char} in {self.s}")
        self.pos += 1

    def evaluate(self, data: bytes) -> float:
        return self.eval(self.tree, data)

    def eval(self, node, data: bytes) -> float:
        op = node[0]
        if op == "num":
            return node[1]
        if op == "byte":
            return float(data[node[1]])
        if op == "neg":
            return -self.eval(node[1], data)
        if op.startswith("SIGNED"):
            bits = int(op[6:] or 8)
            raw = int(self.eval(node[1], data)) & ((1 << bits) - 1)
            return float(raw) - 2.0 ** bits if raw >= 1 << (bits - 1) else float(raw)
        if op.startswith("INT"):
            total = 0.0
            for arg in node[1:]:
                total = total * 256.0 + float(int(self.eval(arg, data)) & 0xFF)
            return total
        a, b = self.eval(node[1], data), self.eval(node[2], data)
        if op == "+":
            return a + b
        if op == "-":
            return a - b
        if op == "*":
            return a * b
        if op == "/":
            return a / b
        if op == "<":
            return float(int(a)) * 2.0 ** int(b)
        if op == ">":
            return math.floor(float(int(a)) * 2.0 ** -int(b))
        if op == "MIN":
            return min(a, b)
        if op == "MAX":
            return max(a, b)
        if op == "BIT":
            return float((int(a) >> int(b)) & 1)
        raise ValueError(op)


def beyond_double(fmt: dict) -> bool:
    """Whether raw * mul can leave the whole numbers a double holds exactly."""
    length, mul = int(fmt["len"]), fmt.get("mul", 1)
    raw = (1 << (length - 1)) if fmt.get("sign", False) else (1 << length) - 1
    return abs(raw * mul) > 2 ** 53


def check_signal(fmt: dict, converted: dict, seed: int) -> None:
    """Raises if the equation and OBDb's decoder disagree on some answer,
    also on whether there is a value at all (own_decode: with the lower bound
    of formula_min and without the clamping)."""
    equation = converted["equation"]
    eq = Equation(equation)
    size = (fmt.get("bix", 0) + fmt["len"] + 7) // 8 + 8
    rng = random.Random(seed)
    answers = [bytes(size), bytes([0xFF] * size)]
    answers += [bytes(rng.randrange(256) for _ in range(size)) for _ in range(6)]
    for data in answers:
        expected, actual = own_decode(fmt, data), without_null(eq.evaluate(data), converted)
        if expected != actual:
            raise SystemExit(f"error: {equation} gives {actual}, OBDb {expected} for {data.hex()} ({fmt})")


# ---------------------------------------------------------------------------
# Commands: addresses and requests
# ---------------------------------------------------------------------------

# Makes whose engine values behind the extended diagnostic session are
# taken: the Volkswagen group diesels (soot mass measured, distance and time
# since the last regeneration). The app reads them in that session only from
# the engine control unit and only with the services its allow list knows
# (caruspex_protocols::session_request_allowed).
SESSION_MAKES = ("Audi", "Volkswagen", "VW", "Seat", "SEAT", "Skoda", "Cupra", "Porsche", "Bentley",
                 "Lamborghini")

# The same for the engine of these Fiats at DA10: 43 values, most about the
# particulate filter. The repository of the whole make has them too, but marks
# every one of them untested.
SESSION_FIATS = ("FIAT-500", "FIAT-500X", "FIAT-Panda", "FIAT-Fastback")

# Three units of the Porsche Taycan: battery management, charger and the
# rear axle lock. Current, coolant and module temperatures and the highest and
# lowest cell come from there only in that session. The climate control (746)
# has one such value too, without a recorded answer: left out.
SESSION_UNITS = {"Porsche-Taycan": {("7E5", "7ED"), ("744", "7AE"), ("71E", "788")}}


def command_session(repo: str, cmd: dict) -> str:
    """The diagnostic session a command needs: "" for the default one,
    "03" for the extended session of a Volkswagen group or Fiat engine or
    of the units of SESSION_UNITS, or Skip."""
    if "din" not in cmd and "dout" not in cmd:
        return ""
    make, _ = split_repo(repo)
    service = next(iter(cmd["cmd"]), "")
    unit = cmd["hdr"].upper(), cmd.get("rax", "").upper()
    engine = (make in SESSION_MAKES and unit in (("7E0", ""), ("7E0", "7E8"))
              or repo in SESSION_FIATS and unit == ("DA10", "10")
              or unit in SESSION_UNITS.get(repo, ()))
    if (engine and str(cmd.get("din", "")).upper() == "03" and "dout" not in cmd
            and service == "22" and "eax" not in cmd):
        return "03"
    raise Skip("session")


def known_responses(commands: list[dict]) -> dict[tuple, str]:
    """Volvo, Polestar and Lotus answer on ids that do not follow from the
    request (1DD01630 on 1EC60E80). A command that names none gets the one the
    other commands of the same control unit name, when they agree."""
    known = collections.defaultdict(set)
    for cmd in commands:
        if str(cmd.get("pri", "")).upper() == "1D" and cmd.get("rax"):
            known[cmd["pri"], cmd["hdr"], cmd.get("tst")].add(cmd["rax"])
    return {unit: next(iter(ids)) for unit, ids in known.items() if len(ids) == 1}


def extended_address(cmd: dict) -> tuple[str, str]:
    """(response, target and tester) of a command with an address byte in
    front of every frame, or Skip: ("612", "12F1") for the BMW unit 12,
    ("758", "2A2A") for Toyota's unit 2A at 750."""
    hdr, rax, target = cmd["hdr"].upper(), cmd.get("rax", "").upper(), cmd["eax"].upper()
    if not re.match(r"^[0-9A-F]{3}$", hdr) or not re.match(r"^[0-9A-F]{2}$", target):
        raise Skip("extended")
    if hdr == "6F1":
        response, tester = "6" + target, cmd.get("tst", "F1").upper()
    else:
        response, tester = f"{int(hdr, 16) + 8:03X}", cmd.get("tst", target).upper()
    if rax and rax != response:
        raise Skip("extended")
    return response, target + tester


def command_address(cmd: dict) -> tuple[str, str, str, str]:
    """(request, header, response, target and tester) in Caruspex form, or
    Skip. The last one is empty without extended addressing. The session
    (din, dout) is checked by command_session."""
    if cmd.get("proto") in ("9141-2", "14230") or "baud" in cmd or "init" in cmd:
        raise Skip("k-line")
    service, = cmd["cmd"].keys()
    pid = cmd["cmd"][service].upper()
    if service not in ("01", "21", "22") or not re.match(r"^[0-9A-F]+$", pid):
        raise Skip("format")
    request = service + pid
    if "eax" in cmd:
        if service == "01":
            raise Skip("format")
        response, target = extended_address(cmd)
        return request, cmd["hdr"].upper(), response, target
    hdr = cmd["hdr"].upper()
    rax = cmd.get("rax", "").upper()
    if not re.match(r"^[0-9A-F]+$", hdr + rax):
        raise Skip("format")
    if len(hdr) == 3:
        if hdr == "7DF":
            if not rax:
                return request, "", "", ""
            if not re.match(r"^7E[89A-F]$", rax):
                raise Skip("functional")
            return request, hdr, rax, ""
        if rax and len(rax) != 3:
            raise Skip("format")
        return request, hdr, rax, ""
    if len(hdr) != 4:
        raise Skip("format")
    priority = int(cmd.get("pri", "18"), 16)
    header = f"{priority:02X}{hdr}{cmd.get('tst', 'F1').upper()}"
    if hdr == "DB33":
        if rax:
            raise Skip("functional")
        return request, "", "", ""
    if not rax:
        return request, header, "", ""
    value = int(rax, 16)
    if len(rax) > 6:
        response = value & 0x1FFFFFFF
    elif value <= 0xFF:
        response = ((priority & 0x1F) << 24) | 0x00DAF100 | value
    else:
        response = (priority << 24) | (value & 0xFFFFFF)
    return request, header, f"{response:08X}", ""


# ---------------------------------------------------------------------------
# Model years
# ---------------------------------------------------------------------------

def filter_matches(f: dict | None, year: int) -> bool:
    """OBDb's Filter.matches, including its quirks (from >= to wraps)."""
    if f is None:
        return True
    lo, hi, years = f.get("from"), f.get("to"), f.get("years") or None
    if lo is not None and hi is not None:
        if lo < hi:
            if lo <= year <= hi:
                return True
        elif year >= lo or year <= hi:
            return True
    elif hi is not None:
        if year <= hi:
            return True
    elif lo is not None:
        if year >= lo:
            return True
    return bool(years) and year in years


def filter_years(f: dict | None) -> list[int]:
    if not f:
        return []
    out = [y for y in (f.get("from"), f.get("to")) if y is not None]
    return out + list(f.get("years") or [])


def generations(text: str) -> list[tuple[int | None, int | None]]:
    """(start, end) of each entry under "generations:", end None while built."""
    out: list[list] = []
    inside = False
    for line in text.splitlines():
        if line and not line[0].isspace():
            inside = line.startswith("generations:")
            continue
        stripped = line.strip()
        if not inside:
            continue
        if stripped.startswith("- "):
            out.append([None, None])
            stripped = stripped[2:].strip()
        m = re.match(r"^(start_year|end_year):\s*(\d{4})\s*$", stripped)
        if m and out:
            out[-1][0 if m.group(1) == "start_year" else 1] = int(m.group(2))
    return [(a, b) for a, b in out]


def signalset_years(path: str) -> tuple[int, int] | None:
    m = re.match(r"^signalsets/v3/(\d{4})-(\d{4})\.json$", path)
    return (int(m.group(1)), int(m.group(2))) if m else None


# ---------------------------------------------------------------------------
# Makes, models and the vehicle catalog
# ---------------------------------------------------------------------------

# Makes written with a hyphen in OBDb repository names.
MULTI_WORD_MAKES = ("Alfa-Romeo", "Aston-Martin", "Land-Rover", "Mercedes-Benz", "Rolls-Royce")
# OBDb make -> brands of the catalog (first one for display).
MAKE_BRANDS = {
    "VW": ["Volkswagen"], "FIAT": ["Fiat"], "INFINITI": ["Infiniti"], "MINI": ["Mini"],
    "smart": ["Smart"], "Citroen": ["Citroën"], "Seat": ["SEAT"], "Skoda": ["Škoda"],
    "VauxhallOpel": ["Opel", "Vauxhall"], "Vauxhall": ["Vauxhall", "Opel"],
    "Alfa-Romeo": ["Alfa Romeo"], "Aston-Martin": ["Aston Martin"], "Land-Rover": ["Land Rover"],
    "DongFeng": ["Dongfeng"],
}
# Words dropped from a model name when nothing else matched.
MODEL_SUFFIXES = ("plug in hybrid", "plugin hybrid", "hybrid", "phev", "hev", "electric", "ev",
                  "e", "class", "prime", "recharge", "energi", "limited", "cargo", "wagon",
                  "convertible", "tourer", "gli")


def fold(text: str) -> str:
    text = unicodedata.normalize("NFKD", text)
    return "".join(c for c in text.lower() if c.isalnum() and not unicodedata.combining(c))


def split_repo(name: str) -> tuple[str, str]:
    for make in MULTI_WORD_MAKES:
        if name.startswith(make + "-"):
            return make, name[len(make) + 1:]
    make, _, model = name.partition("-")
    return make, model


def display_model(model: str) -> str:
    parts = model.split("-")
    out = parts[0]
    for prev, part in zip(parts, parts[1:]):
        keep = (len(prev) <= 2 and prev.isalpha()) or (len(part) == 1 and part.isalpha())
        out += ("-" if keep else " ") + part
    return out


def load_catalog() -> dict[str, list[tuple[str, list[str]]]]:
    """Brand -> [(model, [aliases of its generations])]."""
    catalog: dict[str, dict[str, list[str]]] = collections.defaultdict(dict)
    for path in sorted(os.listdir(VEHICLES)):
        if not path.endswith(".csv") or path == "brands.csv":
            continue
        text = io.open(os.path.join(VEHICLES, path), encoding="utf-8-sig").read()
        lines = [line for line in text.splitlines() if line.strip() and not line.startswith("#")]
        for row in csv.DictReader(lines):
            aliases = catalog[row["brand"]].setdefault(row["model"], [])
            aliases += [a for a in row.get("aliases", "").split("|") if a.strip()]
    return {b: sorted(m.items()) for b, m in catalog.items()}


def load_aliases() -> dict[str, list[tuple[str, str]]]:
    out: dict[str, list[tuple[str, str]]] = collections.defaultdict(list)
    if not os.path.exists(ALIASES):
        return out
    text = io.open(ALIASES, encoding="utf-8-sig").read()
    lines = [line for line in text.splitlines() if line.strip() and not line.startswith("#")]
    for row in csv.DictReader(lines):
        out[row["repo"]].append((row["brand"], row["model"]))
    return out


def match_catalog(repo: str, make: str, model: str, catalog: dict,
                  aliases: dict) -> list[tuple[str, str]]:
    """(catalog brand, catalog model) pairs the repository stands for."""
    if repo in aliases:
        pairs = aliases[repo]
        for brand, cat_model in pairs:
            if cat_model != "-" and cat_model not in dict(catalog.get(brand, [])):
                raise SystemExit(f"error: {ALIASES}: {brand} {cat_model} is not in the catalog")
        return [(b, m) for b, m in pairs if m != "-"]
    brands = MAKE_BRANDS.get(make) or [b for b in catalog if fold(b) == fold(make)]
    # The name as it is, then without trim and drive words at the end
    # ("Camry Hybrid", "Sierra 2500HD" -> "Camry", "Sierra").
    words = model.lower().replace("-", " ").split()
    candidates = [" ".join(words)]
    while len(words) > 1:
        if words[-1] in MODEL_SUFFIXES or " ".join(words[-2:]) in MODEL_SUFFIXES:
            words = words[:-1]
        elif any(ch.isdigit() for ch in words[-1]) and len("".join(words[:-1])) >= 2:
            words = words[:-1]
        else:
            break
        candidates.append(" ".join(words))
    out = []
    for brand in brands:
        models = catalog.get(brand, [])
        for want in candidates:
            hits = [m for m, _ in models if m.lower().replace("-", " ") == want]
            if not hits:
                hits = [m for m, _ in models if fold(m) == fold(want)]
            if not hits:
                hits = sorted({m for m, al in models if any(fold(a) == fold(want) for a in al)})
            if len(hits) == 1:
                out.append((brand, hits[0]))
                break
    return out


# ---------------------------------------------------------------------------
# Conversion
# ---------------------------------------------------------------------------

# Units with 29-bit addresses (hdr DAxx) that OBDb names for every model year.
# Its recorded answers of them start in 2021 at both cars, and the X-Trail has
# that year in OBDb; before, a Qashqai offered high voltage and e-POWER values.
FROM_YEAR_29_BIT = {"Nissan-Qashqai": 2021, "Nissan-Rogue": 2021}


def load_left_out() -> dict[str, dict[str, str]]:
    """repository -> signal id or * -> why data/obdb/left-out.csv leaves it out."""
    left: dict[str, dict[str, str]] = {}
    with open(LEFT_OUT, encoding="utf-8") as f:
        for row in csv.DictReader(line for line in f if not line.startswith("#")):
            left.setdefault(row["repo"], {}).update(dict.fromkeys(row["signals"].split(), row["reason"]))
    return left


def drop_left_out(name: str, sets: dict, left: dict[str, str]) -> int:
    """Takes the signals of left-out.csv out of the signal sets of a
    repository and says how many there were."""
    found: set[str] = set()
    dropped = 0
    for data in sets.values():
        kept = []
        for command in data.get("commands") or []:
            signals = [s for s in command.get("signals", []) if "*" not in left and s["id"] not in left]
            gone = len(command.get("signals", [])) - len(signals)
            dropped += gone
            found.update(s["id"] for s in command.get("signals", []))
            if signals or not gone:
                kept.append({**command, "signals": signals} if gone else command)
        data["commands"] = kept
    stale = sorted(set(left) - {"*"} - found)
    if stale or not dropped:
        raise SystemExit(f"error: {name} no longer has {stale[:5]}, check its lines in {LEFT_OUT}")
    return dropped


def name_volkswagen_unit(command: dict) -> None:
    """The units of the Volkswagen group with 29 bit are asked at 17FC00xx and
    answer at 17FE00xx, xx is the unit (evDash and id3esp32obd2 ask and hear
    them that way, etron-gt-obd-reference says so for all). OBDb leaves the
    unit out of the request of some commands, which then went to F1, although
    its recorded answers come from 17FE0076. It also expects the answers of
    the drive unit 7C from the battery 7B, and no recording has one."""
    unit = (command.get("tst") or command.get("rax", "")[-2:]).upper()
    if command["hdr"].upper() == "FC00" and unit:
        command.update(pri="17", tst=unit, rax=f"FE00{unit}")


def load_repo(name: str) -> dict | None:
    folder = os.path.join(CACHE, name)
    meta_path = os.path.join(folder, "meta.json")
    if not os.path.exists(meta_path):
        return None
    meta = json.load(open(meta_path, encoding="utf-8"))
    sets = {}
    for path in meta["signalsets"]:
        sets[path] = json.load(io.open(os.path.join(folder, safe_name(path)), encoding="utf-8"))
        for command in sets[path].get("commands") or []:
            if name in FROM_YEAR_29_BIT and command["hdr"].startswith("D") and not command.get("filter"):
                command["filter"] = {"from": FROM_YEAR_29_BIT[name]}
        for repo, header, requests, year, was, now in FROM_YEAR_FMT:
            if repo != name:
                continue
            later, seen = [], set()
            for command in sets[path]["commands"]:
                request = "".join(f"{k}{v}" for k, v in command["cmd"].items())
                if command["hdr"] != header or request not in requests or command.get("filter") \
                        or [s["fmt"] for s in command["signals"]] != [was]:
                    continue
                seen.add(request)
                later.append({**command, "filter": {"from": year},
                              "signals": [{**command["signals"][0], "fmt": now}]})
                command["filter"] = {"to": year - 1}
            if seen != requests:
                raise SystemExit(f"error: FROM_YEAR_FMT of {name} misses {sorted(requests - seen)[:3]}")
            sets[path]["commands"] += later
        if any(key[0] == name for key in COMMAND_YEARS):
            kept = []
            for command in sets[path]["commands"]:
                key = (name, command["hdr"], "".join(f"{k}{v}" for k, v in command["cmd"].items()))
                if key in COMMAND_YEARS:
                    if COMMAND_YEARS[key] is None:
                        continue
                    command["filter"] = COMMAND_YEARS[key]
                kept.append(command)
            sets[path]["commands"] = kept
        fixes = {key[1:] for key in COMMAND_FIXES if key[0] == name}
        if fixes:
            kept, seen = [], set()
            for command in sets[path]["commands"]:
                key = command["hdr"], "".join(f"{k}{v}" for k, v in command["cmd"].items())
                if key in fixes:
                    seen.add(key)
                    if COMMAND_FIXES[(name, *key)] is None:
                        continue
                    command.update(COMMAND_FIXES[(name, *key)])
                kept.append(command)
            if seen != fixes:
                raise SystemExit(f"error: COMMAND_FIXES of {name} misses {sorted(fixes - seen)[:3]}")
            sets[path]["commands"] = kept
        for command in sets[path].get("commands") or []:
            name_volkswagen_unit(command)
    gens_path = os.path.join(folder, "generations.yaml")
    gens = generations(io.open(gens_path, encoding="utf-8").read()) if os.path.exists(gens_path) else []
    return {"name": name, "sets": sets, "generations": gens, "test_years": meta["test_years"],
            "commit": meta.get("commit", ""),
            # Read only where they are used, so an odd file elsewhere cannot stop the run.
            "tests": load_tests(folder, meta.get("tests", [])) if name in FALLBACK else {}}


# ---------------------------------------------------------------------------
# Make fallback: recorded answers of the model confirm the make set
# ---------------------------------------------------------------------------

def yaml_scalar(text: str):
    text = text.strip()
    if text in ("[]", "{}"):
        return [] if text == "[]" else {}
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "'\"":
        return text[1:-1]
    return text


def yaml_block(lines: list[tuple[int, str]], i: int, indent: int):
    """The block style subset OBDb writes its test cases in: mappings,
    sequences and plain or quoted scalars. Returns (value, next line)."""
    if i < len(lines) and lines[i][0] == indent and (lines[i][1] == "-" or lines[i][1].startswith("- ")):
        items = []
        while i < len(lines) and lines[i][0] == indent and (lines[i][1] == "-" or lines[i][1].startswith("- ")):
            rest = lines[i][1][1:].strip()
            if not rest:
                value, i = yaml_block(lines, i + 1, lines[i + 1][0]) if i + 1 < len(lines) else (None, i + 1)
            elif re.match(r"^[^'\"\s][^:]*:(\s|$)", rest):
                # "- key: value" opens a mapping two columns further in.
                lines[i] = (indent + 2, rest)
                value, i = yaml_block(lines, i, indent + 2)
            else:
                value, i = yaml_scalar(rest), i + 1
            items.append(value)
        return items, i
    out: dict = {}
    while i < len(lines) and lines[i][0] == indent:
        m = re.match(r"^(\"[^\"]*\"|'[^']*'|[^:]+):(?:\s+(.*))?$", lines[i][1])
        if not m:
            raise ValueError(f"unexpected line {lines[i][1]!r}")
        key, rest = yaml_scalar(m.group(1)), (m.group(2) or "").strip()
        i += 1
        if re.match(r"^[|>][+-]?$", rest):
            # A block scalar: the CAN frames of an answer, one per line.
            block = []
            while i < len(lines) and lines[i][0] > indent:
                block.append(lines[i][1])
                i += 1
            out[key] = ("\n" if rest[0] == "|" else " ").join(block)
        elif rest:
            out[key] = yaml_scalar(rest)
        elif i < len(lines) and (lines[i][0] > indent or (lines[i][0] == indent and lines[i][1].startswith("- "))):
            out[key], i = yaml_block(lines, i, lines[i][0])
        else:
            out[key] = None
    return out, i


def parse_yaml(text: str):
    lines = []
    for raw in text.splitlines():
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        lines.append((len(raw) - len(raw.lstrip(" ")), raw.strip()))
    if not lines:
        return {}
    value, end = yaml_block(lines, 0, lines[0][0])
    if end != len(lines):
        raise ValueError(f"unexpected line {lines[end][1]!r}")
    return value


def load_tests(folder: str, paths: list[str]) -> dict[str, list[tuple[int, list[str], dict]]]:
    """Command id -> [(model year, CAN frames, expected values)] of the
    recorded answers in tests/test_cases/<year>/commands/."""
    out: dict[str, list] = collections.defaultdict(list)
    for path in paths:
        year = int(path.split("/")[2])
        try:
            data = parse_yaml(io.open(os.path.join(folder, safe_name(path)), encoding="utf-8").read())
        except (ValueError, UnicodeDecodeError) as e:
            raise SystemExit(f"error: {folder} {path}: {e}")
        if not isinstance(data, dict):
            continue
        ident = str(data.get("command_id") or os.path.basename(path)[:-5])
        for case in data.get("test_cases") or []:
            if not isinstance(case, dict) or not isinstance(case.get("expected_values"), dict):
                continue
            response = case.get("response")
            frames = response if isinstance(response, list) else str(response or "").split()
            out[ident].append((year, [str(f) for f in frames], case["expected_values"]))
    return out


def obdb_command_id(cmd: dict) -> str:
    """The id OBDb's Command.from_json gives a command (.schemas/python/can/signals.py)."""
    service, = cmd["cmd"].keys()
    value = int(cmd["cmd"][service], 16)
    ident = cmd["hdr"] + ("." + cmd["rax"] if cmd.get("rax") else "")
    ident += "." + service + (f"{value:04X}" if service == "22" else f"{value:02X}")
    parts = []
    for key, label in (("tmo", "t"), ("eax", "e"), ("tst", "ta")):
        if cmd.get(key) and int(cmd[key], 16):
            parts.append(f"{label}={int(cmd[key], 16):02X}")
    if cmd.get("fcm1"):
        parts.append("fc=1")
    if cmd.get("proto") == "iso9141_2":
        parts.append("p=9141-2")
    if cmd.get("pri") and int(cmd["pri"], 16):
        parts.append(f"c={int(cmd['pri'], 16):02X}")
    f = cmd.get("filter")
    if f:
        text = []
        lo, hi = f.get("from"), f.get("to")
        if lo is not None and hi is not None and lo < hi:
            text.append(f"{lo}-{hi}")
        else:
            if lo is not None:
                text.append(f"{lo}-")
            if hi is not None:
                text.append(f"-{hi}")
        text += [str(y) for y in sorted(f.get("years") or [])]
        parts.append("f=" + ";".join(text))
    for key, label in (("din", "din"), ("dout", "dout")):
        if key in cmd:
            parts.append(f"{label}={int(cmd[key], 16):02X}")
    if "baud" in cmd:
        parts.append(f"b={cmd['baud']}")
    return ident + ("|" + ",".join(parts) if parts else "")


def field_key(signal: dict) -> tuple:
    fmt = signal.get("fmt", {})
    return (fmt.get("bix", 0), fmt.get("len"), bool(fmt.get("blsb")), bool(fmt.get("sign")),
            fmt.get("mul", 1), fmt.get("div", 1), fmt.get("add", 0), fmt.get("unit", ""),
            json.dumps(fmt.get("map"), sort_keys=True))


def fallback_ambiguous(signals: list[dict]) -> bool:
    """True when the merged make set reads the same bits of an answer in two
    ways (another scaling, unit or position), because the models it was
    merged from disagree about this command. Recorded answers cannot say
    which reading is right for the model, so the command stays out."""
    for i, a in enumerate(signals):
        for b in signals[i + 1:]:
            fa, fb = a.get("fmt", {}), b.get("fmt", {})
            a0, b0 = fa.get("bix", 0), fb.get("bix", 0)
            if a0 < b0 + fb.get("len", 0) and b0 < a0 + fa.get("len", 0) and field_key(a) != field_key(b):
                return True
    return False


def confirmed_by_tests(signal: dict, request: str, cases: list) -> bool:
    """True when the recorded answers give this signal's value and OBDb's
    decoder gives that value on every one of them."""
    seen = False
    for _, frames, expected in cases:
        if signal["id"] not in expected:
            continue
        try:
            want = float(expected[signal["id"]])
            data = bytes.fromhex(reassemble(frames, request))
            got = obdb_decode(signal["fmt"], data)
        except (ValueError, TypeError, IndexError):
            return False
        if got is None or abs(got - want) >= 1e-5:
            return False
        seen = True
    return seen


def command_key(cmd: dict) -> tuple:
    return (cmd["hdr"].upper(), cmd.get("rax", "").upper(), cmd.get("eax", ""), cmd.get("tst", ""),
            cmd.get("pri", ""), json.dumps(cmd["cmd"], sort_keys=True).upper())


# Repositories that hold recorded answers of an older car of another make
# under the same name. The Corsa-e and the Mokka of OBDb ask only the units of
# the PSA platform (6A2, 6A6, 6A8, 6A9, 6B4); their generations.yaml starts
# the Corsa-e in 2020 and the Mokka B in 2020 (Mokka A and X, 2012 to 2019,
# were GM cars). Their recorded answers before 2020 are standard values at
# 7E0 only, of the GM cars. Without this the packs would be offered for a
# Corsa D or a Mokka X.
#
# The Acura ZDX has one recorded car, an electric one of 2024; its values are
# those of the battery. generations.yaml lists only the petrol car of 2010.
# The GR Supra is on sale in Europe since 2019; OBDb counts US model years, from
# 2020, and also lists the Supra of 1993 to 2002, which has nothing of BMW.
#
# The Astra has one recorded car with values of the maker, one of 2019 (commit
# bb9b9e29b83d, 204 commands). That is the Astra K; OBDb gives the values to
# all cars from 2009 to 2022. The K came out late in 2015 and was followed in
# 2021 by a car with the electronics of Peugeot, so the pack covers 2016 to
# 2021. What only the Cruze, the Peugeot 308 or a forum says is in left-out.csv.
FIRST_YEAR = {"VauxhallOpel-Astra": 2016, "VauxhallOpel-Corsa-e": 2020, "VauxhallOpel-Mokka": 2020, "Acura-ZDX": 2024,
              "Toyota-GR-Supra": 2019}
END_YEAR = {"VauxhallOpel-Astra": 2021}

# The OBD-II socket is required in the USA from model year 1996 on. OBDb lists
# all generations of a model, the Fiat 500 from 1957 on.
SOCKET_YEAR = 1996
# The newest model year on sale. Filters of OBDb name later years ("from 2028")
# to say "not checked yet", and one is a typing error (20232, Lexus RX).
LAST_YEAR = 2027


def repo_years(repo: dict) -> dict:
    """The repository with the years that can be true."""
    first = max(SOCKET_YEAR, FIRST_YEAR.get(repo["name"], 0))
    gens = repo["generations"]
    # An answer from more than one year before the first generation is filed
    # under a wrong year or comes from another car: a Mustang Mach-E of 2007.
    # One year is left for cars that came earlier in another country.
    known = min((a for a, _ in gens if a), default=0) - 1
    if repo["name"] in FIRST_YEAR:
        known = first
    return {**repo,
            "test_years": [y for y in repo["test_years"] if max(first, known) <= y <= LAST_YEAR],
            "generations": [(max(a, first) if a else a, b) for a, b in gens
                            if b is None or b >= first]}


def year_segments(repo: dict) -> tuple[list[tuple[int, int, tuple]], set]:
    """[(from, to, commands)], 0 = open end; commands are (path, index) in file order."""
    repo = repo_years(repo)
    sets = repo["sets"]
    default = "signalsets/v3/default.json"
    special = {p: signalset_years(p) for p in sets if p != default}
    starts = [a for a, _ in repo["generations"] if a]
    ends = [b for _, b in repo["generations"] if b]
    open_high = not repo["generations"] or any(b is None for _, b in repo["generations"])
    known = starts + ends + list(repo["test_years"])
    if repo["name"] in FIRST_YEAR:
        known.append(FIRST_YEAR[repo["name"]])
    bounds = []
    for path, data in sets.items():
        for cmd in data.get("commands", []):
            bounds += filter_years(cmd.get("filter"))
        if special.get(path):
            bounds += [y for y in special[path] if y]
    if known:
        lo, hi = min(known), max(known)
        open_low = False
    elif bounds:
        lo, hi = min(bounds) - 1, max(bounds)
        open_low = True
    else:
        lo = hi = 0
        open_low = True
    top = min(max([hi] + [b + 1 for b in bounds]), LAST_YEAR) if open_high else hi
    if repo["name"] in END_YEAR:
        top, open_high = END_YEAR[repo["name"]], False

    def commands_for(year: int) -> tuple:
        path = default if default in sets else sorted(sets)[0]
        for p, span in special.items():
            if span and span[0] <= year <= span[1]:
                path = p
                break
        chosen: dict[tuple, tuple] = {}
        for index, cmd in enumerate(sets[path].get("commands", [])):
            if filter_matches(cmd.get("filter"), year):
                chosen.pop(command_key(cmd), None)
                chosen[command_key(cmd)] = (path, index)
        return tuple(sorted(chosen.values(), key=lambda pi: pi[1]))

    segments: list[list] = []
    for year in range(lo, top + 1):
        commands = commands_for(year)
        if segments and segments[-1][2] == commands:
            segments[-1][1] = year
        else:
            segments.append([year, year, commands])
    if segments:
        if open_low:
            segments[0][0] = 0
        if open_high:
            segments[-1][1] = 0
    if lo == 0 and hi == 0:
        segments = [[0, 0, commands_for(0)]]
    used = {c for s in segments for c in s[2]}
    return [(a, b, c) for a, b, c in segments if c], used


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", fold_keep(text)).strip("-")


def fold_keep(text: str) -> str:
    text = unicodedata.normalize("NFKD", text)
    return "".join(c for c in text.lower() if not unicodedata.combining(c))


def pack_id(repo: str, start: int, end: int, single: bool) -> str:
    base = "obdb-" + slug(repo)
    if single and not start and not end:
        return base
    return f"{base}-{start or 'x'}-{end or 'x'}"


def tsv(*cells) -> str:
    for c in cells:
        if "\t" in str(c) or "\n" in str(c):
            raise SystemExit(f"error: tab or line break in {c!r}")
    return "\t".join(str(c) for c in cells)


def untested(cmd: dict, start: int, end: int) -> bool:
    """Whether OBDb says that no car has confirmed the command in the model
    years start to end (0: open). A filter that leaves out some of the years
    says that a car of the same pack did confirm it."""
    if cmd.get("dbg"):
        return True
    if not cmd.get("dbgfilter"):
        return False
    years = range(start or 1996, (end or max(LAST_YEAR, start)) + 1)
    return all(filter_matches(cmd["dbgfilter"], year) for year in years)


def convert(stats: collections.Counter, unmatched: list, check: bool = True,
            sources: dict | None = None) -> list[str]:
    repos = json.load(open(os.path.join(CACHE, "repos.json"), encoding="utf-8"))
    catalog = load_catalog()
    aliases = load_aliases()
    makes = {entry["name"].lower(): entry["name"] for entry in repos if is_make_repo(entry["name"])}
    seen_fixes: set[tuple[str, str, str]] = set()
    seen_repo_fixes: set[int] = set()
    seen_impossible: set[tuple] = set()
    left_out = load_left_out()
    lines: list[str] = []
    for entry in repos:
        name = entry["name"]
        if name in MULTI_WORD_MAKES or not is_vehicle_repo(name):
            continue
        repo = load_repo(name)
        if repo is None or not repo["sets"]:
            continue
        make, model = split_repo(name)
        if not model:
            continue
        stats["repos"] += 1
        if name in left_out:
            dropped = drop_left_out(name, repo["sets"], left_out.pop(name))
            stats["signals"] += dropped
            stats["skip: no free source or another make"] += dropped
        fallback = None
        if not any(d.get("commands") for d in repo["sets"].values()) and repo["tests"] and name in FALLBACK:
            make_repo = load_repo(makes[FALLBACK[name].lower()]) if FALLBACK[name].lower() in makes else None
            if make_repo and any(d.get("commands") for d in make_repo["sets"].values()):
                repo["sets"] = make_repo["sets"]
                fallback = (make_repo["name"], make_repo["commit"], repo["tests"])
        segments, used = year_segments(repo)
        # Every signal once: converted, or the reason it is not.
        converted: dict[tuple, tuple] = {}
        for path, data in repo["sets"].items():
            responses = known_responses(data.get("commands", []))
            for index, cmd in enumerate(data.get("commands", [])):
                signals = cmd.get("signals", [])
                cases = None
                if fallback:
                    # Of the make set only what this model answered counts
                    # as its own signals.
                    cases = fallback[2].get(obdb_command_id(cmd))
                    if not cases:
                        continue
                stats["signals"] += len(signals)
                if (path, index) not in used:
                    stats["skip: no model year or replaced"] += len(signals)
                    continue
                try:
                    session = command_session(name, cmd)
                    response = cmd.get("rax") or responses.get((cmd.get("pri"), cmd["hdr"], cmd.get("tst")))
                    address = command_address({**cmd, "rax": response} if response else cmd)
                except Skip as s:
                    stats["skip: " + s.reason] += len(signals)
                    continue
                if cases is not None and fallback_ambiguous(signals):
                    stats["skip: fallback ambiguous"] += len(signals)
                    continue
                values = []
                fields = set()
                for signal in signals:
                    if (name, signal["id"]) in CORRECTIONS:
                        fix = CORRECTIONS[(name, signal["id"])]
                        if signal["fmt"] != fix["was"]:
                            raise SystemExit(f"error: {name} {signal['id']} changed in OBDb, "
                                             "check its entry in CORRECTIONS")
                        if fix["now"] is None:
                            stats["skip: unproven"] += 1
                            continue
                        signal = {**signal, "fmt": fix["now"]}
                        if "name" in fix:
                            signal["name"] = fix["name"]
                        stats["corrected"] += 1
                    field = (address[1], address[0], json.dumps(signal.get("fmt", {}), sort_keys=True))
                    found = FIELD_FIXES.get(field)
                    if found:
                        seen_fixes.add(field)
                    else:
                        found = (repo_fix(name, address, signal.get("fmt", {}), seen_repo_fixes)
                                 or impossible_fix(address, signal.get("fmt", {}), seen_impossible))
                    if found:
                        now, changes = found
                        if now is None:
                            stats["skip: unproven"] += 1
                            continue
                        signal = {**signal, **changes, "fmt": now}
                        stats["corrected"] += 1
                    standard = standard_did(address[0], signal.get("fmt", {}))
                    if standard:
                        signal = {**signal, "fmt": standard}
                        stats["corrected"] += 1
                    if cases is not None:
                        # The merged set repeats one field under the names
                        # of several models; it is shown once.
                        if field_key(signal) in fields:
                            stats["skip: fallback duplicate"] += 1
                            continue
                        fields.add(field_key(signal))
                    try:
                        value = convert_signal(signal)
                    except Skip as s:
                        stats["skip: " + s.reason] += 1
                        continue
                    if cases is not None and not confirmed_by_tests(signal, address[0], cases):
                        stats["skip: fallback unconfirmed"] += 1
                        continue
                    if check:
                        try:
                            check_signal(signal["fmt"], value,
                                         zlib.crc32(f"{name} {signal['id']}".encode()))
                        except SystemExit:
                            # Only a rounding apart past 2**53 is a reason
                            # to skip; any other difference stops the run.
                            if not beyond_double(signal["fmt"]):
                                raise
                            stats["skip: inexact"] += 1
                            continue
                    values.append(value)
                if values:
                    converted[(path, index)] = (address, values, session)
                    if session:
                        stats["in the extended session"] += len(values)
                    if address[3]:
                        stats["with extended addressing"] += len(values)
                    stats["with a null bound"] += sum(1 for v in values if v["nullmin"] or v["nullmax"])
                    stats["imported"] += len(values)
        packs = []
        for start, end, commands in segments:
            present = [c for c in commands if c in converted]
            if present:
                packs.append((start, end, present))
        if not packs:
            stats["repos without values"] += 1
            continue
        matches = match_catalog(name, make, model, catalog, aliases)
        if not matches:
            unmatched.append(name)
        brands = MAKE_BRANDS.get(make)
        shown_make = matches[0][0] if matches else (brands[0] if brands else make.replace("-", " "))
        ev = any(v["ev"] for c in converted.values() for v in c[1])
        segment_text = ",".join(f"{a}-{b}" for a, b, _ in packs)
        match_text = ";".join(f"{b}|{m}" for b, m in matches)
        if len(packs) > 62:
            raise SystemExit(f"error: too many packs for the flags: {name}")
        # A pack without any recorded answer of a car in its years is shown
        # as unconfirmed.
        test_years = repo_years(repo)["test_years"]
        unrecorded = [not any((a == 0 or y >= a) and (b == 0 or y <= b) for y in test_years)
                      for a, b, _ in packs]
        stats["packs without a recorded answer"] += sum(unrecorded)
        flags = (1 if ev else 0) | sum(1 << (i + 1) for i, u in enumerate(unrecorded) if u)
        lines.append(tsv("R", name, shown_make, display_model(model), segment_text, match_text, flags))
        stats["packs"] += len(packs)
        if fallback:
            stats["fallback repos"] += 1
        if sources is not None:
            sources[name] = (repo["commit"], fallback[0] if fallback else "", fallback[1] if fallback else "")
        # Commands in file order, each with the packs it belongs to.
        order = sorted({c for _, _, cs in packs for c in cs},
                       key=lambda pi: (list(repo["sets"]).index(pi[0]), pi[1]))
        for c in order:
            mask = sum(1 << i for i, (_, _, cs) in enumerate(packs) if c in cs)
            (request, header, response, target), values, session = converted[c]
            # What the fallback takes from the make set was answered by a car.
            cmd = repo["sets"][c[0]]["commands"][c[1]]
            marks = 0 if fallback else sum(1 << i for i, (a, b, cs) in enumerate(packs)
                                           if c in cs and untested(cmd, a, b))
            if marks == mask:
                stats["marked untested in all packs"] += len(values)
            elif marks:
                stats["marked untested in some packs"] += len(values)
            cells = ["C", f"{mask:x}", f"{marks:x}", request, header, response]
            if session or target:
                cells.append(session)
            if target:
                cells.append(target)
            lines.append(tsv(*cells))
            for v in values:
                cells = ["V", v["name"], v["metric"], v["equation"], v["min"], v["max"], v["unit"]]
                if v["nullmin"] or v["nullmax"]:
                    cells += [v["nullmin"], v["nullmax"]]
                lines.append(tsv(*cells))
    stale = sorted(set(FIELD_FIXES) - seen_fixes)
    stale += [REPO_FIXES[i][:2] for i in range(len(REPO_FIXES)) if i not in seen_repo_fixes]
    stale += sorted(set(IMPOSSIBLE) - seen_impossible)
    stale += sorted(left_out)
    if stale:
        raise SystemExit(f"error: {len(stale)} entries of FIELD_FIXES, REPO_FIXES, IMPOSSIBLE or left-out.csv match nothing in OBDb any more: {stale[:3]}")
    return lines


# ---------------------------------------------------------------------------
# The data file: every command once, the cars point at them
# ---------------------------------------------------------------------------

MAGIC = b"OBDB3\n"
# Unpacked size of a block of commands. The app unpacks whole blocks, one at
# a time, so this is about what reading a car takes for a moment.
BLOCK = 48 * 1024


def varint(value: int) -> bytes:
    out = bytearray()
    while value > 0x7F:
        out.append(value & 0x7F | 0x80)
        value >>= 7
    out.append(value)
    return bytes(out)


def build_file(head: str, lines: list[str]) -> bytes:
    """The bytes of obdb-packs.z from the lines of convert(): R lines, below
    each its C lines (with the pack mask), below each of them its V lines."""
    cars: list[tuple[str, list]] = []
    for line in lines:
        kind = line[0]
        if kind == "R":
            cars.append((line, []))
        elif kind == "C":
            _, mask, marks, rest = line.split("\t", 3)
            cars[-1][1].append([(int(mask, 16), int(marks, 16)), ["C\t" + rest]])
        else:
            cars[-1][1][-1][1].append(line)
    numbers: dict[str, int] = {}
    blocks: list[list[str]] = []
    size = BLOCK
    for _, commands in cars:
        for command in commands:
            text = "\n".join(command[1]) + "\n"
            command.append(text)
            if text not in numbers:
                numbers[text] = len(numbers)
                if size >= BLOCK:
                    blocks.append([])
                    size = 0
                blocks[-1].append(text)
                size += len(text.encode("utf-8"))
    body = bytearray()
    index = [head]

    def part(data: bytes) -> tuple[int, int]:
        packed = zlib.compress(data, 9)
        at = len(body)
        body.extend(packed)
        return at, len(packed)

    for block in blocks:
        index.append(tsv("B", *part("".join(block).encode("utf-8")), len(block)))
    for line, commands in cars:
        refs = bytearray()
        last, last_masks, total = -1, None, 0
        per_pack = [0] * (line.split("\t")[4].count(",") + 1)
        if len(per_pack) > 64:
            raise SystemExit(f"error: too many packs for the mask: {line}")
        for masks, text_lines, text in commands:
            number, count = numbers[text], len(text_lines) - 1
            step = number - last - 1
            step = step * 2 if step >= 0 else -step * 2 - 1
            refs += varint(step * 2 + (masks != last_masks))
            if masks != last_masks:
                refs += varint(masks[0]) + varint(masks[1])
            last, last_masks = number, masks
            total += count
            for i in range(len(per_pack)):
                per_pack[i] += count * (masks[0] >> i & 1)
        index.append(line + "\t" + tsv(*part(bytes(refs)), total, ",".join(map(str, per_pack))))
    packed_index = zlib.compress(("\n".join(index) + "\n").encode("utf-8"), 9)
    return MAGIC + len(packed_index).to_bytes(4, "little") + packed_index + bytes(body)


def read_file(data: bytes) -> list[str]:
    """The lines build_file() was given, the head first. Also used by
    tools/coverage.py."""
    if not data.startswith(MAGIC):
        raise SystemExit(f"error: {TARGET} is not an OBDb data file of this version")
    at = len(MAGIC) + 4
    end = at + int.from_bytes(data[len(MAGIC):at], "little")
    index = zlib.decompress(data[at:end]).decode("utf-8").splitlines()

    def part(offset: str, length: str) -> bytes:
        return zlib.decompress(data[end + int(offset):end + int(offset) + int(length)])

    commands: list[list[str]] = []
    out = [index[0]]
    for line in index[1:]:
        cells = line.split("\t")
        if cells[0] == "B":
            for text in part(cells[1], cells[2]).decode("utf-8").splitlines():
                if text.startswith("C\t"):
                    commands.append([])
                commands[-1].append(text)
            continue
        out.append("\t".join(cells[:7]))
        refs, i, last, masks = part(cells[7], cells[8]), 0, -1, (0, 0)

        def number() -> int:
            nonlocal i
            value = shift = 0
            while True:
                byte = refs[i]
                i += 1
                value |= (byte & 0x7F) << shift
                shift += 7
                if byte < 0x80:
                    return value

        while i < len(refs):
            step = number()
            if step & 1:
                masks = number(), number()
            step >>= 1
            last += 1 + (step >> 1 if step % 2 == 0 else -(step >> 1) - 1)
            first, *values = commands[last]
            out += [f"C\t{masks[0]:x}\t{masks[1]:x}\t{first[2:]}", *values]
    return out


def do_convert() -> int:
    if not os.path.exists(os.path.join(CACHE, "repos.json")):
        print(f"error: no cache in {CACHE}; run with --fetch first", file=sys.stderr)
        return 1
    stats: collections.Counter = collections.Counter()
    unmatched: list[str] = []
    sources: dict = {}
    lines = convert(stats, unmatched, sources=sources)
    skipped = sum(n for k, n in stats.items() if k.startswith("skip: "))
    vehicles = stats["repos"] - stats["repos without values"]
    head = tsv("O", vehicles, stats["repos"], stats["imported"], skipped, stats["packs"])
    data = build_file(head, lines)
    if read_file(data) != [head] + lines:
        raise SystemExit("error: the data file does not give back the values it was made from")
    os.makedirs(DATA, exist_ok=True)
    with open(TARGET, "wb") as f:
        f.write(data)
    print(f"{TARGET}: {len(data)} bytes ({sum(len(line.encode('utf-8')) + 1 for line in lines)} as text)")
    print(f"{stats['repos']} repositories ({vehicles} with values), {stats['packs']} packs, "
          f"{stats['signals']} signals: {stats['imported']} imported, {skipped} skipped")
    for key in sorted(k for k in stats if k.startswith("skip: ")):
        print(f"  {key[6:]}: {stats[key]}")
    print(f"{stats['corrected']} signals differ from OBDb on purpose (CORRECTIONS, FIELD_FIXES, REPO_FIXES, IMPOSSIBLE, STANDARD_DIDS)")
    print(f"{stats['in the extended session']} imported signals are read in the extended session, "
          f"{stats['with extended addressing']} with extended addressing, "
          f"{stats['with a null bound']} can say \"no value\"")
    print(f"{len(unmatched)} vehicles without a catalog model"
          + (": " + ", ".join(unmatched) if "--verbose" in sys.argv else " (--verbose lists them)"))
    repos = [line.split("\t")[1] for line in lines if line.startswith("R\t")]
    write_attribution(repos, sources, stats, vehicles, skipped)
    return 0


FIXED_FIELDS = ", ".join(sorted({f"22 {request[2:]}" for (_, request, _), (now, _) in FIELD_FIXES.items() if now}))
DROPPED_FIELDS = ", ".join(sorted({f"22 {request[2:]}" for (_, request, _), (now, _) in FIELD_FIXES.items() if not now}))


def repo_fixes_text() -> str:
    def requests(kept: bool) -> str:
        return ", ".join(sorted({f"{r[1][:2]} {r[1][2:]}" for r in REPO_FIXES if (r[3] is not None) == kept}))
    return f"changed: {requests(True)}; left out for some or all models: {requests(False)}"


def impossible_text() -> str:
    def requests(kept: bool) -> str:
        return ", ".join(sorted({f"{header} {request[:2]} {request[2:]}" for (header, request, _, _), bounds
                                 in IMPOSSIBLE.items() if (bounds is not None) == kept}))
    years = ", ".join(sorted({repo for repo, _, _ in COMMAND_YEARS}))
    return f"left out: {requests(False)}; bounded: {requests(True)}. COMMAND_YEARS: 21 00, 21 01 or 21 28 of {years} only for some years or not at all. COMMAND_FIXES: {', '.join(sorted({repo for repo, _, _ in COMMAND_FIXES}))}, some requests to another unit or with another answer address, or left out. Commands of the Volkswagen group at 17FC00xx: the unit named in the request and in the answer address. FROM_YEAR_FMT: the cells of the Volkswagen-e-Golf (22 1E40 to 22 1E97) from 2017 on, as OVMS reads them (MIT)"


def corrections_text() -> str:
    changed = sorted(f"{repo} {signal}" for (repo, signal), fix in CORRECTIONS.items() if fix["now"])
    dropped = sorted(f"{repo} {signal}" for (repo, signal), fix in CORRECTIONS.items() if not fix["now"])
    return f"changed: {', '.join(changed)}; left out: {', '.join(dropped)}"


def write_attribution(repos: list[str], sources: dict, stats: collections.Counter, vehicles: int,
                      skipped: int) -> None:
    pushed = json.load(open(os.path.join(CACHE, "repos.json"), encoding="utf-8"))
    state = max(r["pushed_at"] for r in pushed)[:10]
    reasons = ", ".join(f"{key[6:]} {stats[key]}" for key in sorted(stats) if key.startswith("skip: "))
    text = f"""# OBDb data in Caruspex

The file `obdb-packs.z` in this folder is an adaptation of the signal sets of
[OBDb](https://github.com/OBDb), the open vehicle signal database, by the OBDb
contributors. OBDb and this adaptation are licensed under the
[Creative Commons Attribution-ShareAlike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/)
licence, see `LICENSE` next to this file. This folder is not covered by the
MIT licence of the Caruspex code.

Changes made: `tools/gen_obdb.py` converted the signal sets as of {state}
into packs of custom values for Caruspex. Every signal became a Torque
equation that gives the same value as OBDb's own decoder within the limits OBDb
names. Beyond them OBDb shows the limit; here a value a little beyond is shown
as it is and one far beyond is "no value" (far_beyond). Commands were split
into packs by model year. Signals that cannot be expressed that way were left
out ({reasons}).

Some signals differ from OBDb on purpose, see tools/gen_obdb.py for the
reasons. CORRECTIONS: {corrections_text()}. FIELD_FIXES: at the units 6A2, 6A6, 6A8
and 6B4 of the cars on the technology of Peugeot and Citroen, the scaling of {FIXED_FIELDS} was
corrected and that of {DROPPED_FIELDS} left out. REPO_FIXES: {repo_fixes_text()}.
IMPOSSIBLE: values that OBDb's recorded answers refute, {impossible_text()}.
`left-out.csv` in this folder lists the {stats['skip: no free source or another make']} signals that were left out because OBDb
took them from a source without a free licence or from a car of another make, or because
hardly any car has shown them.
The scaling of 22 1802 (battery current) of the Porsche Taycan and eight of its values
(at 713, 742 and 7E0, for 2022) are from Rosenberger and
others, World Electr. Veh. J. 2025, 16, 296, table A2, licensed under the
[Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/) licence.
The values of the MG that mean "no value" and their battery current were
corrected as well, their motor torque left out (mg_fix). STANDARD_DIDS: where a signal set
scales the identifiers 22 F42C, F45E, F423 or F40A otherwise than the
standard OBD value they repeat, the standard scaling is taken. formula_min:
where a signal names no lower bound, OBDb's decoder stops at 0; where the
signal's own formula goes below 0, its lower end is taken instead.

Models whose own signal sets are empty ({stats['fallback repos']} here) take OBDb's merged
set of the make, as OBDb's tools do, but only where that was checked (FALLBACK
in tools/gen_obdb.py) and only the commands and signals that the recorded
answers of that model in its repository (tests/test_cases) confirm; such a
line names the make repository and its commit after the model's own.

Totals: {stats['repos']} repositories read, {vehicles} with values, {stats['packs']} packs,
{stats['imported']} signals imported, {skipped} skipped. Of the imported signals
{stats['in the extended session']} are engine values of Volkswagen group cars and four Fiats, and values of the
battery, the charger and the rear axle lock of the Porsche Taycan, that OBDb reads in
the extended diagnostic session (din 03); their commands carry that session.
{stats['with extended addressing']} are read with extended addressing (eax), {stats['with a null bound']} carry the bound
on which OBDb says there is no value (nullmin, nullmax).

Repositories used, each at github.com/OBDb/<name>, with the commit read:

"""

    def line(name: str) -> str:
        commit, make, make_commit = sources.get(name, ("", "", ""))
        text = f"- {name}" + (f" {commit}" if commit else "")
        return text + (f" (signals from {make} {make_commit})" if make else "")

    text += "\n".join(line(name) for name in repos) + "\n"
    with open(ATTRIBUTION, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


# ---------------------------------------------------------------------------
# Test fixtures: real OBDb commands with recorded answers
# ---------------------------------------------------------------------------

FIXTURES = os.path.join(ROOT, "crates", "caruspex-record", "tests", "fixtures")
FIXTURE_IN = os.path.join(FIXTURES, "obdb_signals.json")
FIXTURE_OUT = os.path.join(FIXTURES, "obdb_cases.json")


def is_echo(line: str, request: str) -> bool:
    """The request the adapter echoes before the answer ("2121" or "21211")."""
    line = line.strip().upper()
    return line.startswith(request) and len(line) <= len(request) + 2


def reassemble(lines: list[str], request: str, extended: bool = False) -> str:
    """The data bytes after the echo, from the CAN frames of an OBDb test case.
    With extended addressing every frame has the address byte in front."""
    frames = [line.strip().upper() for line in lines if line.strip()]
    frames = [f for f in frames if not is_echo(f, request)]
    if not frames:
        return ""
    width = (8 if len(frames[0]) % 2 == 0 else 3) + (2 if extended else 0)
    payload = b""
    length = 0
    for frame in frames:
        data = bytes.fromhex(frame[width:])
        kind = data[0] >> 4
        if kind == 0:
            payload, length = data[1:1 + (data[0] & 0x0F)], data[0] & 0x0F
        elif kind == 1:
            length = ((data[0] & 0x0F) << 8) | data[1]
            payload = data[2:]
        elif kind == 2:
            payload += data[1:]
    payload = payload[:length]
    echo = 1 + (len(request) - 2) // 2
    return payload[echo:].hex().upper()


def do_fixtures() -> int:
    """Converts the fixture commands and checks them against the values OBDb
    recorded for the same answers. Runs offline; the CI compares the result."""
    source = json.load(io.open(FIXTURE_IN, encoding="utf-8"))
    out = []
    for entry in source["entries"]:
        cmd = entry["command"]
        item = {"repo": entry["repo"], "year": entry["year"]}
        try:
            session = command_session(entry["repo"], cmd)
            request, header, response, target = command_address(cmd)
            item.update({"request": request, "header": header, "response": response})
            if target:
                item["target"] = target
            if session:
                item["session"] = session
        except Skip as s:
            item["skip"] = s.reason
            out.append(item)
            continue
        item["frames"] = [f for f in entry["response"] if not is_echo(f, request)]
        data = bytes.fromhex(reassemble(entry["response"], request, bool(target)))
        item["data"] = data.hex().upper()
        signals = []
        for signal in cmd["signals"]:
            # Where the car says "no value" OBDb's test case says null or
            # leaves the signal out.
            expected = entry["expected"].get(signal["id"])
            expected = None if expected == "null" else expected
            row = {"id": signal["id"]}
            try:
                value = convert_signal(signal)
                reference = obdb_decode(signal["fmt"], data)
                if (expected is None) != (reference is None) or reference is not None and \
                        abs(reference - expected) > 1e-6 * max(1.0, abs(expected)):
                    raise SystemExit(f"error: {entry['repo']} {signal['id']}: OBDb decodes "
                                     f"{reference}, its test case says {expected}")
                check_signal(signal["fmt"], value, zlib.crc32(signal["id"].encode()))
                # Another value where OBDb's decoder stops at a limit
                # (own_decode); the test case says what that decoder gives.
                own = own_decode(signal["fmt"], data)
                expected = expected if own == reference else own
                row.update({"name": value["name"], "equation": value["equation"],
                            "unit": value["unit"], "expected": expected})
                row.update({k: float(value[k]) for k in ("nullmin", "nullmax") if value[k]})
            except Skip as s:
                row["skip"] = s.reason
            signals.append(row)
        item["signals"] = signals
        out.append(item)
    with open(FIXTURE_OUT, "w", encoding="utf-8", newline="\n") as f:
        json.dump({"_note": source["_note"] + " Generated by tools/gen_obdb.py --fixtures.",
                   "entries": out}, f, ensure_ascii=False, indent=1)
        f.write("\n")
    converted = sum(1 for e in out for s in e.get("signals", []) if "equation" in s)
    print(f"{FIXTURE_OUT}: {len(out)} commands, {converted} signals converted")
    return 0


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if "--fetch" in sys.argv:
        return do_fetch()
    if "--fixtures" in sys.argv:
        return do_fixtures()
    return do_convert()


if __name__ == "__main__":
    sys.exit(main())
