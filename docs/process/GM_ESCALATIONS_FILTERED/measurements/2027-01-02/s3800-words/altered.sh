#!/usr/bin/env bash
# Counts the minutes of `make queued-unstartable` over the GM's day on copies of the lane's log in which S2630's stop names a task.
# altered.sh <a bare copy of the repository with builder-pool.log, pool-hold.json and karo-lane/> <the karo-gate-lane to run>
set -euo pipefail
copy=$1 tool=$2
log=$copy/karo-lane/lane.jsonl
kept=$(mktemp)
cp "$log" "$kept"
trap 'cp "$kept" "$log"; rm -f "$kept"' EXIT
count() {
  (cd "$copy" && SINCE=2026-12-29T16:17:51Z UNTIL=2026-12-30T16:17:51Z "$tool" lane watchdog queued-unstartable) |
    grep -E '^NUMBER|^no number|not known whether it could start' | tr '\n' ' '
  echo
}
# alter <after> <why, in which @ is the real one>
alter() {
  jq -c --arg after "$1" --arg why "$2" \
    'if .move == "run-early" and .task == "standalone S2630" and .utc < "2026-12-30T16:17:51Z" then .why as $w | .after = $after | del(.until) | .why = ($why | sub("@"; $w)) else . end' \
    "$kept" > "$log"
}
printf 'as it was: '; count
alter 'standalone S2' '@'; printf 'after S2, its own words: '; count
alter 'standalone S2' '@, until S2 lands'; printf 'after S2, its own words and a landing: '; count
alter 'standalone S2' 'needs an Opus builder'; printf 'after S2, words that tell no wait: '; count
alter 'standalone S2' 'until S2 lands'; printf 'after S2, a landing alone: '; count
