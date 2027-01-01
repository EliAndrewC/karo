#!/usr/bin/env bash
# How many daily reviews begun since $1 had no flags because the steps' report failed, and how many were begun.
# PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks
set -euo pipefail
rows="$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/process-review.jsonl"
jq -rs --arg since "${1:-}" '
  [.[] | select(.n == 0 and .run >= $since)] as $runs
  | [$runs[] | select(any(.skipped[]?; startswith("the steps\u0027 own times: ")))] as $blind
  | "runs with no steps: \($blind | length)\nruns begun: \($runs | length)"' "$rows"
