#!/usr/bin/env bash
# The trees that hold a guards list of SubagentStart alone, whose guards no call asks since F532.T87: `lists of SubagentStart alone: <n>`,
# then each by its path. Read of the map project's and karo's own checkouts and their trees; it writes nothing.
n=0 held=
for f in {/diagram,/karo}{,/.worktrees/*}/.settings/project/guards.toml; do
  [ -r "$f" ] || continue
  names=$(sed -n 's/^ *"\{0,1\}\([A-Za-z-]*\)"\{0,1\} *=.*/\1/p' "$f" | sort -u)
  [ "$names" = SubagentStart ] && n=$((n + 1)) held="$held$f"$'\n'
done
echo "lists of SubagentStart alone: $n"
printf '%s' "$held"
