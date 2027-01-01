#!/usr/bin/env bash
# counts the programs, and the processes of its own shell, that one run of hookrun.sh starts round a suite that does nothing (535 T26)
# usage: programs.sh [<a start of the looks>] [<another hookrun.sh>]: runs that ended red or ran on the disk, and green suite runs since the start
set -u
at=${2:-tests/hooks/hookrun.sh}
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
mkdir "$d/w" "$d/g" "$d/tmp"; cp "$at" "$d/hookrun.sh"; printf '#!/bin/sh\nexit 0\n' > "$d/ok.sh"; chmod +x "$d/ok.sh"
run() { env -u HOOKS_SHIM -u HOOKS_TIER -u KARO_LANE_ATTEMPT TMPDIR="$d/tmp" "$@" --swept "$d/w" "$d/g" ok ok.sh sha; }
bad=0; ended() { [ "$(cat "$d/w/ok.rc")" = ok ] && ! grep -q 'stays on the disk' "$d/w/ok.log" || bad=$((bad + 1)); }
run bash "$d/hookrun.sh"; ended   # the second run is counted: the first makes folders that stay
( exec 9> "$d/trace"; export PS4='+ $BASHPID '; BASH_XTRACEFD=9 run bash -x "$d/hookrun.sh" ); ended
n=0; while read -r _ _ c _; do [ "$(type -t -- "$c")" != file ] || n=$((n + 1)); done < "$d/trace"
echo "launchers started: $(grep -cE '^\++ [0-9]+ [^ ]*karo-(guard|gate)\.sh' "$d/trace")"
echo "processes of the shell: $(awk '/^\++ [0-9]+ / { print $2 }' "$d/trace" | sort -u | wc -l)"
echo "programs started: $n"
echo "runs red or on the disk: $bad"
[ -z "${1:-}" ] || echo "green suite runs: $(cat "$(git rev-parse --path-format=absolute --git-common-dir)"/karo-events/*.jsonl | grep -a '"step":"suite"' | grep -a '"code":0[,}]' | awk -v s="$1" 'match($0, /"t0":"[^"]*"/) && substr($0, RSTART + 6, RLENGTH - 7) >= s' | wc -l)"
