#!/usr/bin/env bash
# Counts the minutes of `make queued-unstartable` on copies of the status line's log in which a second count stands beside the first.
# altered.sh <a bare copy of the repository with builder-pool.log, pool-hold.json and karo-lane/> <the karo-gate-lane to run> <since> <until>
set -euo pipefail
copy=$1 tool=$2
export SINCE=$3 UNTIL=$4
log=$copy/karo-lane/queued-shown.jsonl
kept=$(mktemp)
cp "$log" "$kept"
trap 'cp "$kept" "$log"; rm -f "$kept"' EXIT
# count <what was altered> <the line's words, in which @ is the number shown; none leaves the log as it was>
count() {
  if [ -n "$2" ]; then
    jq -c --arg w "$2" '(.shown | tostring) as $n | .said = ($w | gsub("@"; $n))' "$kept" > "$log"
  fi
  printf '%s: ' "$1"
  (cd "$copy" && "$tool" lane watchdog queued-unstartable) |
    grep -E '^NUMBER|^no number|minutes not known, by no record|no task named for it' | cut -d, -f1 | tr '\n' ' '
  echo
}
count 'as it was' ''
count 'its own words kept' '6 / 6 builders active, @ queued · promotion: 3 queued'
count 'a second count' '6 / 6 builders active, @ queued, 1 designated queued for a date · promotion: 3 queued'
count 'the same in the hand-ins part' '6 / 6 builders active, @ queued · promotion: 3 queued, 1 designated queued for a date'
count 'the same under another word' '6 / 6 builders active, @ queued, 1 more waits for a date · promotion: 3 queued'
