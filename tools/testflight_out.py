"""Tells the iPhone app that a version can be installed from TestFlight.

    py -I tools/testflight_out.py 0.42.0            show what would be uploaded
    py -I tools/testflight_out.py 0.42.0 --upload   put it into the release

Run it once Apple has let the build of a release through and testers can get
it. It puts testflight.json into the release: latest.json without the packages.
The iPhone app reads that file (app/src-tauri/src/update.rs) and stays silent
while it is missing, so nobody is sent to TestFlight before the version is there.
Needs gh with write access to the repository.
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile

REPO = "SenseiIssei/Caruspex"


def gh(*arguments: str) -> str:
    return subprocess.run(["gh", *arguments], check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout


def without_packages(latest: dict, version: str) -> dict:
    if latest.get("version") != version:
        sys.exit(f"latest.json is for {latest.get('version')}, not {version}")
    return {key: latest[key] for key in ("version", "notes", "pub_date") if key in latest}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("version")
    parser.add_argument("--upload", action="store_true")
    options = parser.parse_args()

    tag = f"v{options.version}"
    newest = json.loads(gh("api", f"repos/{REPO}/releases/latest"))["tag_name"]
    if newest != tag:
        sys.exit(f"the newest release is {newest}; the app only looks there")
    latest = json.loads(gh("release", "download", tag, "-R", REPO, "-p", "latest.json", "-O", "-"))
    manifest = without_packages(latest, options.version)
    print(f"testflight.json for {manifest['version']}, {len(manifest.get('notes', ''))} characters of notes")
    if not options.upload:
        print("not uploaded, that needs --upload")
        return
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "testflight.json")
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            json.dump(manifest, f, ensure_ascii=False, indent=2)
            f.write("\n")
        gh("release", "upload", tag, path, "-R", REPO, "--clobber")
    print(f"uploaded to {tag}")


if __name__ == "__main__":
    main()
