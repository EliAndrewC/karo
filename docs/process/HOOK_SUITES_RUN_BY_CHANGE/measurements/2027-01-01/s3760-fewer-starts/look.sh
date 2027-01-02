#!/bin/bash
# Counts the programs that one run of the makefile-layout suite starts, by the logger of 535 T43 preloaded into each of them, with the commonest
# of them named, its checks, and the folders that hold the tools which the recipe of builder-checks asks git for by itself.
at=docs/process/HOOK_SUITES_RUN_BY_CHANGE/measurements/2027-01-01/535-t43-named/cpulog.c
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
gcc -shared -fPIC -O2 -o "$d/cpulog.so" "$at" -ldl 2> /dev/null || { echo "the logger does not build"; exit 1; }
CPULOG=$d/log LD_PRELOAD=$d/cpulog.so tests/hooks/test-makefile-layout.sh > "$d/said" 2>&1
echo "programs started: $(awk -F'\t' '$2 == "E"' "$d/log" | wc -l)"
awk -F'\t' '$2 == "E" { split($7, a, " "); sub(/.*\//, "", a[1]); print a[1] }' "$d/log" | sort | uniq -c | sort -rn | head -12
echo "checks red: $(tail -1 "$d/said" | sed 's/.* passed, \([0-9]*\) failed/\1/')"
echo "checks run: $(grep -cE '^  (ok|FAIL) ' "$d/said")"
echo "paths of the tools asked of git again: $(sed -n '/^builder-checks:/,/^$/p' scripts/make/builder-checks.mk | grep -v '^builder-checks:' | grep -o '"$(TOOLS_AT)/' | wc -l)"
