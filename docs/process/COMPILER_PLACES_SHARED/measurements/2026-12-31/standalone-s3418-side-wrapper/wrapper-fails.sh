#!/usr/bin/env bash
# Counts the side builds of the shared tools since <UTC time> whose cargo could not run the wrapper that gives a compiler place back.
awk -v since="${1:?since}" '
  match($0, /\([0-9]{4}-[0-9][0-9]-[0-9][0-9]T[0-9:]+Z\)$/) { at = substr($0, RSTART + 1, RLENGTH - 2) }
  at >= since && /rustc-gives-way\.sh/ && /could not|No such file|rror/ { n++ }
  END { print "side builds failed on the wrapper: " n + 0 }' "${KARO_SIDE_LOG:-$HOME/.cache/l7r-tools/side/build.log}"
