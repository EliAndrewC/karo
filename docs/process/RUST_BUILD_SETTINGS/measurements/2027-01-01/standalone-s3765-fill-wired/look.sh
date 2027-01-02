#!/bin/bash
# S3765: of the moves make promotion-fix made since a time, how many filled the shared compiler cache first, how many did not, and the longest fill.
# usage: look.sh <from, ISO>
log=$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/lane.jsonl
jq -s -r --arg from "$1" '[.[] | select(.event == "run" and .repair and .utc > $from) | [.checks[]? | select(.target == "rust-fill")]] as $moves
  | ([$moves[] | select(any(.[]; .code == 0))] | length) as $filled
  | "FILLED \($filled) of \($moves | length)\nUNFILLED \(($moves | length) - $filled)\nLONGEST FILL \([$moves[][].minutes // 0] | max // 0) min"' "$log"
