#!/usr/bin/env bash
# Counts the patterns that the tree scan task-readers names, those it is told to leave, and those of every_case.rs that read a whole task id. S3334.
set -uo pipefail
top=$(git rev-parse --show-toplevel)
said=$("$top/scripts/gates/karo-gate.sh" check tree-scans --root "$top" 2>&1)
# a scan that did not run says neither of these
grep -qE '^tree-scans: ' <<<"$said" || { echo "the tree scans gave no answer: $said" >&2; exit 1; }
echo "PATTERNS NAMED $(grep -c '^tree-scans: task-readers: ' <<<"$said")"
echo "PATTERNS LEFT $(sed -n '/^static EXEMPT/,/^});/p' "$top/rust/gate/crates/checks/src/checks/documents/task_readers.rs" | grep -cE '^    \($')"
echo "WHOLE IDS READ $(grep -cF 'F?\d{3}(?:\s+|\.)' "$top/rust/gate/crates/plan/src/plan/questions/answers/change/every_case.rs")"
