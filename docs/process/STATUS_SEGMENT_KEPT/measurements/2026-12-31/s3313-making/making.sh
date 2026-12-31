#!/usr/bin/env bash
# times five makings of the status line with the build named as running, and prints the middle processor seconds and the empty lines
gate=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}/running/karo-gate
[ -x "$gate" ] || gate=${gate%/running/*}/good/karo-gate
times=() empty=0 kept=0
for _ in 1 2 3 4 5; do
  out=$( { TIMEFORMAT='%U %S'; time line=$("$gate" lane segment 2>/dev/null); [ -n "$line" ] || echo none; } 2>&1 )
  [[ $out == *none* ]] && empty=$((empty + 1))
  times+=("$(awk 'END {print $1 + $2}' <<<"${out//none/}")")
done
printf 'processor seconds of a making, the middle of five: %s\n' "$(printf '%s\n' "${times[@]}" | sort -n | sed -n 3p)"
printf 'empty lines: %s\n' "$empty"
common=$(git rev-parse --path-format=absolute --git-common-dir)
[ -s "$common/karo-lane/segment.txt" ] && kept=$(wc -l <"$common/karo-lane/segment.txt")
printf 'lines in the kept file: %s\n' "$kept"
