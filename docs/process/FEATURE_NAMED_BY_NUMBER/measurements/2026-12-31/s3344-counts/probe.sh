#!/usr/bin/env bash
# Seeds a count pattern and a spaced one in a made tree and counts which the tree scan task-readers names. S3344.
set -uo pipefail
top=$(git rev-parse --show-toplevel)
made=$(mktemp -d)
trap 'rm -rf "$made"' EXIT
mkdir -p "$made/rust"
printf '%s\n' 're(r"(\d+) filed as .{0,40}?\b[ST]\d+")' 're(r"(\d{3}) T\d+")' >"$made/rust/x.rs"
said=$("$top/scripts/gates/karo-gate.sh" check tree-scans --root "$made" 2>&1)
# a scan that did not run says neither of these
grep -qE '^tree-scans: ' <<<"$said" || { echo "the tree scans gave no answer: $said" >&2; exit 1; }
echo "COUNTS NAMED $(grep -c '^tree-scans: task-readers: rust/x.rs:1:' <<<"$said")"
echo "SPACED NAMED $(grep -c '^tree-scans: task-readers: rust/x.rs:2:' <<<"$said")"
echo "COUNT PATTERNS $(git -C "$top" grep -hE 'filed as .*\[ST\]' -- 'rust/*.rs' ':!*tests*' ':!*task_readers.rs' | grep -c .)"
