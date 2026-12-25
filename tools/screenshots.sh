#!/usr/bin/env bash
# Takes the README screenshots with the built-in demo car.
#
#   tools/screenshots.sh de      German, into docs/de/
#   tools/screenshots.sh en      English, into docs/
#
# Needs the release build of the app (cargo build --release -p caruspex-app
# or tools/package.sh), or a finished one from the releases page named in
# SHOT_APP. Runs in a throwaway profile folder, so your own garage, settings
# and open window stay untouched. SHOT_WINDOW_POS places the windows (default: on a monitor left
# of the main one, so the main screen stays free); they never take the focus.
set -euo pipefail

lang="${1:-de}"
here="$(cd "$(dirname "$0")/.." && pwd)"
app="${SHOT_APP:-$here/target/release/caruspex}"
[ -x "$app" ] || [ -n "${SHOT_APP:-}" ] || app="$here/target/release/caruspex.exe"
[ -x "$app" ] || { echo "build the app first: cargo build --release -p caruspex-app" >&2; exit 1; }
out="$here/docs"
[ "$lang" = "de" ] && out="$here/docs/de"
mkdir -p "$out"

profile="$(mktemp -d)"
trap 'rm -rf "$profile"' EXIT
mkdir "$profile/config"
echo '{"setupDone":true,"checkUpdates":false,"updateChoiceMade":true}' > "$profile/config/settings.json"
command -v cygpath >/dev/null && profile="$(cygpath -m "$profile")"
pos="${SHOT_WINDOW_POS:--1880,40}"
size="1440x920"

shot() {   # name page delay
    local file="$out/screenshot-$1.png"
    command -v cygpath >/dev/null && file="$(cygpath -w "$file")"
    # WebView2 now and then does not hand over a picture within the 20 s the
    # app waits (seen about once in 20 shots on a busy machine, not
    # reproducible on its own): such a shot is taken again, at most twice.
    local try
    for try in 1 2 3; do
        if CARUSPEX_PROFILE_DIR="$profile" CARUSPEX_GARAGE="$profile/garage.json" "$app" --theme dark --mode pro --language "$lang" --demo --page "$2" \
            --window-pos "$pos" --size "$size" --shot "$file" --shot-delay "$3"; then
            return 0
        fi
        echo "screenshot $1: attempt $try failed" >&2
    done
    return 1
}

# One after the other: every window sits at the same spot.
shot overview start 7000
shot faults faults 7000
shot live live-run 16000
shot health health-run 24000
shot adapter adapter-run 9000
shot ecus ecus-run 24000
shot vehicles vehicles 11000
shot connect connect 11000
shot battery battery 7000
shot todo todo 8000
shot used-car used-car-run 30000
shot xray xray-scan 26000
shot tune tune-demo 7000
echo "screenshots in $out"
