#!/usr/bin/env bash
# How many steps the last closed daily review begun since $1 asked a sentence for and got none, and in how many askings; no number where none closed.
# PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind
set -euo pipefail
rows="$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/process-review.jsonl"
jq -rs --arg since "${1:-}" '
  ([.[] | select(.closed == true and .run >= $since) | .run] | last) as $run
  | if $run == null then "no run has closed since then" else
      [.[] | select(.run == $run and .took == "step-sentence")] as $asked
      | ([$asked[].of[]] | unique) as $of
      | ([$asked[].sentences // {} | keys[]] | unique) as $said
      | "run \($run): \($of | length) steps\nsteps with no sentence: \($of - $said | length)\naskings: \($asked | length)"
    end' "$rows"
