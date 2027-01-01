#!/usr/bin/env bash
# Counts feature tasks' files that staging holds at a wrong place, and those filed at a right one, since the time given.
since="${1:?the time to count from}"
added() { git log staging --since="$since" --no-renames --diff-filter=A --name-only --format= -- "$@" | sort -u; }
echo "MISPLACED $(added specs/open/standalone-tasks | grep -cE '/F[0-9]+\.[^/]*\.md$')"
both=0
for f in $(git ls-tree -r --name-only staging -- specs/open/features | grep -E '/tasks/[^/]+\.md$'); do
    git cat-file -e "staging:${f%/*}/closed/${f##*/}" 2>/dev/null && both=$((both + 1))
done
echo "OPEN AND CLOSED $both"
echo "FILED IN PLACE $(added specs/open/features | grep -cE '/tasks/F[0-9]+\.[^/]*\.md$')"
