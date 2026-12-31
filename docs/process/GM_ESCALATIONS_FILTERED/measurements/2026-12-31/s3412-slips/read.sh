#!/bin/bash
# gives one message (a file) to the first read, then each unanswered problem or repeat to the second, and prints both replies
R=${R:?the first prompt}; C=${C:?the second prompt}
ask() { timeout 90 claude -p "$1" --model sonnet --effort low --tools "" --setting-sources "" --settings '{"disableAllHooks":true}' --no-session-persistence --strict-mcp-config --output-format json --system-prompt "$(cat $2)" </dev/null | jq -r .result | tr '\n' ' ' | grep -o '{.*}'; }
G="THE MESSAGE:
$(cat "$1")"
F=$(ask "$G" $R); [ -z "$F" ] && F=null; echo "$F" | jq -c '{first:.}'
echo "$F" | jq -c '(.promises[]?|{k:"promise",s:.sentence,a:.held_by}),(.problems[]?|{k:"problem",s:.sentence,a:.mended_by}),(.repeats[]?|{k:"repeat",s:.sentence,a:.next_time})|select(.a|test("^(none\\.?)?$";"i"))' | while read -r f; do
 K=$(jq -r .k <<<"$f"); S=$(jq -r .s <<<"$f")
 V=$(ask "$G

THE FLAG: a $K
THE SENTENCE:
$S" $C); jq -nc --arg k "$K" --arg s "$S" --argjson v "${V:-null}" '{k:$k,s:$s,v:$v}'; done
