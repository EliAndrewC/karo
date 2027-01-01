#!/bin/sh
# Counts the lines still naming a make target removed since a date, and the lines marked to keep one.
set -e
cd "$(git rev-parse --show-toplevel)"
base=$(git rev-list -1 --before="$1" HEAD)
out=$(KARO_DELTA_BASE=$base scripts/gates/karo-gate.sh check make-lists --delta . 2>&1) || true
printf 'stale names %s\n' "$(printf '%s\n' "$out" | grep -c 'a make target this change removes' || true)"
printf 'marked lines %s\n' "$(git grep -h 'removed-name-ok: ' -- . ':!*removed_targets*' ':!specs' ':!docs/process/DISAGREEING_DOCUMENTS_SETTLED' | wc -l)"
