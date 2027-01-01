#!/bin/sh
# Counts the generic functions in the kept coverage reports that ran for one type while a build for another type ran nowhere.
cat /ext/builds/*/cover-joined/lcov-*.info 2>/dev/null | awk -F'[:,]' '
/^SF:/ {sf=$2; split("",at)}
/^FN:/ && $3 ~ /^_RINv/ {at[$3]=$2}
/^FNDA:/ && ($3 in at) {k=sf ":" at[$3]; if ($2>0) ran[k]=1; else idle[k]=1}
END {n=0; for (k in idle) if (k in ran) n++; print "generics run for one type and listed for another: " n}'
