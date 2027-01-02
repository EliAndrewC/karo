#!/usr/bin/env bash
# How filings of the coordinator's tree ended since a time, from the lane's job outputs, and what came back or was settled on staging.
# Run: bash filing-stops.sh <since, ISO UTC>. One line a figure, its number last.
set -euo pipefail
since=$(date -u -d "$1" +%Y%m%dT%H%M%SZ)
common=$(git rev-parse --path-format=absolute --git-common-dir)
staging=refs/heads/staging
stops=0 placed=0
for log in "$common"/karo-lane/jobs/*.log; do
  name=${log##*/}
  [[ ${name%%-*} < $since ]] && continue
  stops=$((stops + $(grep -cE 'file-staged: STOPPED .* the replay onto ' "$log" || true)))
  placed=$((placed + $(grep -cF 'at one commit that keeps what was held' "$log" || true)))
done
echo "filings stopped on a replay: $stops"
echo "held filings that left the tree on staging: $placed"
# an open task file whose closed one, or one whose header names it, stands beside it
files=$(git ls-tree -r --name-only "$staging" specs/open specs/closed)
closed=$(grep -E '(^specs/closed/standalone-tasks|/tasks/closed)/[^/]+\.md$' <<<"$files" | sed 's|.*/||' | sort -u)
moved=$(git grep -h '^moved-from: ' "$staging" -- specs/open specs/closed | sed 's/^moved-from: //; s/, /\n/g' | sed 's/$/.md/' | sort -u)
open=$(grep -E '^specs/open/(standalone-tasks|features/[^/]+/tasks)/[^/]+\.md$' <<<"$files" | sed 's|.*/||' | sort -u)
echo "ended tasks standing open on staging: $(comm -12 <(echo "$open") <(sort -u <<<"$closed"$'\n'"$moved") | wc -l)"
echo "filings that kept staging's side: $(git log --since="$1" --grep="^Staging's side kept (S3494)" --format=%h "$staging" | wc -l)"
