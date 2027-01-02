#!/bin/bash
# Counts, from the newest kept trace of every guard suite and shard, those that an edit of one gate crate (land_filing) runs again, one with no trace
# among them; the traces that hold no file of a suite's own (the recorder lost: its suite would be skipped wrongly); and the traces there are.
# TRACES=<directory>: others than the repository's own.
at=${TRACES:-$(git rev-parse --path-format=absolute --git-common-dir)/hooks-test/traces} all=0 again=0 none=0 blind=0
for f in tests/hooks/test-*.sh; do
  n=${f##*/test-}; n=${n%.sh}; case ${n##*.} in *[!0-9]*) id=$n.sh ;; *) id=${n%.*}.sh; [ "$id" = "$n.sh" ] || id=$id.${n##*.} ;; esac
  all=$((all + 1)); t=$(ls -t "$at/$id@"*.json 2> /dev/null | head -1)
  if [ -z "$t" ]; then none=$((none + 1)) again=$((again + 1)); continue; fi
  ! grep -q '"rust/gate/crates/land_filing/src/' "$t" || { again=$((again + 1)); echo "  uses it: $n"; }
  # every suite reads a file of scripts/ or is one of the few that test a program alone; the two that every record holds (suite-ties.sh) say nothing
  grep -q "\"$f\"" "$t" && grep -o '"scripts/[^"]*":"[0-9a-f]\{40\}"' "$t" | grep -qv '^"scripts/\(hooks/lib/tool-command\|gates/karo-gate\)\.sh"' || { blind=$((blind + 1)); echo "  blind: $n"; }
done
echo "suites and shards: $all"
echo "run again for an edit of land_filing: $again"
echo "with no trace: $none"
echo "traces that lost the recorder: $blind"
echo "traced: $((all - none))"
