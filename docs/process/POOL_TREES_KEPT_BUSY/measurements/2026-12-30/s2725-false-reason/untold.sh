#!/usr/bin/env bash
# From S3310 on a line that the work is out (`run-out`, told in place of the first `run-short`) counts as told.
# The stretches of empty builders' places said to have no task that could start, under a designation, with no `run-short` for its names.
# Usage: untold.sh <since, YYYY-MM-DDTHH:MM:SSZ>, from any tree of the clone. Reads the lane's and the pool's logs; writes a scratch file alone.
# Prints each such stretch with how many seconds after its pass began a builder's tree came free (none: none did in it), then the count,
# the count of all stretches so said, and how the places freed since a pass's last pick fared.
set -euo pipefail
since=${1:?the time to count from}
logs=$(git rev-parse --path-format=absolute --git-common-dir)
pool=$(mktemp)
trap 'rm -f "$pool"' EXIT
jq -Rc 'fromjson? | select(.event == "designated" or .event == "release" or .event == "builder-ended")
  | {utc, event, what, detail, tree: (.tree // "" | split("/") | last)}' "$logs/builder-pool.log" > "$pool"
jq -Rrn --arg since "$since" --slurpfile pool "$pool" '
  def names: split(", ") | map(select(. != ""));
  [inputs | fromjson? | select(.move == "run-places" or .move == "run-short" or (.move == "run-out" and (.at == "all" or .at == "part")))] as $moves
  | ($pool | map(select(.event == "designated"))) as $sets
  | ($pool | map(select(.event != "designated" and (.tree | startswith("b"))))) as $frees
  | [range(0; $moves | length) as $i | $moves[$i]
    | select(.utc >= $since and .move == "run-places" and .empty > 0)
    | {from: .utc, why, to: ([$moves[$i + 1:][] | select(.move == "run-places")][0].utc // (now | todate))}] as $empty
  | [$empty[] | select(.why | startswith("no task can start"))
    | . as $s
    | [$sets[] | select(.utc <= $s.to)] as $before
    | select(($before | length) > 0 and $before[-1].what != "ended")
    | ([$before[] | select(.what == "ended")][-1].utc // "") as $ended
    | ([$before[] | select(.detail != "")][-1].detail // "" | names) as $given
    | .told = ([$moves[] | select(.move == "run-short" and .utc > $ended and .utc <= $s.to and ($given - (.set | names)) == [])] + [$moves[] | select(.move == "run-out" and .utc > $ended and .utc <= $s.to)] != [])
    | .freed = [$frees[] | select(.utc >= $s.from and .utc <= $s.to) | (.utc | fromdate) - ($s.from | fromdate)][0]] as $said
  | ($said | map(select(.told | not))) as $untold
  | [$empty[] | select(.why | startswith("freed since")) | (.to | fromdate) - (.from | fromdate)] as $since_pick
  | ($untold[] | "\(.from) to \(.to): \(if .freed then "a tree came free \(.freed) s in" else "none" end)"),
    "untold: \($untold | length)", "all: \($said | length)",
    "freed since the last pick: \($since_pick | length)",
    "of those, longer than 300 s: \($since_pick | map(select(. > 300)) | length)"' "$logs/karo-lane/lane.jsonl"
