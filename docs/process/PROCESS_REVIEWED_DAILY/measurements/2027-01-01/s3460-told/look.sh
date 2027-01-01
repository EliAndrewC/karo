#!/usr/bin/env bash
# How many daily reviews begun since $1 (the last two hours' left out) the session was never woken for, was woken twice for, and was woken for.
# PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks
set -euo pipefail
lane="$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane"
jq -rn --arg since "${1:-}" --slurpfile rows "$lane/process-review.jsonl" \
  --slurpfile owed <(jq -c 'select(.event == "owed" and .review != null) | .review' "$lane/lane.jsonl") '
  (now - 7200 | todate) as $old
  | ([$rows[].run | select(. >= $since and . < $old)] | unique) as $runs
  | [$runs[] | . as $r | [$owed[] | select(. == $r)] | length] as $told
  | "runs nobody was told of: \([$told[] | select(. == 0)] | length)\nruns told twice: \([$told[] | select(. > 1)] | length)\nruns told: \([$told[] | select(. > 0)] | length)"'
