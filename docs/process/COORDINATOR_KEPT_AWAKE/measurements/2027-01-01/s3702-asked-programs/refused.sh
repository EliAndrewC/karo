# Counts the runner's filings since a given UTC time: those refused with a question left open, all refused, and those made.
since="$1"
common="$(git rev-parse --git-common-dir)"
new() { awk -v s="$since" 'match($0, /"utc":"[^"]*"/) && substr($0, RSTART + 7, RLENGTH - 8) >= s' "$common/karo-lane/lane.jsonl"; }
echo "asked=$(new | grep 'could not be filed' | grep -cE "(LABELS|BENEFIT)='<|a speed-up says whether")"
echo "refused=$(new | grep -c 'could not be filed')"
echo "filed=$(find "$common/karo-lane/to-file" -name '*.read' -newermt "$since" 2>/dev/null | wc -l)"
