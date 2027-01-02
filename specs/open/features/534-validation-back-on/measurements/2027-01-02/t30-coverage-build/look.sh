#!/usr/bin/env bash
# Counts, since $1, validation's coverage builds (the lane's tree), the share of the libraries they asked for that the cache served, and how many were red.
cd "$(git rev-parse --path-format=absolute --git-common-dir)/karo-events" || exit 2
find . -name '*.jsonl' -newermt "$1" -exec grep -ah '"step":"cover-build"' {} + | grep -a '"clone":"[^"]*/land"' | jq -rRn --arg since "$1" '
  [inputs | fromjson? | select(.t0 >= $since)] as $b
  | [$b[].units[]? | select((.kind // "") | startswith("lib"))] as $l
  | "BUILDS \($b | length)",
    "SERVED \(if ($l | length) == 0 then 100 else 100 * ([$l[] | select(.served)] | length) / ($l | length) | floor end) of 100 (\($l | length) libraries)",
    "RED \([$b[] | select(.code != 0)] | length)"'
