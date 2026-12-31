#!/bin/sh
# S3207: the promotion's repairs filed at or after $1 in one project's lane log ($2, its git directory), and how many of them the
# runner started a builder for. Figures of the `looks` trigger of S3207.
jq -rs --arg since "$1" '
  ([.[] | select(.event == "owed" and .tier == "check" and .repair != null and .why != null and .utc >= $since) | .repair] | unique) as $filed
  | ([.[] | select(.event == "move" and .move == "dispatch" and .repair != null) | .repair] | unique) as $started
  | "filed: \($filed | length); started by the runner: \($filed - ($filed - $started) | length); left to the session: \($filed - $started | length)"
' "$2/karo-lane/lane.jsonl"
