#!/usr/bin/env bash
# How long the short text form of `make ttt` is beside the full one, over the tasks told of the stretch from $1 to $2 (now without it): the first level
# and every told task's steps, in characters, and how many lines of commands the short form still holds. S3231.
set -euo pipefail
until=${2:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}
said=$(make -s ttt SINCE="$1" UNTIL="$until")
name=$(sed -n 's/.*make ttt TEXT=//p' <<<"$said")
[ -n "$name" ] || { echo "no task finished from $1 to $until" >&2; exit 1; }
short=$(make -s ttt TEXT="$name") full=$(make -s ttt TEXT="$name" FULL=1)
for task in $(sed -n 's/^## [^ ]* \([^ ,]*\).*/\1/p' <<<"$short"); do
  short+=$'\n'$(make -s ttt TEXT="$name" STEP="$task")
  full+=$'\n'$(make -s ttt TEXT="$name" STEP="$task" FULL=1)
done
echo "short ${#short} full ${#full} characters, commands' lines in the short $(grep -cE '^ *\| ' <<<"$short" || true)"
echo "the short form in percent of the full: $((100 * ${#short} / ${#full}))"
