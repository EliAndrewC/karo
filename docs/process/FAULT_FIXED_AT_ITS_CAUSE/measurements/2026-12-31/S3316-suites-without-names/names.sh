#!/usr/bin/env bash
# How often a promotion's repair still had to give a guard suite the names its guard reads, since $1 (S3316): the repairs that did, the
# changes that took the names out of a suite, and the suites that have them now.
set -euo pipefail
[ -n "${1:-}" ] || { echo "names.sh: no start given" >&2; exit 1; }
cd "$(git rev-parse --show-toplevel)"
changes=$(git log --no-merges --since="$1" --format='%h %s' -G'names_in_tests "' HEAD -- 'tests/hooks/test-*.sh')
echo "repairs that gave a suite its names: $(grep -cE '^[0-9a-f]+ .*\br[0-9]{3,}:' <<< "$changes" || true)"
out=0
for f in $(git log --no-merges --since="$1" --format= --name-only -G'names_in_tests "' HEAD -- 'tests/hooks/test-*.sh' | sort -u); do
  [ ! -f "$f" ] || grep -qE 'names_in_tests "|layout-world\.sh"' "$f" || out=$((out + 1))
done
echo "suites that lost their names: $out"
echo "suites with names: $(grep -lE '^[^#]*(names_in_tests "|layout_world ")' tests/hooks/test-*.sh | wc -l)"
