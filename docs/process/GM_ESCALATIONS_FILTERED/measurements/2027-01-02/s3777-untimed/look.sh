# Counts the complaints' wrong numbers with and without the time of their verdict, on rows that turned since the start given.
# UNTIMED: held with no time on such a row. LATER: with a time after its row's last turn. TIMED: all that hold a time.
set -eu
rows="$(git rev-parse --git-common-dir)/karo-complaints.jsonl"
jq -rs --arg start "${1:-}" '
  "UNTIMED \([.[] | select(.since > $start) | .wrong[]? | select(.called == null)] | length)",
  "LATER \([.[] | .since as $s | .wrong[]? | select(.called != null and .called > $s)] | length)",
  "TIMED \([.[] | .wrong[]? | select(.called != null)] | length)"' "$rows"
