#!/usr/bin/env bash
# How many finished task files were rewritten as withdrawn since a time, how many open copies stand beside one now, and how many
# tasks were closed as already built. Run: bash closed-records.sh <since, ISO UTC>. One line a figure, its number last.
set -euo pipefail
n=0
for c in $(git log --since="$1" --format=%H refs/heads/staging -- 'specs/closed/*.md' 'specs/open/features/*/tasks/closed/*.md'); do
    m=$(git show --diff-filter=M --format= -U0 "$c" -- 'specs/closed/*.md' 'specs/open/features/*/tasks/closed/*.md' | grep -c '^+withdrawn: ' || true)
    n=$((n + m))
done
files=$(git ls-tree -r --name-only refs/heads/staging specs/)
copies=$(comm -12 <(grep -E '^specs/open/standalone-tasks/S[^/]*\.md$' <<<"$files" | sed 's|.*/||' | sort) \
    <(grep -E '^specs/closed/standalone-tasks/S[^/]*\.md$' <<<"$files" | sed 's|.*/||' | sort) | wc -l)
echo "finished files rewritten as withdrawn: $n"
echo "open copies beside a finished file on staging: $copies"
echo "tasks closed as already built: $(git log --since="$1" --grep='^withdrawn as already built:' --format=%h refs/heads/staging | wc -l)"
