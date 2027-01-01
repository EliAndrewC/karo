#!/usr/bin/env bash
# How many handout filings stopped on a file added by both sides since a time, and how many filings replayed commits.
# Run: bash held-laid-again.sh <since, ISO UTC>. One line a figure, its number last.
set -euo pipefail
since=$(date -u -d "$1" +%Y-%m-%dT%H:%M:%SZ)
common=$(git rev-parse --path-format=absolute --git-common-dir)
stopped=$(awk -v since="$since" -F'"' '$4 >= since && /"why":"file-head"/ && /added by both sides/' "$common"/karo-lane/lane.jsonl | wc -l)
echo "handout filings stopped on a file added by both sides: $stopped"
echo "filings that replayed commits onto staging: $(git log --since="$1" --grep='^file-staged:.*filed onto staging' --format=%h refs/heads/staging | wc -l)"
