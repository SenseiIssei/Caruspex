"""Guards the documents and checks for the Cyber Resilience Act (docs/cra).

    py -I tools/check_cra.py

Reads files of the repository only, no network, well under a second. Fails when

- a document is missing, or the version in its "Status:" line is more than
  MAX_BEHIND minor versions behind the newest file in changelog/ (from
  NOTICE_BEHIND on it only says so),
- a check that docs/cra/requirements.md relies on is gone from the workflows,
  was switched off or may fail without anybody noticing (CHECKS),
- an action is not pinned by its commit SHA,
- a value in a workflow holds ": " without quotes: GitHub then refuses the
  whole file, and a workflow that only runs on main fails there unseen,
- a file with dependencies is known to neither the audit nor Dependabot,
- a platform has no SBOM,
- the fingerprint of the Android certificate differs between SECURITY.md and
  the build,
- docs/cra or SECURITY.md name a file, a page or a heading that does not exist.

When a check moves on purpose, change CHECKS here and the row in
docs/cra/requirements.md in the same pull request. A status line is only
raised after reading the document again.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import sbom  # noqa: E402  (py -I leaves the folder of the script out)

GITHUB = os.environ.get("GITHUB_ACTIONS") == "true"

# Minor versions appear every few days: ten are about three weeks.
MAX_BEHIND = 10
NOTICE_BEHIND = 7

DOCUMENTS = ["scope", "requirements", "risk-assessment", "support", "user-information", "release-checklist", "incident"]

# Workflow -> job -> what has to be in it.
CHECKS = {
    "build.yml": {
        "checks": ["python tools/check_cra.py", "python tools/gen_notices.py --check",
                   "cargo clippy --workspace --all-targets --keep-going -- -D warnings"],
        "sanitizers": ["-Zsanitizer=address", "-Zub-checks=yes", "toolchain: nightly-20"],
        "build": ["cargo test --workspace", "tools/smoke_test.sh"],
        "sbom": ["python tools/sbom.py --check", "python tools/sbom.py --out"],
        "audit": ["uses: ./.github/workflows/audit.yml", "if: startsWith(github.ref, 'refs/tags/v')"],
        "android": ["apksigner\" verify", '"$certificates" = "$APK_CERTIFICATE"'],
        "android-release": ["actions/attest-build-provenance@", "-provenance-android.sigstore.json", "SHA256SUMS", "*.cdx.json"],
        "release": ["needs: [build, sbom, sanitizers, audit]", "tauri signer sign", "python tools/release_assets.py",
                    "actions/attest-build-provenance@", "SHA256SUMS", "--require-hashes"],
    },
    "ios.yml": {
        "ios": ["(serialport|io-kit-sys|ureq|rustls|ring)", "PrivacyInfo.xcprivacy"],
        "audit": ["uses: ./.github/workflows/audit.yml", "if: startsWith(github.ref, 'refs/tags/v')"],
        "ios-testflight": ["needs: [ios, audit]", "environment: app-store"],
    },
    "audit.yml": {
        "": ["schedule:", "- cron:", "workflow_call:", "pull_request:"],
        "audit": ["run: python tools/audit.py"],
    },
    "pages.yml": {
        "build": ["include-hidden-files: true", "test -s _site/.well-known/security.txt"],
    },
}

# Files with dependencies -> the Dependabot ecosystem and folder that watch
# them. tools/audit.py reads the two lock files and finds the requirements and
# Gradle files by itself.
DEPENDENCIES = {
    "Cargo.lock": ("cargo", "/"),
    "app/package-lock.json": ("npm", "/app"),
    "docs/site/requirements.txt": ("pip", "/docs/site"),
    "tools/requirements-release.txt": ("pip", "/tools"),
    "app/src-tauri/gen/android/app/build.gradle.kts": ("gradle", "/app/src-tauri/gen/android"),
    "app/src-tauri/gen/android/build.gradle.kts": ("gradle", "/app/src-tauri/gen/android"),
    "app/src-tauri/gen/android/buildSrc/build.gradle.kts": ("gradle", "/app/src-tauri/gen/android"),
}
# No packages in them: the Podfile names no pod, the vendor drivers are a test.
WITHOUT_DEPENDENCIES = {"app/src-tauri/gen/apple/Podfile", "crates/caruspex-net/fake-can-vendors/Cargo.lock"}
DEPENDENCY_FILE = re.compile(
    r"(^|/)(Cargo\.lock|package-lock\.json|npm-shrinkwrap\.json|yarn\.lock|pnpm-lock\.yaml|bun\.lockb?|[^/]*requirements[^/]*\.txt"
    r"|pyproject\.toml|uv\.lock|poetry\.lock|Pipfile\.lock|Gemfile\.lock|go\.sum|Podfile|Package\.resolved|build\.gradle(\.kts)?)$")

PLATFORMS = {"windows-x64", "linux-x86_64", "macos", "android-arm64", "ios-arm64"}


def read(path: str) -> str:
    try:
        return open(os.path.join(ROOT, path), encoding="utf-8").read()
    except FileNotFoundError:
        return ""


def without_comments(text: str) -> str:
    return "\n".join(line for line in text.split("\n") if not line.lstrip().startswith("#"))


def jobs(workflow: str) -> dict[str, str]:
    """The text of every job, and under "" what stands before them."""
    head, _, rest = without_comments(workflow).partition("\njobs:\n")
    parts = re.split(r"^  ([\w-]+):[ ]*$", rest, flags=re.M)
    return {"": head, **dict(zip(parts[1::2], parts[2::2]))}


def minor(version: str) -> tuple[int, int]:
    return tuple(int(n) for n in version.split(".")[:2])


def check_documents(problems: list[str], notices: list[str]) -> None:
    released = {minor(f[:-3]) for f in os.listdir(os.path.join(ROOT, "changelog")) if re.fullmatch(r"\d+\.\d+\.\d+\.md", f)}
    for name in DOCUMENTS:
        path = f"docs/cra/{name}.md"
        text = read(path)
        if not text:
            problems.append(f"{path} is missing")
            continue
        status = re.search(r"^Status: \d{1,2} [A-Z][a-z]+ 20\d\d, Caruspex (\d+\.\d+)\.", text, re.M)
        if not status:
            problems.append(f"{path}: no line 'Status: 23 December 2026, Caruspex 0.31.'")
            continue
        behind = sum(1 for v in released if v > minor(status[1]))
        if behind >= NOTICE_BEHIND:
            (problems if behind > MAX_BEHIND else notices).append(
                f"{path} was last read for {status[1]}, {behind} versions ago (at most {MAX_BEHIND}): read it again, then raise the status line")


def broken_values(workflow: str) -> list[str]:
    """Values that YAML reads as a second key. Blocks (| and >) may hold anything."""
    found, block = [], None
    for line in workflow.split("\n"):
        indent = len(line) - len(line.lstrip())
        if not line.strip() or (block is not None and indent > block):
            continue
        block = None
        value = re.match(r"\s*(?:- )*(?:[\w-]+: +)?(.*)", line)[1]
        if re.match(r"[|>]", value):
            block = indent
        elif not re.match(r"[\"'\[{#]", value) and re.search(r":\s", re.split(r"\s#", value)[0]):
            found.append(line.strip())
    return found


def check_workflows(problems: list[str]) -> None:
    folder = os.path.join(ROOT, ".github", "workflows")
    for name, expected in CHECKS.items():
        found = jobs(read(f".github/workflows/{name}"))
        for job, markers in expected.items():
            where = f".github/workflows/{name}" + (f", job {job}" if job else "")
            if job not in found:
                problems.append(f"{where} is missing")
                continue
            problems += [f"{where}: '{m}' is missing" for m in markers if m not in found[job]]
            if job and re.search(r"continue-on-error: *(?!false)\S|\bif: *(false|\$\{\{ *false)", found[job]):
                problems.append(f"{where} is switched off or may fail without stopping anything")
            problems += [f"{where}: the result of '{m}' is thrown away" for m in markers
                         for line in found[job].split("\n") if m in line and re.search(r"\|\| *(true|:)\s*$", line)]
    for name in sorted(os.listdir(folder)):
        problems += [f".github/workflows/{name}: put '{line}' in quotes or below 'run: |', YAML takes the ': ' for a new key"
                     for line in broken_values(read(f".github/workflows/{name}"))]
        for action in re.findall(r"^\s*(?:- )?uses: *(.+)$", read(f".github/workflows/{name}"), re.M):
            if not action.startswith("./") and not re.match(r"[\w./-]+@[0-9a-f]{40} # v\d", action):
                problems.append(f".github/workflows/{name}: '{action}' is not pinned by commit SHA with the version as a comment")
    if "python_bin tools/check_cra.py" not in read("tools/check_all.sh"):
        problems.append("tools/check_all.sh does not run tools/check_cra.py")


def check_dependencies(problems: list[str]) -> None:
    listed = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout
    dependabot = without_comments(read(".github/dependabot.yml"))
    watched = set()
    for entry in dependabot.split("- package-ecosystem: ")[1:]:
        ecosystem = entry.split("\n", 1)[0].strip()
        folders = re.search(r"director(?:y|ies): *\[?([^\]\n]+)", entry)
        watched |= {(ecosystem, f.strip()) for f in (folders[1].split(",") if folders else [])}
    for path in listed.splitlines():
        if not DEPENDENCY_FILE.search(path) or path in WITHOUT_DEPENDENCIES:
            continue
        if path not in DEPENDENCIES:
            problems.append(f"{path}: new file with dependencies. Teach tools/audit.py and .github/dependabot.yml about it, then DEPENDENCIES in tools/check_cra.py")
        elif DEPENDENCIES[path] not in watched:
            problems.append(f"{path}: Dependabot does not watch {DEPENDENCIES[path][1]} ({DEPENDENCIES[path][0]})")
    for path in WITHOUT_DEPENDENCIES:
        text = read(path)
        if path.endswith(".lock") and any("source" in p for p in tomllib.loads(text).get("package", [])):
            problems.append(f"{path} has packages from outside now, no audit reads it")
        if path.endswith("Podfile") and re.search(r"^\s*pod\s", text, re.M):
            problems.append(f"{path} has pods now, no audit reads them")
    for platform in sorted(PLATFORMS ^ set(sbom.PLATFORMS)):
        problems.append(f"SBOM platforms: '{platform}' is only in one of tools/sbom.py and tools/check_cra.py")


def check_fingerprint(problems: list[str]) -> None:
    build = re.search(r"^ +APK_CERTIFICATE: ([0-9a-f]{64})$", read(".github/workflows/build.yml"), re.M)
    if not build or f"\n{build[1]}\n" not in read("SECURITY.md"):
        problems.append("the fingerprint of the Android certificate is not the same in SECURITY.md and build.yml (APK_CERTIFICATE)")


def anchors(text: str) -> set[str]:
    return {re.sub(r"[^\w\- ]", "", h.lower()).strip().replace(" ", "-") for h in re.findall(r"^#+ (.+)$", text, re.M)}


def check_references(problems: list[str]) -> None:
    for path in [f"docs/cra/{name}.md" for name in DOCUMENTS] + ["SECURITY.md"]:
        text = read(path)
        for target, anchor in re.findall(r"\]\((?!https?:)([^)#]*)(?:#([^)]*))?\)", text):
            file = os.path.normpath(os.path.join(os.path.dirname(path), target)).replace("\\", "/") if target else path
            if not os.path.exists(os.path.join(ROOT, file)):
                problems.append(f"{path}: {target} does not exist")
            elif anchor and file.endswith(".md") and anchor not in anchors(read(file)):
                problems.append(f"{path}: {file} has no heading #{anchor}")
        for file in re.findall(r"`((?:app|crates|tools|docs|data|\.github)/[^`*<> ]+)`", text):
            if not os.path.exists(os.path.join(ROOT, file)):
                problems.append(f"{path}: {file} does not exist")


def main() -> int:
    problems: list[str] = []
    notices: list[str] = []
    check_documents(problems, notices)
    check_workflows(problems)
    check_dependencies(problems)
    check_fingerprint(problems)
    check_references(problems)
    for kind, texts in (("notice", notices), ("error", problems)):
        for text in texts:
            print(f"::{kind}::{text}" if GITHUB else f"{kind.upper()}: {text}")
    if problems:
        return 1
    print(f"docs/cra: {len(DOCUMENTS)} documents current, {sum(len(m) for jobs_ in CHECKS.values() for m in jobs_.values())} checks in place")
    return 0


if __name__ == "__main__":
    sys.exit(main())
