#!/usr/bin/env bash
# look.sh <from>: since <from> (ISO UTC), how many green times of sync-with-main are under 5 s, how many suites had a time kept, and how many of promotion's attempt logs say a command was not run (S3720).
set -euo pipefail
from=${1:?from, ISO UTC}; since=$(date -u -d "$from" +%s)
g=$(git rev-parse --path-format=absolute --git-common-dir)
printf 'short times: %s\n' "$(awk -v s="$since" '$2 >= s && $1 < 5 { n++ } END { print n + 0 }' "$g/hooks-test/sync-with-main.sh.green")"
printf 'suites timed: %s\n' "$(awk -v s="$since" '$2 >= s && !(FILENAME in f) { f[FILENAME]; n++ } END { print n + 0 }' "$g"/hooks-test/*.green)"
printf 'logs with the line: %s\n' "$({ find "$g/karo-lane/attempts" -maxdepth 1 -name 'check-*.log' -newermt "$from" -exec grep -l -- ': not run in promotion: ' {} + 2>/dev/null || true; } | wc -l)"
