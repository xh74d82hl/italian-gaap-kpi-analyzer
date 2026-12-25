#!/usr/bin/env bash
# Regenerates the app screenshots shown on the landing page (site/assets/app-*.png)
# and the indicator list in site/index.html. See site/README.md.
#
# It builds the app from this checkout, starts it, drives it with headless
# Chromium through "select KPIs -> input -> results" using the synthetic
# balance sheet in demo-balance.json, then stops it.
#
# Requirements: cargo, Node 22+, Chromium (set CHROMIUM=/path/to/binary if it
# is not `chromium-browser`). No network access is needed once cargo has the
# dependencies: the app serves its own styles and icons.
#
# Usage:
#   site/tools/screenshots.sh              # build, run, capture
#   KPI_BIN=/path/to/binary site/tools/screenshots.sh   # skip the build
#   KPI_URL=http://127.0.0.1:5001 site/tools/screenshots.sh   # app already running
set -euo pipefail

tools_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_dir="$(cd "$tools_dir/../.." && pwd)"
out_dir="$repo_dir/site/assets"
# The address is a constant in src/main.rs (BIND_ADDRESS).
default_url="http://127.0.0.1:5001"
mkdir -p "$out_dir"

server_pid=""
cleanup() {
  if [ -n "$server_pid" ]; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
  fi
}
trap cleanup EXIT

if [ -n "${KPI_URL:-}" ]; then
  url="$KPI_URL"
else
  url="$default_url"
  if curl -s -o /dev/null --max-time 2 "$url/"; then
    echo "something already answers on $url: stop it, or pass KPI_URL=$url to use it" >&2
    exit 1
  fi
  if [ -z "${KPI_BIN:-}" ]; then
    # Several checkouts can share one CARGO_TARGET_DIR; cargo then judges
    # freshness by file times and may keep a binary built from another
    # checkout. Touching both crate roots makes it rebuild from this one.
    touch "$repo_dir/src/main.rs" "$repo_dir/src/lib.rs"
    (cd "$repo_dir" && cargo build)
    KPI_BIN="${CARGO_TARGET_DIR:-$repo_dir/target}/debug/italian-gaap-kpi-analyzer"
  fi
  "$KPI_BIN" &
  server_pid=$!
fi

for _ in $(seq 1 150); do
  if curl -s -o /dev/null --max-time 2 "$url/"; then
    break
  fi
  if [ -n "$server_pid" ] && ! kill -0 "$server_pid" 2>/dev/null; then
    echo "the app stopped before answering on $url (is the port already in use?)" >&2
    exit 1
  fi
  sleep 0.2
done
curl -s -o /dev/null --max-time 2 "$url/" || { echo "no answer from $url after 30 seconds" >&2; exit 1; }

node "$tools_dir/app-shots.mjs" "$url" "$out_dir"
ls -l "$out_dir"/app-*.png
