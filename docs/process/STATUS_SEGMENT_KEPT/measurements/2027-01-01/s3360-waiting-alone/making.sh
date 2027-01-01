#!/usr/bin/env bash
# times five makings of the status line with nothing kept of its queues, by the build named as running, as each is after a hand-in
gate=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}/running/karo-gate
[ -x "$gate" ] || gate=${gate%/running/*}/good/karo-gate
gate=${GATE:-$gate}
cache=$(git rev-parse --path-format=absolute --git-common-dir)/karo-cache
times=() empty=0 afresh=0
for _ in 1 2 3 4 5; do
  # kept answers alone, made again by the next making
  rm -f "$cache"/{segment-stages.json,segment-outside.json,segment-early.json,queued-count}
  out=$( { TIMEFORMAT='%U %S'; time line=$("$gate" lane segment 2>/dev/null); [ -n "$line" ] || echo none; } 2>&1 )
  [[ $out == *none* ]] && empty=$((empty + 1))
  [ -e "$cache/segment-stages.json" ] && [ -e "$cache/queued-count" ] && afresh=$((afresh + 1))
  times+=("$(awk 'END {print $1 + $2}' <<<"${out//none/}")")
done
printf 'processor seconds of a making with nothing kept, the middle of five: %s\n' "$(printf '%s\n' "${times[@]}" | sort -n | sed -n 3p)"
printf 'empty lines: %s\n' "$empty"
printf 'queues made afresh: %s\n' "$afresh"
