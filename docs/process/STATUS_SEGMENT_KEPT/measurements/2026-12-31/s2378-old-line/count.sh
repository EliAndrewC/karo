#!/usr/bin/env bash
# How often the status line had nothing to show, or ran out of its time, since $1 (UTC, 2026-12-31T16:00:00Z), and whether the kept line has its
# time under it, without which the script asks the gate at each redraw. S2378.
set -euo pipefail
lane="$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane"
since() { awk -v from="$1" '/^20/ && $1 >= from' "$2" 2>/dev/null || true; }
echo "blank redraws: $(since "$1" "$lane/segment-blank.log" | wc -l)"
echo "redraws out of time: $(since "$1" "$HOME/.cache/usage-cap-segment/failures.log" | grep -c timeout || true)"
echo "lines in the kept file: $(wc -l <"$lane/segment.txt")"
