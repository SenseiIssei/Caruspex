#!/usr/bin/env bash
# Starts the container like compose.example.yaml does, sends it reports and
# prints what it needs. Mails nothing.
set -euo pipefail
dir=$(mktemp -d)
mkdir "$dir/spool"
chmod 777 "$dir/spool"
sed 's/^listen.*/listen = 0.0.0.0:8787/; /^mail_server/d' "$(dirname "$0")/config.example" > "$dir/config"
chmod 644 "$dir/config"
id=$(docker run -d --init --read-only --cap-drop ALL --security-opt no-new-privileges \
    --memory 32m --pids-limit 16 -p 127.0.0.1:8787:8787 \
    -v "$dir/config:/config:ro" -v "$dir/spool:/spool" caruspex-report-receiver)
trap 'docker logs "$id"; docker rm -f "$id" > /dev/null' EXIT
sleep 2
send() {
    curl -s -m 15 -o "$dir/answer" -w '%{http_code}' -H 'Content-Type: application/json' \
        --data-binary "$1" http://127.0.0.1:8787/
}
wanted() {
    [ "$1" = "$2" ] || { echo "expected $2, got $1"; exit 1; }
}
report='{"format":"caruspex-report","version":1,"kind":"test","app":"0"}'
wanted "$(send "$report")" 200
grep -Eq '^\{"number":"[A-Z0-9]{4}-[A-Z0-9]{4}"\}$' "$dir/answer"
for _ in $(seq 50); do wanted "$(send "$report")" 200; done
wanted "$(send '{}')" 422
wanted "$(curl -s -m 15 -o /dev/null -w '%{http_code}' http://127.0.0.1:8787/)" 405
python3 - "$dir/check.zip" <<'PY'
import os, sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w") as z:
    for name in ("report.txt", "report.json", "raw-log.jsonl"):
        z.writestr(zipfile.ZipInfo(name), os.urandom(650_000))
PY
file() {
    curl -s -m 40 -o "$dir/answer" -w '%{http_code}' -H 'Content-Type: application/zip' \
        --data-binary "@$1" http://127.0.0.1:8787/
}
for _ in $(seq 5); do wanted "$(file "$dir/check.zip")" 200; done
wanted "$(file "$dir/config")" 422
[ "$(find "$dir/spool/mails" -name '*.zip' | wc -l)" = 5 ]
if docker exec "$id" /bin/sh -c true > /dev/null 2>&1; then echo "a shell in the image"; exit 1; fi
[ "$(find "$dir/spool/mails" -name '*.txt' | wc -l)" = 1 ]

pid=$(pgrep -f '^/receiver /config$' | tail -1)
cpu() { awk '{print $14 + $15}' "/proc/$pid/stat"; }
before=$(cpu)
sleep 20
echo "CPU while idle for 20 s: $(($(cpu) - before)) ticks of 10 ms"
sudo grep -E '^(Rss|Private_Dirty|Pss):' "/proc/$pid/smaps_rollup"
docker image inspect -f 'image: {{.Size}} bytes' caruspex-report-receiver
