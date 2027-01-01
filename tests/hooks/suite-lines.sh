#!/usr/bin/env bash
# suite-lines.sh - WHERE A GUARD SUITE'S SECONDS GO, line by line: `make suite-lines SUITE="<guard> ..."` (535 T04). Run before anything in a
# slow suite is changed, so that its largest cause goes first (535 FR-003), and again after.
#   suite-lines.sh <out dir> <guard or shard>...
# Each suite runs alone, its cases one after another in one part, under xtrace: every trace line carries the time, and the gap to the next is the
# seconds of that command. So the sums are of one thing at a time, more than the suite takes in parts, and they hold what the machine's load adds:
# compare two runs taken by turns. Seconds inside a part that a suite starts in the background are not seen.
# Written to <out dir>/<suite>: `.cases.tsv` (seconds, case), `.programs.tsv` (seconds, times run, program and its first word) and `.lines.tsv`
# (seconds, times run, case, line of the case, function, command), each sorted dearest first; `.out` is what the suite said.
# Exit 1 where a suite was red or none matched, its times still written.
# TOOL_RECORD: a measurement typed by hand; make records the run
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
[ "$#" -ge 2 ] || { echo "usage: suite-lines.sh <out dir> <guard or shard>...   (make suite-lines SUITE=\"<guard> ...\" [OUT=<dir>])" >&2; exit 2; }
mkdir -p "$1" && OUT=$(cd "$1" && pwd) || exit 2
shift
unset SUITE; export -n OUT  # the make that runs this hands its own variables on, and a suite that starts a make there ran that SUITE= (535 T10)

# sums <trace> <prefix>: the three tables of one trace
sums() {
  # a scratch directory's name is drawn anew each time: written as TMP, or no two runs of a line would be added up
  grep -a '^+*[0-9]*\.[0-9]*|' "$1" | sed -E 's/^\++//; s#(/[^ /]*)*/tmp\.[A-Za-z0-9]+#TMP#g' | awk -F'|' -v at="$2" '
    function add(gap) { cases[c] += gap; prog[p] += gap; progn[p]++; k = c "\t" l "\t" f "\t" t; line[k] += gap; linen[k]++ }
    {
      if (NR > 1) add($1 - was)
      was = $1; n = split($2, fn, " "); split($4, call, " "); c = "(outside a case)"; l = $3; f = n ? fn[1] : "main"
      for (i = 1; i <= n; i++) if (fn[i] ~ /^case_/) { c = fn[i]; l = i == 1 ? $3 : call[i - 1] }
      if (c !~ /^case_/ && n > 1) l = call[n - 1]
      t = $0; for (i = 1; i <= 4; i++) sub(/^[^|]*\|/, "", t); t = substr(t, 2, 160); gsub(/\t/, " ", t)
      split(t, word, " "); p = word[1]; sub(/.*\//, "", p); if (word[2] != "" && word[2] !~ /^[-\/]/) p = p " " substr(word[2], 1, 24)
    }
    END {
      for (k in cases) printf "%.2f\t%s\n", cases[k], k > (at ".cases")
      for (k in prog) printf "%.2f\t%d\t%s\n", prog[k], progn[k], k > (at ".programs")
      for (k in line) if (line[k] >= 0.005) printf "%.2f\t%d\t%s\n", line[k], linen[k], k > (at ".lines")
    }'
  local t; for t in cases programs lines; do sort -rn "$2.$t" > "$2.$t.tsv" && rm -f "$2.$t"; done
}

red=0
for guard in "$@"; do
  found=
  for suite in "$HERE/test-$guard.sh" "$HERE/test-$guard".[0-9]*.sh; do
    [ -f "$suite" ] || continue
    found=1 name=${suite##*/test-} name=${name%.sh} at="$OUT/${suite##*/test-}"; at=${at%.sh}
    scratch=$(mktemp -d); began=${EPOCHREALTIME/,/.}
    ( cd "$HERE/../.." && PARTS_MAX=1 TMPDIR="$scratch" BASH_XTRACEFD=19 PS4='+${EPOCHREALTIME/,/.}|${FUNCNAME[*]}|${LINENO}|${BASH_LINENO[*]}| ' \
      "$HERE/hookrun.sh" --held bash -x "$suite" ) < /dev/null > "$at.out" 2>&1 19> "$at.trace"
    rc=$?; took=$(awk -v a="$began" -v b="${EPOCHREALTIME/,/.}" 'BEGIN { printf "%.1f", b - a }')
    [ "$rc" = 0 ] || red=1
    rm -rf "$scratch"; sums "$at.trace" "$at"; rm -f "$at.trace"
    printf '== %s: %s s in one part, exit %s, load %s\n' "$name" "$took" "$rc" "$(cut -d' ' -f1 /proc/loadavg)"
    for t in cases programs lines; do printf -- '-- %s, dearest first (%s)\n' "$t" "$at.$t.tsv"; head -10 "$at.$t.tsv" | cut -c1-180; done
  done
  [ -n "$found" ] || { echo "suite-lines: no suite tests/hooks/test-$guard.sh, nor a shard of it" >&2; red=1; }
done
exit "$red"
