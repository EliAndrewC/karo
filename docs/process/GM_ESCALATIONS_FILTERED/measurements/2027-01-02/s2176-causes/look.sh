#!/bin/bash
# counts the messages to the GM since the time given: how many take something back, how long they are, and how many say that a thing was not looked at
# a correction can be of anything, not of a cause alone: S2164 read 35 real ones, 17 of them of a cause or a working, among 68 that such words found
set -u
since=${1:?the ISO UTC time to count from}; until=${2:-9}
T=${TRANSCRIPT:-$(ls -t "$HOME"/.claude/projects/*/dee7e504-e8dc-424a-812b-0370fcfbf1fd.jsonl 2>/dev/null | head -1)} # the one written last: the session moved folder on 2026-12-29
[ -r "$T" ] || { echo "no transcript at $T"; exit 1; }
grep -E '"type":"(user|assistant|attachment)"' "$T" | jq -cRn --arg s "$since" --arg u "$until" '
def human: (if .type=="user" then .origin.kind else .attachment.origin.kind? end)=="human";
foreach (inputs|fromjson?|select(type=="object")) as $r ({gm:false,out:null};
 (if .out then .gm=false else . end) | .out=null |
 if ($r|human) then .gm=true
 elif $r.type=="assistant" and ($r.isSidechain|not) and $r.message.stop_reason=="end_turn" then
  ([$r.message.content[]?|select(.type=="text").text]|join("\n")) as $t |
  if .gm and ($t|test("\\S")) and $r.timestamp>=$s and $r.timestamp<$u then .out=$t elif ($t|test("\\S")) then .gm=false else . end
 else . end; .out//empty)' | jq -rs '
length as $n | if $n==0 then "MESSAGES 0" else
([.[]|select(test("I was wrong|had that wrong|got that wrong|overstated|I misread|my mistake|I misspoke|one correction|a correction|I told you|without checking";"i"))]|length) as $b |
([.[]|select(test("(have|had)(n.t| not) (checked|looked|read|traced|confirmed|measured)|not checked|don.t (yet )?know why|I.d guess|my guess";"i"))]|length) as $o |
"MESSAGES \($n)","TAKEN_BACK \($b*1000/$n|round/10) in 100","LENGTH \(([.[]|length]|add)/$n|round) characters at the mean","OWNED \($o) say that something was not looked at" end'
