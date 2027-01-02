#!/usr/bin/env bash
# look.sh <from, ISO UTC>: of the counts of this repository's landed speed-ups made since then, those with no gain or no number that the lane's runner has filed no
# task for a day after, its filings of one that failed and were said, and the tasks it filed (S3796).
set -euo pipefail
from=${1:?from, ISO UTC}; from=${from%%[.+Z]*}
tools=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}
common=$(git rev-parse --path-format=absolute --git-common-dir)
log=${LANE_LOG:-$common/karo-lane/lane.jsonl}
untold=0 filed=0
while IFS= read -r result; do
  # the folder is every project's, and a runner files its own alone
  clone=$(cat "${result%/*}/clone" 2> /dev/null) || continue
  [ "$(git -C "$clone" rev-parse --path-format=absolute --git-common-dir 2> /dev/null)" = "$common" ] || continue
  if [ -e "${result%/*}/filed" ]; then filed=$((filed + 1))
  elif [ -z "$(find "$result" -newermt '1 day ago')" ]; then untold=$((untold + 1)); fi
done < <(find "$tools/counts" -name result -newermt "${from}Z" -exec grep -lE '^[^ ]* (NO GAIN|UNREAD)' {} + 2> /dev/null || true)
echo "UNTOLD $untold"
since=$(date -u -d "${from}Z" +%s)
echo "FAILED $({ grep -hE '"event": ?"owed"' "$log" 2> /dev/null || true; } | { grep -E '"why": ?"kept-count ' || true; } | { grep -oE '"at": ?[0-9]+' || true; } | awk -v s="$since" '{ sub(/.*: ?/, "") } $0 + 0 >= s' | wc -l)"
echo "FILED $filed"
