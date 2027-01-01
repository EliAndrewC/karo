#!/usr/bin/env bash
# Counts what the README check at the commit left: READMEs tracked with no word of the GM's, the old guard's minutes, and the escape's uses.
# Use: make look-script SCRIPT=<this file> ARGS=<the UTC time to count from>
since=${1:-2026-12-31T00:00:00Z} bare=0 used=0 tip=refs/heads/develop
git rev-parse -q --verify "$tip" >/dev/null || tip=HEAD
while IFS= read -r file; do
  git log -1 --format=%B "$tip" -- ":(top,literal)$file" | grep -q '^README_OK: ' || bare=$((bare + 1))
done < <(git ls-tree -r --name-only "$tip" | grep -iE '(^|/)readme(\.[a-z0-9]+)?$')
used=$(git log --since="$since" --format=%B "$tip" | grep -c '^README_OK: ')
echo "READMES WITH NO WORD OF THE GM'S $bare"
awk -F'\t' -v since="$since" '$3 == "readme-hooks" && $1 >= since { s += $4 } END { printf "MINUTES OF THE OLD GUARD %.1f\n", s / 60 }' "$HOME/.claude/guard-log/stop-timing.tsv"
echo "ESCAPES USED $used"
