#!/usr/bin/env bash
# The red runs of rust/guard since a time whose failing tests name call_cost's bench (S3224). Writes nothing.
set -euo pipefail
since=$(date -u -d "$1" +%s)
# the words a counted run holds: by default the bench among its failing tests
words=${2:-'^failing tests:.*an_ordinary_call_builds_no_pattern'}
dir="$(git rev-parse --path-format=absolute --git-common-dir)/karo-events/rust-failed"
n=0
for f in "$dir"/*-rust-guard-*.txt; do
    [ -e "$f" ] || continue
    at=${f##*/}
    if [ "${at%%-*}" -ge "$since" ] && grep -q -- "$words" "$f"; then
        n=$((n + 1))
    fi
done
echo "call cost reds: $n"
