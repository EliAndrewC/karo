#!/usr/bin/env bash
# Counts, over the memory sampler's samples since a time, the minutes with a search of the whole disk or a left command past its time, and the
# samples that looked. count.sh <from, ISO UTC>. A sample is 10 s, and one that ends such a command holds it still.
common=$(git rev-parse --path-format=absolute --git-common-dir)
cat "$common"/karo-events/samples/mem-samples*.jsonl | grep '"left_commands":' | jq -rn --arg from "${1:?from}" '
  reduce (inputs | select(.utc >= $from)) as $s ([0, 0]; [.[0] + 1, .[1] + (if $s.disk_searches + $s.left_commands > 0 then 1 else 0 end)])
  | "MINUTES PAST THEIR TIME \(.[1] / 6 * 10 | round / 10)\nSAMPLES LOOKED \(.[0])"'
