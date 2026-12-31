#!/usr/bin/env bash
# times five makings of the status line with the build named as running, and counts those that gave the last queues again
gate=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}/running/karo-gate
[ -x "$gate" ] || gate=${gate%/running/*}/good/karo-gate
gate=${GATE:-$gate}
kept=$(git rev-parse --path-format=absolute --git-common-dir)/karo-cache/segment-stages.json
stamp() { grep -oE '"at":[0-9.]+' "$kept" 2>/dev/null; }
times=() empty=0 again=0
for _ in 1 2 3 4 5; do
  was=$(stamp)
  out=$( { TIMEFORMAT='%U %S'; time line=$("$gate" lane segment 2>/dev/null); [ -n "$line" ] || echo none; } 2>&1 )
  [[ $out == *none* ]] && empty=$((empty + 1))
  [ -n "$was" ] && [ "$was" = "$(stamp)" ] && again=$((again + 1))
  times+=("$(awk 'END {print $1 + $2}' <<<"${out//none/}")")
done
printf 'processor seconds of a making, the middle of five: %s\n' "$(printf '%s\n' "${times[@]}" | sort -n | sed -n 3p)"
printf 'empty lines: %s\n' "$empty"
printf 'queues given again: %s\n' "$again"
