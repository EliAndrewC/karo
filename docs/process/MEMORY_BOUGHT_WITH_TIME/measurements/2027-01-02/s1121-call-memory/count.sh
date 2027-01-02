#!/usr/bin/env bash
# Counts, over the memory sampler's samples since a time, the greps past 256 MiB that were the largest process, a day; the calls ended past their
# bound; and the samples that summed the calls. count.sh <from, ISO UTC>.
common=$(git rev-parse --path-format=absolute --git-common-dir)
cat "$common"/karo-events/samples/mem-samples*.jsonl | jq -rn --arg from "${1:?from}" '
  reduce (inputs | select(.utc >= $from)) as $s ({g: {}, n: 0};
    (if ($s.top_args // "" | test("^(\\S*/)?u?e?grep ")) and $s.top_rss > 268435456 then .g["\($s.top_pid)"] = 1 else . end)
    | .n += (if $s.call_most then 1 else 0 end))
  | "GREPS PAST 256 MIB A DAY \((.g | length) / ([(now - ($from | fromdate)) / 86400, 0.04] | max) * 10 | round / 10)\nSAMPLES THAT SUMMED CALLS \(.n)"'
echo "CALLS ENDED $(awk -v f="$1" '$1 >= f && / a Bash call past /' "$common/karo-events/samples/sampler.log" | wc -l)"
