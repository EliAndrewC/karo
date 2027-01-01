#!/usr/bin/env bash
# Of the daily reviews begun since $1 that read the bugs: how many days behind the last one's causes of bugs were, how many could not catch them up, and the longest first row in seconds.
# PROCESS: PROCESS_REVIEWED_DAILY.bugs_against_fixes
set -euo pipefail
lane="$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane"
rows="$(jq -c --arg since "${1:-}" 'select(.n == 0 and .run >= $since and ([.reports[].name] | index("bugs")))' "$lane/process-review.jsonl")"
last="$(jq -rs '.[-1].run // empty' <<<"$rows")"
behind=0
if [[ -n "$last" ]]; then
  read_to="$(sed -n 's/^the causes of bugs are read up to \([^ ]*\) .*/\1/p' "$lane/process-review-${last//:/}-bugs.txt")"
  behind="$(( ($(date -d "$last" +%s) - $(date -d "$read_to" +%s)) / 86400 ))"
fi
echo "days behind: $behind"
jq -rs '"runs not caught up: \([.[] | select([.reports[] | select(.name == "bugs") | .lacks[]? | strings | select(startswith("make bug-origins failed"))] | length > 0)] | length)\nlongest first row, seconds: \([.[].seconds] | max // 0)"' <<<"$rows"
