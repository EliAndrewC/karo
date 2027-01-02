#!/bin/bash
# How long each builder the runner started was at work, by kind of brief, by day, and by what its task's earlier builders took.
# A run: the time its output file's name bears, to that file's last write, never past the runner's `run-ended` line.
# Use: count.sh <the lane's directory, karo-lane> [<the last run-dispatch time to count, UTC>]
set -euo pipefail
lane=$1; until=${2:-9999}; tmp=$(mktemp -d); trap 'rm -r "$tmp"' EXIT
find "$lane/agents" -maxdepth 1 -name 'run-*.log' -printf '%f\t%T@\n' > "$tmp/written"
jq -rc --arg u "$until" 'select((.move=="run-dispatch" and .utc<=$u) or .move=="run-ended")
  |[.move,(.agent_log|sub(".*/";"")),(.utc|fromdate),.task,((.cmd//"")|capture("KIND=(?<k>[a-z-]+)").k // "none"),.utc]|@tsv' \
  "$lane/lane.jsonl" > "$tmp/moves"
TZ=UTC awk -F'\t' -v w="$tmp/written" 'BEGIN{while((getline l < w)>0){split(l,q,"\t");m[q[1]]=q[2]}}
function at(f, z){z=substr(f,length(f)-21,17); return mktime(substr(z,1,4)" "substr(z,6,2)" "substr(z,9,2)" "substr(z,12,2)" "substr(z,14,2)" "substr(z,16,2))}
$1=="run-dispatch"{s[$2]=at($2);t[$2]=$4;k[$2]=$5;u[$2]=$6}
$1=="run-ended"&&($2 in s)&&!d[$2]++{if(!($2 in m))next; e=(m[$2]<$3?m[$2]:$3); x=e-s[$2]; printf "%d\t%s\t%s\t%s\n",(x<0?0:x),k[$2],t[$2],u[$2]}' "$tmp/moves" | sort -s -t$'\t' -k4,4 > "$tmp/runs"
# a kind's bound: its 95th in 100, up to the next half hour
bound='function bound(k){return k=="build-half"?9000:5400}'
echo "RUNS, by kind of brief: count, median, 95th in 100, longest (minutes), past its bound"
for kind in $(cut -f2 "$tmp/runs" | sort -u); do
  awk -F'\t' -v k="$kind" '$2==k{print $1}' "$tmp/runs" | sort -n | awk -v k="$kind" "$bound"'{a[NR]=$1/60; n+=($1>=bound(k))}
    END{printf "%s %d %.0f %.0f %.0f %d\n",k,NR,a[int(NR*.5)+1],a[int(NR*.95)+1],a[NR],n}'
done
echo "BY DAY: runs, past the bound, past 2 hours, past 3, started on a task whose earlier builders took the bound, and notices (each bound passed, and those starts)"
awk -F'\t' "$bound"'{d=substr($4,1,10); b=bound($2); n[d]++; a[d]+=($1>=b); h[d]+=($1>=7200); c[d]+=($1>=10800); l=(s[$3]>=b); e[d]+=l; t[d]+=int($1/b)+l; s[$3]+=$1}
  END{for(d in n)print d,n[d],a[d],h[d],c[d],e[d],t[d]}' "$tmp/runs" | sort
echo "BY WHAT THE TASK'S EARLIER BUILDERS TOOK: runs, past the bound, past 2 hours"
awk -F'\t' "$bound"'{b=bound($2); g=(s[$3]>=b?"the bound or more":"less"); n[g]++; p[g]+=($1>=b); h[g]+=($1>=7200); s[$3]+=$1}
  END{for(g in n)print g": "n[g]", "p[g]", "h[g]; for(t in s){k++;x+=(s[t]>=7200);y+=(s[t]>=14400)} print "TASKS: "k", all their builders together past 2 hours "x", past 4 hours "y}' "$tmp/runs"
