#!/bin/sh
# Counts, under rust/gate, lint attributes with no reason, the crates on the workspace's lints, and the reverts of S3357 since the time given.
bare=$(find rust/gate -name '*.rs' -not -path '*/target/*' -exec awk '
  /^[[:space:]]*#!?\[(allow|expect)\(/ { open = 1; text = "" }
  open { text = text $0; if ($0 ~ /\)\]/) { if (text !~ /reason/) n++; open = 0 } }
  END { print n + 0 }' {} + | awk '{ s += $1 } END { print s + 0 }')
echo "exceptions without a reason $bare"
echo "gate crates on the workspace lints $(git grep -A1 -E '^\[lints\]' -- 'rust/gate/*Cargo.toml' | grep -c 'workspace = true')"
echo "reverts of S3357 $(git log --since="@${1:-0}" --oneline --grep='^Revert.*S3357' | wc -l)"
