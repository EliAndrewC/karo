# Every constant and shell default that holds a time, one a line: kind, value as written, file:line, name, label (standalone S1640).
# Run at the tree's root: bash docs/records/measurements/2026-12-25/standalone-s1640-time-limits/list.sh > .../every-time-value.tsv
# label: GUESS or UNRESEARCHED, or measured (a figure of seconds, minutes or runs), or cited (a PROCESS line), or none, as the comment
# above the value or on its line says. Read by pattern, so a time under another name is missed.
names='([A-Z_]*_)?(SECS|SECONDS|S|MS|MINUTES|HOURS|DAYS|TIMEOUT|CEILING|WAIT)(_[A-Z_]+)?'
tools='rust/browser rust/embed rust/gate rust/guard'
{ git grep -nIE "^ *(pub(\([a-z: _]+\))? )?(const|static) [A-Z_]+: *(std::time::)?Duration *=" -- $tools
  git grep -nIE "^ *(pub(\([a-z: _]+\))? )?(const|static) ($names): *(f64|u32|u64|i64|&str) *= *\"?[0-9]" -- $tools; } |
  grep -vE '(/tests/|/tests\.rs|_test|testkit|/fixture)' | sort -u -t: -k1,1 -k2,2n | while IFS=: read -r f l rest; do
  name=$(sed -E 's/.*(const|static) ([A-Z_]+).*/\2/' <<< "$rest"); val=$(sed -E 's/^[^=]*= *//; s/;.*//' <<< "$rest")
  above=$(head -n "$l" "$f" | tail -n 14 | awk '/^ *\/\//{b=b" "$0;next} {k=b;b=""} END{print k}')
  case "$above $rest" in *GUESS*|*UNRESEARCHED*|*guess*|*unmeasured*) lab=GUESS ;; *PROCESS:*) lab=cited ;; *' took '*|*measured*|*median*|*slowest*) lab=measured ;; *) lab=none ;; esac
  printf 'rust\t%s\t%s:%s\t%s\t%s\n' "$val" "$f" "$l" "$name" "$lab"
done
git grep -nIoE '\$\{[A-Z0-9_]*(SECS|_S|WAIT|TIMEOUT|LOCK_WAIT|MIN)[A-Z0-9_]*:-[0-9]+\}' -- Makefile '*.mk' scripts tests/hooks/hookrun.sh ':!*.md' | awk -F: '{v=$0; sub(/^[^:]*:[^:]*:/,"",v); n=v; sub(/^\$\{/,"",n); sub(/:-.*/,"",n); x=v; sub(/.*:-/,"",x); sub(/\}/,"",x); print "shell\t" x "\t" $1 ":" $2 "\t" n "\tnot read"}'
jq -r '.hooks|to_entries[]|.key as $k|.value[].hooks[]|"hook entry\t\(.timeout)\t.claude/settings.json\t\($k) \(.command|sub(".*l7r-hook ";""))\tnot read"' .claude/settings.json
jq -r 'to_entries[]|select((.value|type)=="object" and ((.value.takes=="seconds") or (.key|test("-s$|-min$"))))|"knob\t\(.value.default)\tdocs/settings/knobs.json\t\(.key)\t\(if (.value|tostring|test("GUESS")) then "GUESS" else "none" end)"' docs/settings/knobs.json
