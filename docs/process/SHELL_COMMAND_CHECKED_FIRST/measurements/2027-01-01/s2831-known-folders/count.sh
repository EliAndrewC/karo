#!/usr/bin/env bash
# Counts, a day since a time, the searches of the whole disk that were refused, and those run whole by the escape, and in all those run over
# the known folders in place of the root. count.sh <from, ISO UTC>, by the guard log.
from=${1:?from}
make -s guard-log GUARD=shell-check SINCE="${from%%T*}" FULL=1 | awk -v from="${from%Z}" -v now="$(date -u +%s)" -v start="$(date -u -d "$from" +%s)" '
  /^20[0-9][0-9]-/ { on = $1 >= from; rule = $NF; told = 0
    if (on && rule == "blocked/whole-disk") refused++
    if (on && rule == "rewrote/whole-disk-known-folders") over++
    next }
  on && !told && rule == "escaped/shell-check-ok" && /(find|bfs|du|grep|rg) ([^|;]* )?\/( |$)/ { told = 1; whole++ }
  END { days = (now - start) / 86400; if (days < 1) days = 1
    printf "REFUSED A DAY %.1f\nRUN WHOLE BY THE ESCAPE A DAY %.1f\nRUN OVER THE KNOWN FOLDERS %d\n", refused / days, whole / days, over }'
