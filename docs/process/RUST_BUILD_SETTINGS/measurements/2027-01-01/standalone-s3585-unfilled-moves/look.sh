#!/bin/bash
# S3585: of the moves make promotion-fix made since a time, how many filled the shared compiler cache before them, and how many did not.
# usage: look.sh <from, ISO>
log=$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/lane.jsonl
jq -s -r --arg from "$1" '[.[] | select(.event == "run" and .repair and .utc > $from)] | length as $n
  | ([.[] | select(any(.checks[]?; .target == "rust-fill" and .code == 0))] | length) as $f
  | "FILLED \($f) of \($n)\nUNFILLED \($n - $f)"' "$log"
