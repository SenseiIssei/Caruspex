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
raw * mul / div + add, and it is clamped to [min, max] when max > min (the
equation clamps only where the field can leave that range). One difference:
OBDb's decoder takes 0 as the lower bound when a signal names none. Where
the signal's own formula goes below 0 (a signed field, a negative offset or
factor), that 0 is not the author's: a temperature of -10 C or a fuel trim
of -5 % would read 0. There the lower end of the formula is taken instead
(formula_min below), and the check uses the same bound. Every converted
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
                  at 7E0: those commands are taken, their C line names the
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
OBDb.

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

    "OBDB2\\n", the length of the index (32 bit, least significant byte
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
0, 1, 2, 3, ...), plus 1 when a new pack mask follows. Bit i of the mask says
whether the command is in the i-th pack of the car.
"""

from __future__ import annotations

import collections
import concurrent.futures
import csv
import decimal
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

# Open circuit voltage at 18DADBF1, 22 9005. OBDb divides by 100 for the
# Clio, Captur, R5 and Symbioz (marked dbg there), by 10 for the Zoe, the
# Spring and the Scenic; OVMS divides by 10 for the Zoe. The answers OBDb
# recorded on an R5 of 2025 (0DC8, 0DFE, 0EA6) are 352.8, 358.2 and 375 V
# that way, 35 V by 100, which no traction battery of an R5 has. The Clio,
# Captur and Symbioz have no recorded answer (docs/coverage.md).
for _repo, _p in (("Renault-R-5-E-Tech", "R5"), ("Renault-Clio", "CLIO"), ("Renault-Captur", "CAPTUR"),
                  ("Renault-Symbioz", "SYMBIOZ"), ("Renault", "RENAULT"), ("Dacia", "DACIA")):
    CORRECTIONS[(_repo, f"{_p}_OPEN_CIRCUIT_V")] = {
        "was": {"len": 16, "max": 655, "div": 100, "unit": "volts"},
        "now": {"len": 16, "max": 6553.5, "div": 10, "unit": "volts"},
    }
# "Average voltage of cells" at 18DADBF1, 22 9006, value / 69632. On the
# answers OBDb recorded on an R5 of 2025 and a Scenic of 2023 that is 5.19 to
# 5.68 V, which no lithium cell has. Divided by 1024 the same answers are the
# voltage of the whole pack (0005DC00 is 375.0 V, as 22 9005 of the same R5
# says), the way OBDb reads 22 9006 for Nissan; that voltage is already there.
for _repo, _p in (("Renault-R-5-E-Tech", "R5"), ("Renault-Scenic", "SCENIC"), ("Renault-Clio", "CLIO"),
                  ("Renault-Captur", "CAPTUR"), ("Renault-Symbioz", "SYMBIOZ"), ("Dacia-Spring", "SPRING"),
                  ("Renault", "RENAULT"), ("Dacia", "DACIA")):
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
        ("MG-ZS-EV", "ZSEV_HVBAT_CHARGING", {"bix": 7, "len": 1, "max": 1, "unit": "scalar"}),
        ("MG-ZS-EV", "ZSEV_IS_CHARGING", {"bix": 6, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG-ZS-EV", "ZSEV_IS_DCFC", {"bix": 7, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG-HS", "HS_IS_CHARGING", {"bix": 6, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG-HS", "HS_IS_DCFC", {"bix": 7, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG", "MG_IS_CHARGING", {"bix": 6, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG", "MG_IS_DCFC", {"bix": 7, "len": 1, "max": 1, "unit": "yesno"}),
        ("MG", "MG_HVBAT_CHARGING_V2", {"bix": 7, "len": 1, "max": 1, "unit": "scalar"})):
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

# Cell flags of the Ariya at 18DADBF1, 22 9256: bit 176 is cell 80, 179 is
# cell 77, and OBDb names bit 177 "Cell 78" and leaves 178 out. In 22 927A of
# the same signal set the same bits are cells 80, 79, 78, 77 in order, so bit
# 177 is cell 79. The flag of cell 78 stays missing, as in OBDb.
CORRECTIONS[("Nissan-ARIYA", "ARIYA_CELL_NUMBER_78")] = {
    "was": {"bix": 177, "len": 1, "max": 1, "unit": "scalar"},
    "now": {"bix": 177, "len": 1, "max": 1, "unit": "scalar"},
    "name": "Cell 79 flag",
}

# Cell voltage of the traction battery at 17FC007B, 22 1E33 and 1E34. OBDb
# writes value * 2441 / 10000 V here, so every real cell ends at the limit of
# 15.997 V. The same signal set reads the same identifiers at 7E5 as value /
# 10000, and etron-gt-obd-reference (CC BY 4.0, commit 42d95bb) checked that
# on an e-tron GT of 2022, whose battery management sends the same data at
# both addresses. The RS e-tron is the same car. For the A3 e-tron and the Q5
# the set at 7E5 says value / 1000 and no second source does, so the value at
# 17FC007B is left out there.
for _repo, _p, _known in (("Audi-e-tron-GT", "ETRONGT", True), ("Audi-RS-e-tron", "RSET", True),
                          ("Audi-A3-e-tron", "A3E", False), ("Audi-Q5", "Q5", False)):
    for _end in ("MAX", "MIN"):
        CORRECTIONS[(_repo, f"{_p}_HVBAT_CELL_V_{_end}_V2")] = {
            "was": {"len": 16, "max": 15.997, "mul": 2441, "div": 10000, "unit": "volts"},
            "now": {"len": 16, "max": 6.5535, "div": 10000, "unit": "volts"} if _known else None,
        }

# Highest energy content of the traction battery at 710, 22 2AB2: value * 50
# in Wh. These models have the unit W in OBDb; nine others have the same
# formula in kWh, and that is what is shown here too.
for _repo, _id in (("Audi-Q8-e-tron", "Q8_E_TRON_HVBAT_E_MAX"), ("Audi-RS-e-tron", "RSET_HVBAT_E_MAX"),
                   ("Audi-e-tron", "ETRON_HVBAT_E_MAX"), ("Audi-e-tron-GT", "ETRONGT_HVBAT_E_MAX"),
                   ("Cupra-Formentor", "FORMENTOR_HVBAT_CAP"), ("Cupra-Leon", "LEON_HVBAT_CAP"),
                   ("Cupra-Terramar", "TERRAMAR_HVBAT_CAP"), ("Porsche-Macan-Electric", "MACANEV_HVBAT_CAP"),
                   ("Porsche-Taycan", "TAYCAN_HVBAT_E_MAX"), ("Seat-Leon", "LEON_HVBAT_CAP"),
                   ("Volkswagen-T-Roc", "TROC_HVBAT_CAP")):
    CORRECTIONS[(_repo, _id)] = {
        "was": {"len": 16, "max": 3276750, "mul": 50, "unit": "watts"},
        "now": {"len": 16, "max": 3276.75, "mul": 50, "div": 1000, "unit": "kilowattHours"},
    }

# "Max RPM reached" at 18DA10F1, 22 2005, is one signed byte * 40 in C. A
# temperature it is not, and no source says that the number is an engine speed.
for _repo, _p in (("Dodge-Charger", "CHARGER"), ("FIAT-500", "500"), ("FIAT-500X", "500X"),
                  ("FIAT-Bravo", "BRAVO"), ("FIAT-Fastback", "FASTBACK"), ("FIAT-Panda", "PANDA"),
                  ("FIAT-Qubo", "QUBO"), ("Jeep-Cherokee", "CHEROKEE"), ("Jeep-Compass", "COMPASS"),
                  ("Jeep-Renegade", "RENEGADE"), ("Ram-1500", "1500"), ("Ram-2500", "RAM2500"),
                  ("Ram-3500", "RAM3500"), ("Ram-ProMaster-Cargo-Van", "PROMASTER")):
    CORRECTIONS[(_repo, f"{_p}_MAX_RPM_REACHED")] = {
        "was": {"len": 8, "max": 5080, "min": -5120, "mul": 40, "sign": True, "unit": "celsius"},
        "now": None,
    }

# Four temperatures of the engine control unit (7E0) of Chrysler. OBDb has the
# exhaust gas recirculation (22 A0DC) and the diesel exhaust fluid (22 A004) in
# %, and the gearbox sump (22 A0A3) in F without the 32 degrees between the two
# scales. Its recorded answers of a Ram 2500 of 2014 and 2016 show the first
# and the third: FA00 and 4B00 at A0DC are 500 and 150 C divided by 128, and
# 900 and 270 % as written. The answers at A004 and A0A4 (torque converter) are
# all zero, and the other models have none, so nothing is shown there.
CORRECTIONS[("Ram-2500", "RAM2500_EGR_T")] = {
    "was": {"bix": 16, "len": 16, "max": 921, "mul": 9, "div": 640, "unit": "percent"},
    "now": {"bix": 16, "len": 16, "max": 511.9921875, "div": 128, "unit": "celsius"},
}
CORRECTIONS[("Ram-2500", "RAM2500_TRANS_SUMP_T")] = {
    "was": {"len": 16, "max": 921, "mul": 9, "div": 640, "unit": "fahrenheit"},
    "now": {"len": 16, "max": 953.6, "min": 32, "mul": 9, "div": 640, "add": 32, "unit": "fahrenheit"},
}
for _key in (
    ("Chrysler-200", "200_TRANS_SUMP_T"), ("Chrysler-300", "300_TRANS_SUMP_T"),
    ("Dodge-Caliber", "CALIBER_TRANS_SUMP_T"), ("Dodge-Dakota", "DAKOTA_TRANS_SUMP_T"),
    ("Dodge-Grand-Caravan", "CARAVAN_TRANS_SUMP_T"), ("Dodge-Journey", "JOURNEY_TRANS_SUMP_T"),
    ("Jeep-Compass", "COMPASS_TRANS_SUMP_T"), ("Jeep-Gladiator", "GLADIATOR_TRANS_SUMP_T"),
    ("Jeep-Grand-Cherokee", "GRANDCHEROKEE_TRANS_SUMP_T"),
    ("Jeep-Patriot", "PATRIOT_TRANS_SUMP_T"), ("Jeep-Wrangler", "WRANGLER_TRANS_SUMP_T"),
    ("Ram-1500", "1500_TRANS_SUMP_T"), ("Ram-1500-Classic", "RAMC_TRANS_SUMP_T"),
    ("Ram-3500", "RAM3500_TRANS_SUMP_T"),
):
    CORRECTIONS[_key] = {
        "was": {"len": 16, "max": 921, "mul": 9, "div": 640, "unit": "fahrenheit"},
        "now": None,
    }
for _key in (
    ("Chrysler-200", "200_TRANS_TQ_CONV_T"), ("Chrysler-300", "300_TRANS_TQ_CONV_T"),
    ("Dodge-Caliber", "CALIBER_TRANS_TQ_CONV_T"), ("Dodge-Dakota", "DAKOTA_TRANS_TQ_CONV_T"),
    ("Dodge-Grand-Caravan", "CARAVAN_TRANS_TQ_CONV_T"),
    ("Dodge-Journey", "JOURNEY_TRANS_TQ_CONV_T"), ("Jeep-Compass", "COMPASS_TRANS_TQ_CONV_T"),
    ("Jeep-Gladiator", "GLADIATOR_TRANS_TQ_CONV_T"),
    ("Jeep-Grand-Cherokee", "GRANDCHEROKEE_TRANS_TQ_CONV_T"),
    ("Jeep-Patriot", "PATRIOT_TRANS_TQ_CONV_T"), ("Jeep-Wrangler", "WRANGLER_TRANS_TQ_CONV_T"),
    ("Ram-1500", "1500_TRANS_TQ_CONV_T"), ("Ram-1500-Classic", "RAMC_TRANS_TQ_CONV_T"),
    ("Ram-2500", "RAM2500_TRANS_TQ_CONV_T"), ("Ram-3500", "RAM3500_TRANS_TQ_CONV_T"),
):
    CORRECTIONS[_key] = {
        "was": {"len": 16, "max": 1843, "mul": 9, "div": 320, "unit": "fahrenheit"},
        "now": None,
    }
for _key in (
    ("Chrysler-200", "200_EGR_T"), ("Chrysler-300", "300_EGR_T"),
    ("Dodge-Caliber", "CALIBER_EGR_T"), ("Dodge-Dakota", "DAKOTA_EGR_T"),
    ("Dodge-Grand-Caravan", "CARAVAN_EGR_T"), ("Dodge-Journey", "JOURNEY_EGR_T"),
    ("Jeep-Compass", "COMPASS_EGR_T"), ("Jeep-Gladiator", "GLADIATOR_EGR_T"),
    ("Jeep-Grand-Cherokee", "GRANDCHEROKEE_EGR_T"), ("Jeep-Patriot", "PATRIOT_EGR_T"),
    ("Jeep-Wrangler", "WRANGLER_EGR_T"), ("Ram-3500", "RAM3500_EGR_T"),
):
    CORRECTIONS[_key] = {
        "was": {"bix": 16, "len": 16, "max": 921, "mul": 9, "div": 640, "unit": "percent"},
        "now": None,
    }
for _key in (
    ("Jeep-Gladiator", "GLADIATOR_DEF_T"), ("Jeep-Grand-Cherokee", "GRANDCHEROKEE_DEF_T"),
    ("Jeep-Wrangler", "WRANGLER_DEF_T"), ("Ram-2500", "RAM2500_DEF_T"),
    ("Ram-3500", "RAM3500_DEF_T"),
):
    CORRECTIONS[_key] = {
        "was": {"bix": 24, "len": 8, "max": 127, "min": -128, "sign": True, "unit": "percent"},
        "now": None,
    }
# The MG3 hybrid answers nine requests of the battery management (7ED) in
# another way than the electric cars whose lines OBDb gave it: 22 B001 with two
# bytes instead of six, B043 and B045 with one instead of two, and B048, B056
# and B061 with numbers of the same range as B110 to B115 (81E2 to 9A06), which
# would be 100 % health and 25 to 37 C for every one of them. No source says
# what they are.
CORRECTIONS[("MG-MG3", "MG3_HVBAT_CMU01_MINVOLT_V2")] = {
    "was": {"len": 16, "max": 10, "div": 2000, "add": 1, "unit": "volts"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_CMU01_MAXVOLT_V2")] = {
    "was": {"bix": 16, "len": 16, "max": 10, "div": 2000, "add": 1, "unit": "volts"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_CMU01_MINTEMP_V2")] = {
    "was": {"bix": 32, "len": 8, "max": 87.5, "div": 2, "add": -40, "unit": "celsius"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_CMU01_MAXTEMP_V2")] = {
    "was": {"bix": 40, "len": 8, "max": 87.5, "div": 2, "add": -40, "unit": "celsius"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_CURRENT")] = {
    "was": {"len": 16, "max": 250, "div": 40, "add": -1000, "unit": "amps"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_RESISTANCE")] = {
    "was": {"len": 16, "max": 32767.5, "div": 2, "unit": "scalar"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_CHARGING")] = {
    "was": {"bix": 7, "len": 1, "max": 1, "unit": "yesno"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_TEMP")] = {
    "was": {"len": 8, "max": 87.5, "div": 2, "add": -40, "unit": "celsius"},
    "now": None,
}
CORRECTIONS[("MG-MG3", "MG3_HVBAT_SOH")] = {
    "was": {"len": 16, "max": 100, "div": 100, "unit": "percent"},
    "now": None,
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


# Answers of an MG that say "no value". The cars send FFFE, FFFF or 0FFE for a
# value that is not there at the moment, and OBDb shows a number for it: 1000 V
# at 22 B041, 8191.5 at B045, 675.6 V at B010 while not charging, 10 V and 87 C
# for a battery module the car does not have, 16383.75 rpm on the electric MG4.
# The MG5 and the HS have the bounds for B041 and B045 in OBDb already. The
# odometer at 22 B921 and E101 answers 000000 and the outside temperature at
# BB05 00 now and then, between answers with the real number. All seen in the
# answers OBDb recorded; the same bound goes to the same field of every MG.
# Battery current (B043): OBDb cuts it off at 250 A on some models, a ZS EV sent
# 273.9 A, and at 781 it has the unit mA for a value in A (OVMS,
# vehicle_mgev/src/mg_poll_bms.cpp, MIT, commit 230e2de9956b).
# Motor torque (B401): 8801 of a ZS EV would be 2050 Nm. One project divides by
# ten, OVMS and OBDb do not, so it waits for a test on a car.
def mg_fmt(request: str, fmt: dict):
    """The fmt to use for a signal of an MG, None to leave it out."""
    unit, size = fmt.get("unit"), fmt.get("len")
    request = request.upper()
    if request in ("22B921", "22E101") and unit == "kilometers":
        return {**fmt, "nullmin": 0}
    if request == "22BB05" and unit == "celsius" and fmt.get("add") == -40:
        return {**fmt, "nullmin": -40}
    if request == "22B401" and unit == "newtonMeters":
        return None
    if request == "010C" and unit == "rpm" and fmt.get("max") == 16383.75:
        return {**fmt, "nullmax": 16383.75}
    if request == "22B010" and unit == "volts":
        return {**fmt, "nullmax": 675.6}
    if request == "22B041" and unit == "volts" and fmt.get("max") == 1000:
        return {**fmt, "max": 1023.75, "nullmax": 1023.5}
    if request == "22B043" and unit in ("amps", "milliamps") and size == 16:
        return {**fmt, "max": 638.375, "unit": "amps"}
    if request == "22B045" and unit == "scalar" and size == 16 and "nullmax" not in fmt:
        return {**fmt, "max": 8191.5, "nullmax": 8191}
    if re.match(r"^22B[01][0-9A-F]{2}$", request) and fmt.get("add") == 1 and unit == "volts" \
            and fmt.get("max") == 10:
        return {**fmt, "nullmax": 10}
    if re.match(r"^22B[01][0-9A-F]{2}$", request) and unit == "celsius" and size == 8 \
            and fmt.get("bix") in (32, 40) and fmt.get("add") == -40:
        return {**fmt, "nullmax": 87}
    return fmt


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
    "gallons": "gal", "gallonsPerHour": "gal/h", "gigahertz": "GHz", "gramsPerLiter": "g/l",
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
    # OBDb clamps to [min, max] when max > min. Written only where the
    # field can leave that range.
    ends = sorted((scaled(raw_low, mul, div, add), scaled(raw_high, mul, div, add)))
    if high > low:
        if ends[1] > high:
            value = f"MIN({value}:{number_text(high)})"
        if ends[0] < low:
            value = f"MAX({value}:{number_text(low)})"
        ends = [max(low, min(e, high)) for e in ends]
    # A value on a null bound is "no value" in OBDb. The equation cannot say
    # that; the bounds the field can reach are kept next to it.
    null_low, null_high = fmt.get("nullmin"), fmt.get("nullmax")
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

def obdb_decode(fmt: dict, data: bytes):
    """OBDb's Scaling.decode_value (.schemas/python/can/signals.py), None for "no value"."""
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
    value = raw * fmt.get("mul", 1) / fmt.get("div", 1) + fmt.get("add", 0)
    low, high = fmt.get("min", 0), fmt["max"]
    if high > low:
        value = max(low, min(value, high))
    if fmt.get("nullmin") is not None and value <= fmt["nullmin"] + EPSILON:
        return None
    if fmt.get("nullmax") is not None and value >= fmt["nullmax"] - EPSILON:
        return None
    return value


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
    also on whether there is a value at all. The decoder uses the lower
    bound of formula_min."""
    fmt = formula_min(fmt)
    equation = converted["equation"]
    eq = Equation(equation)
    size = (fmt.get("bix", 0) + fmt["len"] + 7) // 8 + 8
    rng = random.Random(seed)
    answers = [bytes(size), bytes([0xFF] * size)]
    answers += [bytes(rng.randrange(256) for _ in range(size)) for _ in range(6)]
    for data in answers:
        expected, actual = obdb_decode(fmt, data), without_null(eq.evaluate(data), converted)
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


def command_session(repo: str, cmd: dict) -> str:
    """The diagnostic session a command needs: "" for the default one,
    "03" for the extended session of a Volkswagen group engine, or Skip."""
    if "din" not in cmd and "dout" not in cmd:
        return ""
    make, _ = split_repo(repo)
    service = next(iter(cmd["cmd"]), "")
    if (make in SESSION_MAKES and str(cmd.get("din", "")).upper() == "03" and "dout" not in cmd
            and cmd["hdr"].upper() == "7E0" and cmd.get("rax", "7E8").upper() == "7E8"
            and service == "22" and "eax" not in cmd):
        return "03"
    raise Skip("session")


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


def known_responses(repo: dict) -> dict[str, str]:
    """Where the units with a 29 bit address other than 18DAxxF1 answer: a
    command without an answer id takes the one another command of the same
    unit names (1DD01630 of the Polestar 2 answers at 1EC60E80, which no rule
    for swapping bytes gives). Only where all of them agree."""
    found: dict[str, set[str]] = {}
    for data in repo["sets"].values():
        for cmd in data.get("commands", []):
            try:
                _, header, response, target = command_address(cmd)
            except Skip:
                continue
            if len(header) == 8 and not header.startswith("18DA") and response and not target:
                found.setdefault(header, set()).add(response)
    return {header: ids.pop() for header, ids in found.items() if len(ids) == 1}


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

def load_repo(name: str) -> dict | None:
    folder = os.path.join(CACHE, name)
    meta_path = os.path.join(folder, "meta.json")
    if not os.path.exists(meta_path):
        return None
    meta = json.load(open(meta_path, encoding="utf-8"))
    sets = {}
    for path in meta["signalsets"]:
        sets[path] = json.load(io.open(os.path.join(folder, safe_name(path)), encoding="utf-8"))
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
FIRST_YEAR = {"VauxhallOpel-Corsa-e": 2020, "VauxhallOpel-Mokka": 2020}


def year_segments(repo: dict) -> tuple[list[tuple[int, int, tuple]], set]:
    """[(from, to, commands)], 0 = open end; commands are (path, index) in file order."""
    first = FIRST_YEAR.get(repo["name"])
    if first:
        repo = {**repo, "test_years": [y for y in repo["test_years"] if y >= first],
                "generations": [(a, b) for a, b in repo["generations"] if b is None or b >= first]}
    sets = repo["sets"]
    default = "signalsets/v3/default.json"
    special = {p: signalset_years(p) for p in sets if p != default}
    starts = [a for a, _ in repo["generations"] if a]
    ends = [b for _, b in repo["generations"] if b]
    open_high = not repo["generations"] or any(b is None for _, b in repo["generations"])
    known = starts + ends + list(repo["test_years"])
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
    top = max([hi] + [b + 1 for b in bounds]) if open_high else hi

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


def convert(stats: collections.Counter, unmatched: list, check: bool = True,
            sources: dict | None = None) -> list[str]:
    repos = json.load(open(os.path.join(CACHE, "repos.json"), encoding="utf-8"))
    catalog = load_catalog()
    aliases = load_aliases()
    makes = {entry["name"].lower(): entry["name"] for entry in repos if is_make_repo(entry["name"])}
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
        fallback = None
        if not any(d.get("commands") for d in repo["sets"].values()) and repo["tests"] and name in FALLBACK:
            make_repo = load_repo(makes[FALLBACK[name].lower()]) if FALLBACK[name].lower() in makes else None
            if make_repo and any(d.get("commands") for d in make_repo["sets"].values()):
                repo["sets"] = make_repo["sets"]
                fallback = (make_repo["name"], make_repo["commit"], repo["tests"])
        segments, used = year_segments(repo)
        # Every signal once: converted, or the reason it is not.
        converted: dict[tuple, tuple] = {}
        answers = known_responses(repo)
        for path, data in repo["sets"].items():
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
                    address = command_address(cmd)
                    if not address[2] and address[1] in answers:
                        address = (address[0], address[1], answers[address[1]], address[3])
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
                    standard = standard_did(address[0], signal.get("fmt", {}))
                    if standard:
                        signal = {**signal, "fmt": standard}
                        stats["corrected"] += 1
                    if make == "MG" and "fmt" in signal:
                        now = mg_fmt(address[0], signal["fmt"])
                        if now is None:
                            stats["skip: unproven"] += 1
                            continue
                        if now != signal["fmt"]:
                            signal = {**signal, "fmt": now}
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
        unrecorded = [not any((a == 0 or y >= a) and (b == 0 or y <= b) for y in repo["test_years"])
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
            cells = ["C", f"{mask:x}", request, header, response]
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
    return lines


# ---------------------------------------------------------------------------
# The data file: every command once, the cars point at them
# ---------------------------------------------------------------------------

MAGIC = b"OBDB2\n"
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
            _, mask, rest = line.split("\t", 2)
            cars[-1][1].append([int(mask, 16), ["C\t" + rest]])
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
        last, last_mask, total = -1, None, 0
        per_pack = [0] * (line.split("\t")[4].count(",") + 1)
        if len(per_pack) > 64:
            raise SystemExit(f"error: too many packs for the mask: {line}")
        for mask, text_lines, text in commands:
            number, count = numbers[text], len(text_lines) - 1
            step = number - last - 1
            step = step * 2 if step >= 0 else -step * 2 - 1
            refs += varint(step * 2 + (mask != last_mask))
            if mask != last_mask:
                refs += varint(mask)
            last, last_mask = number, mask
            total += count
            for i in range(len(per_pack)):
                per_pack[i] += count * (mask >> i & 1)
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
        refs, i, last, mask = part(cells[7], cells[8]), 0, -1, 0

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
                mask = number()
            step >>= 1
            last += 1 + (step >> 1 if step % 2 == 0 else -(step >> 1) - 1)
            first, *values = commands[last]
            out += [f"C\t{mask:x}\t{first[2:]}", *values]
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
    print(f"{stats['corrected']} signals differ from OBDb on purpose (CORRECTIONS, STANDARD_DIDS)")
    print(f"{stats['in the extended session']} imported signals are read in the extended session, "
          f"{stats['with extended addressing']} with extended addressing, "
          f"{stats['with a null bound']} can say \"no value\"")
    print(f"{len(unmatched)} vehicles without a catalog model"
          + (": " + ", ".join(unmatched) if "--verbose" in sys.argv else " (--verbose lists them)"))
    repos = [line.split("\t")[1] for line in lines if line.startswith("R\t")]
    write_attribution(repos, sources, stats, vehicles, skipped)
    return 0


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
equation that gives the same value as OBDb's own decoder; commands were split
into packs by model year. Signals that cannot be expressed that way were left
out ({reasons}).

Some signals differ from OBDb on purpose, see tools/gen_obdb.py for the
reasons. CORRECTIONS: {corrections_text()}. STANDARD_DIDS: where a signal set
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
{stats['in the extended session']} are engine values of Volkswagen group cars that OBDb reads in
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
                # Below 0 where OBDb's decoder stops at its default bound
                # (formula_min); the test case says what that decoder gives.
                own = obdb_decode(formula_min(signal["fmt"]), data)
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
