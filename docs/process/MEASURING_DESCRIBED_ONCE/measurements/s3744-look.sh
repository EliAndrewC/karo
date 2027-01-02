#!/usr/bin/env bash
# Prints S3744's three figures: problems check measurement-doc has with the two targets S3744 named, targets named, modules named.
out=$(scripts/gates/karo-gate.sh check measurement-doc . 2>&1)
echo "own problems $(grep -cE '`(make )?(format-repeats|queued-unstartable)`' <<<"$out")"
echo "targets named $(sed -nE 's/.* ([0-9]+) measurement targets named.*/\1/p' <<<"$out")"
echo "modules named $(sed -nE 's/.* ([0-9]+) modules named.*/\1/p' <<<"$out")"
