#!/usr/bin/env bash
# Counts, over the memory sampler's samples since a time, the minutes with more busy loops than may run beside other trees' compiles, and the
# samples that looked. count.sh <from, ISO UTC>. A sample is 10 s; one with no compiler running is not counted as past.
common=$(git rev-parse --path-format=absolute --git-common-dir)
cat "$common"/karo-events/samples/mem-samples*.jsonl | grep '"busy_loops":' | jq -rn --arg from "${1:?from}" '
  reduce (inputs | select(.utc >= $from)) as $s ([0, 0]; [.[0] + 1, .[1] + (if $s.busy_loops > 4 and $s.rustc > 0 then 1 else 0 end)])
  | "MINUTES PAST FOUR \(.[1] / 6 * 10 | round / 10)\nSAMPLES LOOKED \(.[0])"'
