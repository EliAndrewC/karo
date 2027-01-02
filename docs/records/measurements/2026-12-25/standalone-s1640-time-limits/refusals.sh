# Counts tool results that are themselves a task-add lock refusal, by day, reading one file at a time.
find /home/agent/.claude/projects -name '*.jsonl' -mtime -30 -print0 | LC_ALL=C xargs -0 grep -haF 'another make task-add of' -- |
 jq -Rr 'fromjson? | select(.type=="user") | .timestamp as $t | .message.content[]? | select(type=="object" and .type=="tool_result") | .tool_use_id as $id
 | (.content|if type=="array" then map(.text//"")|join("\n") else (.//""|tostring) end) as $c
 | select($c|test("(^|\n)task-add: refused, nothing written - another make task-add of [a-z0-9-]+ still holds /(diagram|karo)/[^ ]*task-add-[^ ]*\\.lock after 120 s")) | [$t, $id] | @tsv' |
 sort -u -k2,2 | awk '$1<"2026-12-25T21:50"{d[substr($1,1,10)]++; n++} END{for(k in d) print k, d[k]; print "total", n+0}' | sort
