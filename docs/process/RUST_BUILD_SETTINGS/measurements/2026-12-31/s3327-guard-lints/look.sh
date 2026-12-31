#!/bin/sh
# Counts the guard crates' lint exceptions that give no reason, the S3327 reverts, and the guard crates that keep the full rules.
start="${1:-HEAD}"
bare=$(find rust/guard -name '*.rs' -not -path '*/target/*' -exec awk '
  /^[[:space:]]*#!?\[(allow|expect)\(/ { open = 1; text = "" }
  open { text = text $0; if ($0 ~ /\)\]/) { if (text !~ /reason/) n++; open = 0 } }
  END { print n + 0 }' {} + | awk '{ s += $1 } END { print s + 0 }')
reverts=$(git log --oneline "$start"..HEAD --grep='^Revert.*S3327' 2>/dev/null | wc -l)
kept=$(grep -l '^too_many_lines = "deny"' $(find rust/guard -name Cargo.toml) | wc -l)
echo "exceptions without a reason $bare"
echo "reverts of S3327 $reverts"
echo "guard crates on the full rules $kept"
