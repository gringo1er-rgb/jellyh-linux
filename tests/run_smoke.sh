#!/usr/bin/env bash
# Smoke test headless : fixture Jellyfin simulé + JellyH sous Xvfb.
set -euo pipefail
cd "$(dirname "$0")/.."
BIN=${JELLYH_BIN:-target/debug/jellyh}
OUT=$(mktemp -d)
node tests/fixture.cjs "$OUT/fixture.url" >"$OUT/fixture.log" 2>&1 &
FIXPID=$!
trap 'kill "$FIXPID" 2>/dev/null || true; rm -rf "$OUT"' EXIT
for _ in $(seq 1 50); do [ -s "$OUT/fixture.url" ] && break; sleep 0.1; done
FIX=$(cat "$OUT/fixture.url")
echo "Fixture Jellyfin : $FIX"
export WEBKIT_DISABLE_COMPOSITING_MODE=1
xvfb-run -a -s "-screen 0 1280x800x24" "$BIN" --smoke "$FIX"
