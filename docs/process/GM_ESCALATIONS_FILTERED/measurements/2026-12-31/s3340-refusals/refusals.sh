# refusals.sh <since, UTC>: of the coordinating session's messages since then, how many refusals for every ten messages the GM wrote, how many
# wakes about a sent message lack the list of how one is written, and how many had it.
since=$1
root=$(git rev-parse --show-toplevel) || exit 2
common=$(git rev-parse --path-format=absolute --git-common-dir)
log=$(ls -t "$HOME/.claude/projects/$(dirname "$common" | tr / -)"/*.jsonl | xargs ls -S | head -1)
fired=$(make -s -C "$root" messages-held SINCE="$since" | sed -nE 's/^([0-9]+) firings at .*/\1/p')
[ -n "$fired" ] && [ -f "$log" ] || { echo "refusals.sh: no reading" >&2; exit 2; }
wrote=$(grep '"kind":"human"' "$log" | jq -r --arg s "$since" 'select(.timestamp >= $s)
  | (select(.type == "user" and .origin.kind == "human") | .message.content), (select(.attachment.origin.kind == "human") | .attachment.prompt)
  | if type == "string" then . else ([.[]? | .text? // empty] | join(" ")) end | gsub("\\s+"; " ") | .[0:200]' | grep . | sort -u | wc -l)
wakes=$(grep -E 'QUESTION WITHOUT ITS REASON: your last|PROMISE WITH NOTHING TO HOLD IT: your last|NO FIX NAMED: your last|IT CAN HAPPEN AGAIN: your last|PAGE UNREAD: your last' "$log" |
  jq -r --arg s "$since" 'select(.timestamp >= $s) | (.message.content // .attachment.prompt // "") | if type == "string" then . else ([.[]? | select(.type == "text") | .text] | join(" ")) end
  | select(test("Stop hook feedback")) | if test("How a message to the GM is written:") then "listed" else "bare" end')
echo "GM MESSAGES $wrote REFUSALS $fired"
awk -v f="$fired" -v w="$wrote" 'BEGIN { printf "FOR TEN %.1f\n", w ? 10 * f / w : 0 }'
echo "LISTED $(grep -c listed <<< "$wakes")"
echo "BARE $(grep -c bare <<< "$wakes")"
