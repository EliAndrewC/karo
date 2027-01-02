#!/bin/bash
# run.sh <case> <parent> <effort> [design file or folder...]: the task of <case>.txt built again on Sonnet in its scratch clone, the live
# repositories out of its sight (wall.sh); reply and price in <case>-<effort>.json
c=$1 p=$2 e=$3; shift 3
r=/tmp/standalone-s2868-run; b=/ext/builds/scratch/standalone-s2868-trial; d=$b/s2868-$c
[ -d "$d/.git" ] || /tmp/standalone-s2868-setup.sh "$c" "$p" || exit 1
rm -rf "$b/design-$c"; mkdir -p "$b/design-$c"; for f in "$@"; do cp -rL "$f" "$b/design-$c/"; done
prompt="You are a builder of ONE task of this project, in a copy of its repository made for you: $d. Read docs/instructions/builder/common.md and docs/instructions/builder/fix.md first, where they exist.

THE TASK (its words name what goes where; an earlier task settled the pattern, so look at how the tree has done the same before):
$(cat "$r/$c.txt")

What differs here from what those pages say:
- Work only in this copy. Design notes and scripts the task names outside it are copied to $b/design-$c; nothing else outside is there to read.
- No plan section, no make decide, no review, no hand-in, no other agent. Commit nothing and create no branch: leave your work in the working tree.
- Every place that names, calls, lists or documents what you move follows it: code, tests, manifests, lists under .settings/ or docs/, scripts, make files, guides. Change nothing else.
- Where the move would change what starts, refuses or reads the thing moved, say so in your last message.
- Done is: make builder-checks CRATE=\"<every crate you changed>\" green, run by you. Run it in the background with its output in a file and wait for its end with timeout 500 tail --pid=<pid> -f /dev/null, as often as needed. Do not end your turn before it has ended.

$(cat "$r/words.txt")

Last message, at most 15 lines: DONE or STOPPED; what moved where; what you left and why; the last line of the green run."
cd "$d" || exit 1
s=$(date +%s)
path=$(printf %s "$PATH" | tr : '\n' | grep -v last-run | paste -sd:)
env -i HOME="$HOME" USER="${USER:-agent}" PATH="$path" LANG="${LANG:-C.UTF-8}" TERM=dumb \
  L7R_GATE_TARGET="$b/target-$c" BASH_DEFAULT_TIMEOUT_MS=600000 \
  /tmp/standalone-s2868-wall.sh timeout 10800 claude -p "$prompt" --model sonnet --effort "$e" --disallowedTools "Agent,Workflow,WebSearch,WebFetch" \
  --setting-sources user --strict-mcp-config --output-format json --permission-mode bypassPermissions < /dev/null > "$r/$c-words.json" 2> "$r/$c-words.err"
echo "$c $e exit $? $(( $(date +%s) - s )) s" >> "$r/done.txt"
