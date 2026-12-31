#!/usr/bin/env bash
# six.sh <old test program> <new>: the rewritten tests alone, old and new by turns, the least of five: processor milliseconds of each.
cd "$(git rev-parse --show-toplevel)/rust/gate/crates/lane_tier" || exit; TIMEFORMAT='%U %S'
export CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=karo_gate_lane_tier MAKELEVEL=1 MAKEFLAGS='' GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none
for _ in 1 2 3 4 5; do for side in "old $1" "new $2"; do read -r name exe <<<"$side"
  for t in a_prefix_lacking_a_mend a_prefix_lacking_a_filing a_mend_taken_in_at_the_tip the_first_tier_s_recipes a_failed_test_of_any a_red_not_wholly_named a_blocking_change_the_register where_no_change_passes; do
    d=$(mktemp -d); u=$( { time TMPDIR=$d "$exe" "$t" --test-threads=1 >"$d.o" 2>&1 </dev/null; } 2>&1 ); grep -q ' 0 passed' "$d.o" || echo "$u" | awk -v t="$name $t" '{print ($1+$2)*1000, t}'; rm -rf "$d" "$d.o"; done; done; done | sort -k2,3 -k1,1n | awk '!s[$2 $3]++'
