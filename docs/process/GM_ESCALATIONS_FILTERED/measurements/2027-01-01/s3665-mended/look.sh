# Counts the numbers of the GM's complaints taken again by MENDED=: standing now, and since called wrong again.
jq -rs '"STANDING \([.[].numbers[]? | select(.mended)] | length) WRONG_AGAIN \([.[].wrong[]? | select(.mended)] | length) TAKEN \([.[] | .numbers[]?, .wrong[]? | select(.mended)] | length)"' "$(git rev-parse --git-common-dir)/karo-complaints.jsonl"
