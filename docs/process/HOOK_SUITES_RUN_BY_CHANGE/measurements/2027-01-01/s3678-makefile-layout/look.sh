#!/bin/sh
# Times one run of the makefile-layout suite, and counts the case functions that its CASES list does not name, so would never run.
s=tests/hooks/test-makefile-layout.sh
n=0
for c in $(sed -n 's/^\(case_[a-z_]*\)() {.*/\1/p' "$s"); do grep '^CASES=' "$s" | grep -qw "$c" || n=$((n + 1)); done
echo "cases left out: $n"
from=$(date +%s)
"$s" > /dev/null 2>&1
echo "suite wall s: $(($(date +%s) - from))"
