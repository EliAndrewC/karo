#!/bin/bash
# S3259's three figures since a time: how often the lowest library was compiled again for an edit of the project's names or push rows, the
# share of what tasks asked the shared compiler cache for that it served, and how many commits edited those two files.
# usage: look.sh <from, ISO>
from=$1
logs=$(git rev-parse --path-format=absolute --git-common-dir)/karo-events
rows() { grep -h "$1" "$logs"/*.jsonl 2>/dev/null | jq -c --arg from "$from" 'select(.t1 > $from and (.clone // "" | test("/b[0-9]+$")))'; }
rows '"units"' | jq -s '[.[] | select(any(.units[]; .crate == "karo_project" and (.kind | startswith("lib"))
  and (.why // "" | test("settings/project/(names|push)[.]toml"))))] | length | "REBUILT \(.)"' -r
rows '"shared-build"' | jq -s '[.[] | select(.task)] | (map(.hits) | add // 0) as $h | (map(.misses) | add // 0) as $m
  | if $h + $m == 0 then "SERVED 100 (nothing asked)" else "SERVED \(100 * $h / ($h + $m) | floor) of 100, \($h) of \($h + $m)" end' -r
echo "EDITS $(git log --since="$from" --format=%h develop -- .settings/project/names.toml .settings/project/push.toml | wc -l)"
