#!/usr/bin/env bash
# Finds each time the work ran out with every builder's place empty, whether the session was told of it, and what the rule would have said.
# Usage: outs.sh <since, YYYY-MM-DDTHH:MM:SSZ>, from any tree of the clone. Reads the lane's log alone and writes nothing.
# A time shorter than 10 minutes (a GUESS) is not counted as untold: promotion may have been at work, which the log does not say here.
set -euo pipefail
since=${1:?the time to count from}
log=$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/lane.jsonl
jq -Rrn --arg since "$since" '
  [inputs | fromjson? | select(.event == "move" and (.move == "run-places" or .move == "run-out" or .move == "run-dispatch") and .utc >= $since)] as $m
  | [$m[] | select(.move == "run-places")] as $p
  | [range(0; $p | length) as $i | $p[$i]
    | {from: .utc, to: ($p[$i + 1].utc // (now | todate)), empty, builders, none: (.why | startswith("no task can start"))}] as $s
  | [$s[] | select(.none and .empty == .builders)] as $all
  | [$all[] | . as $x | select((.to | fromdate) - (.from | fromdate) > 600)
    | select([$m[] | select(.move == "run-out" and .at == "all" and .utc <= $x.to)] | length == 0
        or ([$m[] | select(.move == "run-out" and .utc <= $x.to)][-1].at != "all"))] as $untold
  | [$m[] | select(.move == "run-dispatch" or (.move == "run-out" and .at == "all"))] as $d
  | [range(1; $d | length) as $i | select($d[$i].move == "run-out" and $d[$i - 1].move == "run-out")] as $twice
  | (reduce $s[] as $x ({at: "none", all: 0, part: 0};
      if $x.empty == 0 then (if .at == "all" or .at == "begun" then .at = "none" else . end)
      elif ($x.none | not) then (if .at == "all" then .at = "begun" else . end)
      elif $x.empty == $x.builders then (if .at == "all" then . else .at = "all" | .all += 1 end)
      elif .at == "all" then .at = "begun"
      elif .at == "none" then .at = "part" | .part += 1
      else . end)) as $rule
  | ($untold[] | "untold: \(.from) to \(.to)"),
    "times every place stood empty: \($all | length)",
    "of them over 10 minutes and untold: \($untold | length)",
    "told twice with no builder started between: \($twice | length)",
    "times told: \([$m[] | select(.move == "run-out" and (.at == "all" or .at == "part"))] | length)",
    "by the rule: all \($rule.all), part \($rule.part)"' "$log"
