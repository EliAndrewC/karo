#!/usr/bin/env bash
# Tries the check of new_slow.rs on fast new tests, one slow one and one of half its time while the machine is loaded: prints for each run its load, the seconds the crate's
# test step took and what was said of each test. The crate is `author`, given the tests of fast_new.rs.txt for the while.
# loaded.sh <runs> <busy loops, 0> <seconds they last at most, 600>, from the top of a builder's tree that changed the checks
set -u
here=$(cd "$(dirname "$0")" && pwd); at=rust/gate/crates/author/tests/fast_new.rs
mkdir -p "${at%/*}"; cp "$here/fast_new.rs.txt" "$at"
burners=()
# at the priority of a builder's own checks (KARO_BUILDER_NICE), as other builders' work beside them is
for _ in $(seq "${2:-0}"); do nice -n $((15 - $(nice))) timeout "${3:-600}" sh -c 'while :; do :; done' & burners+=($!); done
trap 'kill "${burners[@]}" 2>/dev/null; rm -rf "${at%/*}"' EXIT
[ "${2:-0}" = 0 ] || sleep "${WARM:-45}"
for i in $(seq "$1"); do
  # a run of the same code is answered by the last one, so each has code of its own
  { cat "$here/fast_new.rs.txt"; echo "#[test]\nfn fast_run_$EPOCHSECONDS() {}"; } | sed "s,\\\\n,\n," > "$at"
  read -r load _ </proc/loadavg; began=$EPOCHREALTIME
  said=$(KARO_GATE_OWN_BUILD=1 make rust-test CRATE=rust/gate/crates/author ONLY="fast_ half_work slow_work" 2>&1)
  printf 'run %s load %s took %.1f\n' "$i" "$load" "$(bc <<<"$EPOCHREALTIME - $began")"
  grep -o 'rust-checks: SLOW.* - rewrite\|panicked.*\|error.*' <<<"$said"
done
