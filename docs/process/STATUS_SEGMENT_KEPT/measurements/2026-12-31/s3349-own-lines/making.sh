#!/usr/bin/env bash
# says what a making of the status line reads with the build named as running, and whether its parts read their own lines
gate=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}/running/karo-gate
[ -x "$gate" ] || gate=${gate%/running/*}/good/karo-gate
gate=${GATE:-$gate}
cache=$(git rev-parse --path-format=absolute --git-common-dir)/karo-cache
reads=() empty=0
for _ in 1 2 3 4 5; do
  # a shell's own count of bytes read takes in those of the programs it waited for
  out=$(GATE=$gate bash -c '
    line=$("$GATE" lane segment 2>/dev/null); [ -n "$line" ] || echo none
    while read -r k v; do [ "$k" = rchar: ] && echo "read $v"; done </proc/$$/io')
  [[ $out == *none* ]] && empty=$((empty + 1))
  reads+=("$(awk '/^read/ {printf "%.1f", $2 / 1e6}' <<<"$out")")
done
printf 'MB read by a making, the middle of five: %s\n' "$(printf '%s\n' "${reads[@]}" | sort -n | sed -n 3p)"
printf 'empty lines: %s\n' "$empty"
# the indexes of promotion's, validation's and the conflict's lines, by the names their tokens give them
own=0
for i in 4050894a1e19ce4e ed513046362f002e 3836e6a131d2567f; do [ -n "$(find "$cache/kept-lane.jsonl-$i.idx" -mmin -60 2>/dev/null)" ] && own=$((own + 1)); done
printf 'indexes of the own lines brought up to date within the hour: %s\n' "$own"
