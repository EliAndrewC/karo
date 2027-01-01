#!/bin/sh
# prints how many lines of the list of slow tests are no row of its form, and how many crates have a row; 0 and 0 where there is no list yet
list=docs/process/TESTS_DECIDE_ON_VALUES/slow-tests.tsv
[ -f "$list" ] || list=/dev/null
awk -F'\t' '/^#/ || $1 == "crate" { next }
  NF != 6 || $3 + 0 < 10 || $4 != ($3 + 0 >= 100 ? 100 : 10) || $5 !~ /^(yes|no)$/ || seen[$1, $2]++ { bad++; next }
  { crates[$1] }
  END { n = 0; for (c in crates) n++; printf "ROWS OF NO FORM %d\nCRATES LISTED %d\n", bad, n }' "$list"
