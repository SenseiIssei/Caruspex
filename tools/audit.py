"""Known vulnerabilities in the dependencies (the Audit workflow).

    py -I tools/audit.py                  RustSec, npm and OSV
    py -I tools/audit.py --rust-json F --npm-json F   read saved reports instead
    py -I tools/audit.py --osv-only       only the Python and Android packages

Runs `cargo audit --json` (RustSec advisory database, every crate of
Cargo.lock) and `npm audit --omit=dev --package-lock-only --json` (only the
packages that end up in the interface). The Python packages of every
requirements file and the libraries and plugins named in the Gradle files are
looked up at osv.dev, which knows PyPI and Maven. What those libraries pull in
themselves is not looked up: Gradle keeps no lock file here. The run fails
when one of the three reports a vulnerability that is not accepted in
tools/audit_exceptions.toml.

RustSec warnings (unmaintained, unsound, yanked) are printed but do not fail
the run: they need a decision, not an emergency. Once the decision is made
it goes into tools/audit_exceptions.toml like an accepted vulnerability; the
warning is then printed as accepted instead of as an annotation, until the
entry expires.

An exception is for a finding that does not affect Caruspex (code path not
used, platform not built) or, for a warning, one that cannot be fixed yet,
and always has a reason and an expiry date. An expired exception fails the
run, so it is looked at again; one that matches nothing any more is reported
so it can be removed.
"""

from __future__ import annotations

import datetime
import json
import os
import re
import shutil
import subprocess
import sys
import time
import tomllib
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXCEPTIONS = os.path.join(ROOT, "tools", "audit_exceptions.toml")
GITHUB = os.environ.get("GITHUB_ACTIONS") == "true"
OSV = "https://api.osv.dev/v1/"


def note(kind: str, text: str) -> None:
    # In the CI the lines also become annotations on the run page.
    print(f"::{kind}::{text}" if GITHUB else f"{kind.upper()}: {text}")


def load_exceptions(today: datetime.date) -> tuple[list[dict], list[str]]:
    if not os.path.isfile(EXCEPTIONS):
        return [], []
    data = tomllib.load(open(EXCEPTIONS, "rb"))
    entries, problems = [], []
    for n, entry in enumerate(data.get("exception", []), 1):
        where = f"tools/audit_exceptions.toml, exception {n}"
        missing = [k for k in ("id", "package", "reason", "expires") if not entry.get(k)]
        if missing:
            problems.append(f"{where}: {', '.join(missing)} missing")
            continue
        if not isinstance(entry["expires"], datetime.date):
            problems.append(f"{where}: expires must be a date like 2027-03-31")
            continue
        if entry["expires"] < today:
            problems.append(f"{where} ({entry['id']}, {entry['package']}) expired on {entry['expires']}: check it again")
            continue
        if entry["expires"] > today + datetime.timedelta(days=366):
            problems.append(f"{where} ({entry['id']}): at most one year ahead")
            continue
        entries.append(entry)
    return entries, problems


def run_json(command: list[str], cwd: str) -> dict:
    executable = shutil.which(command[0])
    if executable is None:
        raise SystemExit(f"{command[0]} is not installed")
    result = subprocess.run([executable, *command[1:]], cwd=cwd, capture_output=True, text=True, encoding="utf-8")
    try:
        return json.loads(result.stdout)
    except json.JSONDecodeError:
        raise SystemExit(f"{' '.join(command)} gave no report:\n{result.stderr}")


def rust_findings(report: dict) -> tuple[list[dict], list[dict]]:
    findings = []
    for item in report.get("vulnerabilities", {}).get("list", []):
        advisory = item["advisory"]
        findings.append({
            "ids": {advisory["id"], *advisory.get("aliases", [])},
            "package": item["package"]["name"],
            "text": f"{advisory['id']} in {item['package']['name']} {item['package']['version']}: {advisory['title']}"
                    f" (fixed in {', '.join(item.get('versions', {}).get('patched', [])) or 'no version yet'}) {advisory.get('url') or ''}".rstrip(),
        })
    warnings = []
    for kind, items in sorted(report.get("warnings", {}).items()):
        for item in items:
            # A yanked crate has no advisory, so no id an exception could name.
            advisory = item.get("advisory") or {}
            warnings.append({
                "ids": {advisory["id"], *advisory.get("aliases", [])} if advisory.get("id") else set(),
                "package": item["package"]["name"],
                "text": f"{kind}: {item['package']['name']} {item['package']['version']}"
                        f" {advisory.get('id', '')} {advisory.get('title', '')}".rstrip(),
            })
    return findings, warnings


def matching(exceptions: list[dict], finding: dict) -> int | None:
    return next((i for i, e in enumerate(exceptions)
                 if e["id"] in finding["ids"] and e["package"] == finding["package"]), None)


def npm_findings(report: dict) -> list[dict]:
    findings = []
    for name, item in sorted(report.get("vulnerabilities", {}).items()):
        for via in item.get("via", []):
            if not isinstance(via, dict):
                continue  # only points at another package of the list
            ghsa = re.search(r"GHSA(-[23456789cfghjmpqrvwx]{4}){3}", via.get("url", ""))
            ident = ghsa.group(0) if ghsa else str(via.get("source"))
            findings.append({
                "ids": {ident, str(via.get("source"))},
                "package": name,
                "text": f"{ident} in {name} {item.get('range', '')} ({via.get('severity')}): {via.get('title')} {via.get('url', '')}".rstrip(),
            })
    return findings


def osv_packages() -> list[tuple[str, str, str, str]]:
    """(ecosystem, name, version, file) of every pinned Python and Gradle package."""
    listed = subprocess.run(["git", "ls-files", "*requirements*.txt", "*.gradle", "*.gradle.kts"], cwd=ROOT,
                            capture_output=True, text=True, encoding="utf-8", check=True).stdout.splitlines()
    packages = []
    for path in listed:
        text = open(os.path.join(ROOT, path), encoding="utf-8").read()
        if path.endswith(".txt"):
            found = [("PyPI", name, version) for name, version in
                     re.findall(r"^([A-Za-z0-9._-]+)==([^\s;\\]+)", text, re.M)]
        else:
            found = [("Maven", name, version) for name, version in
                     re.findall(r"""^[^/\n]*["']([\w.-]+:[\w.-]+):([\w.-]+)["']""", text, re.M)]
        packages += [(*package, path) for package in found]
    return packages


def osv_request(path: str, body: dict | None = None) -> dict:
    data = json.dumps(body).encode() if body is not None else None
    for wait in (5, 20, None):
        try:
            request = urllib.request.Request(OSV + path, data, {"Content-Type": "application/json"})
            with urllib.request.urlopen(request, timeout=30) as answer:
                return json.load(answer)
        except (OSError, json.JSONDecodeError) as error:
            if wait is None:
                raise SystemExit(f"osv.dev gave no answer: {error}")
            time.sleep(wait)
    raise AssertionError


def osv_findings(packages: list[tuple[str, str, str, str]]) -> list[dict]:
    if not packages:
        return []
    queries = [{"package": {"ecosystem": e, "name": n}, "version": v} for e, n, v, _ in packages]
    results = osv_request("querybatch", {"queries": queries}).get("results", [])
    if len(results) != len(packages):
        raise SystemExit("osv.dev answered for a different number of packages")
    findings, seen = [], set()
    for (_, name, version, path), result in zip(packages, results):
        for entry in result.get("vulns", []):
            advisory = osv_request(f"vulns/{entry['id']}")
            ids = {advisory["id"], *advisory.get("aliases", [])}
            # PyPI's own database repeats the entries of GitHub's.
            if any((i, name) in seen for i in ids):
                continue
            seen |= {(i, name) for i in ids}
            findings.append({
                "ids": ids,
                "package": name,
                "text": f"{advisory['id']} in {name} {version} ({path}): {advisory.get('summary', 'no summary')}"
                        f" https://osv.dev/vulnerability/{advisory['id']}",
            })
    return findings


def main() -> int:
    arguments = sys.argv[1:]
    today = datetime.date.today()
    exceptions, problems = load_exceptions(today)

    osv_only = "--osv-only" in arguments
    packages = osv_packages()
    if osv_only:
        rust = npm = {"vulnerabilities": {}}
    elif "--rust-json" in arguments:
        rust = json.load(open(arguments[arguments.index("--rust-json") + 1], encoding="utf-8"))
    else:
        rust = run_json(["cargo", "audit", "--json"], ROOT)
    if osv_only:
        pass
    elif "--npm-json" in arguments:
        npm = json.load(open(arguments[arguments.index("--npm-json") + 1], encoding="utf-8"))
    else:
        npm = run_json(["npm", "audit", "--omit=dev", "--package-lock-only", "--json"], os.path.join(ROOT, "app"))
    if "vulnerabilities" not in rust or "vulnerabilities" not in npm:
        print("an audit report has no 'vulnerabilities' part (no network?)", file=sys.stderr)
        return 1

    found, warnings = rust_findings(rust)
    found += npm_findings(npm)
    found += osv_findings(packages)
    used: set[int] = set()
    failing = []
    for finding in found:
        match = matching(exceptions, finding)
        if match is None:
            failing.append(finding["text"])
        else:
            used.add(match)
            print(f"accepted until {exceptions[match]['expires']}: {finding['text']} ({exceptions[match]['reason']})")
    # Warnings never fail the run; an exception only records the decision.
    for warning in warnings:
        match = matching(exceptions, warning)
        if match is None:
            note("warning", f"RustSec {warning['text']}")
        else:
            used.add(match)
            print(f"accepted until {exceptions[match]['expires']}: RustSec {warning['text']}")
    for i, entry in enumerate(exceptions):
        if i not in used and not osv_only:
            note("notice", f"exception {entry['id']} ({entry['package']}) matches nothing any more, remove it")

    db = rust.get("database", {})
    print(f"RustSec database {db.get('last-commit', '?')[:12]} ({db.get('advisory-count', '?')} advisories), "
          f"{rust.get('lockfile', {}).get('dependency-count', '?')} crates; "
          f"npm production packages: {npm.get('metadata', {}).get('dependencies', {}).get('prod', '?')}; "
          f"Python and Gradle packages: {len(packages)}")
    for text in problems + failing:
        note("error", text)
    if failing:
        print(f"\n{len(failing)} vulnerability finding(s). Update the dependency (cargo update -p NAME, npm update NAME),"
              " or, if Caruspex is not affected, add an exception with reason and expiry to tools/audit_exceptions.toml"
              " (see SECURITY.md).", file=sys.stderr)
    if problems or failing:
        return 1
    print("no open vulnerabilities")
    return 0


if __name__ == "__main__":
    sys.exit(main())
