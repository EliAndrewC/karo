#!/usr/bin/env bash
# Lists each process whose parent is process 1, with its session's leader, whether a Claude Code started it, its age and where it writes.
for d in /proc/[0-9]*; do
  p=${d#/proc/}
  read -r pp _ sid < <(sed 's/.*) . //' "$d/stat" 2>/dev/null | cut -d' ' -f1-3)
  [ "$pp" = 1 ] || continue
  env=$(tr '\0' '\n' < "$d/environ" 2>/dev/null | grep -c '^CLAUDE_PID=')
  echo "$p leader=$([ "$sid" = "$p" ] && echo itself || { [ -d "/proc/$sid" ] && echo live || echo gone; }) claude=$env age=$(ps -o etimes= -p "$p" | tr -d ' ') out=$(readlink "$d/fd/1") $(tr '\0\n' '  ' < "$d/cmdline" | cut -c1-90)"
done
