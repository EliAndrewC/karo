#!/usr/bin/env bash
# Counts the times the session was told that the work ran out whole though no builder had been briefed since the last time, whoever briefs them.
# Usage: twice.sh <since, YYYY-MM-DDTHH:MM:SSZ>, from any tree of the clone. Reads the lane's and the pool's logs and writes nothing.
set -euo pipefail
since=${1:?the time to count from}
common=$(git rev-parse --path-format=absolute --git-common-dir)
{ grep -h '"run-out"' "$common/karo-lane/lane.jsonl" || true; grep -h '"brief"' "$common/builder-pool.log" || true; } | jq -Rrn --arg since "$since" '
  [inputs | fromjson? | select(.utc >= $since)
    | if .event == "move" and .move == "run-out" and .at == "all" then {utc, k: "out"} elif .event == "brief" then {utc, k: "brief"} else empty end]
  | sort_by(.utc) as $m
  | "told whole: \([$m[] | select(.k == "out")] | length)",
    "told whole twice with no builder briefed between: \([range(1; $m | length) | select($m[.].k == "out" and $m[. - 1].k == "out")] | length)"'
