#!/usr/bin/env bash
# Tries the refusal of new_slow.rs at the real `make rust-test`, on T01's fast tests and two slow ones given to the crate `author` for the while: prints each run's form, load, exit code and what was said.
# trial.sh <runs> <form>..., from the top of a builder's tree that changed the checks; the forms: plain, tagged, signed, yes, endless
set -u
here=$(cd "$(dirname "$0")" && pwd); at=rust/gate/crates/author/src/fast_new.rs; lib=rust/gate/crates/author/src/lib.rs
fast=$here/../../2026-12-31/f536-t01-calm-time/fast_new.rs.txt
# the crate as it stands, put back at the end: the checks refuse a file that no `mod` line names
was=$(mktemp); cp "$lib" "$was"; trap 'rm -f "$at"; cp "$was" "$lib"; rm -f "$was"' EXIT
printf '\n#[cfg(test)]\nmod fast_new;\n' >> "$lib"
tag='// SLOW: a trial whose work is the question'
signed() { printf '// SLOW, SIGNED:\n// 1. %s, it only reckons\n// 2. no, it starts none\n// 3. no, it waits for nothing\n// 4. no, the size is the trial\n// 5. the work itself is tried\n// 6. a smaller one would be under the bar\n' "$1"; }
# half again the upper bar, and three times the lower, by T01's 11.8 ms a million turns
upper() { printf '#[test]\nfn slow_upper() {\n    work(12_700_000);\n}\n'; }
lower() { printf '#[test]\nfn slow_lower() {\n    work(2_540_000);\n}\n'; }
runs=$1; shift
for form in "$@"; do for i in $(seq "$runs"); do
  { sed '/^fn slow_work/,$d' "$fast" | sed '$d'
    case $form in
      plain) upper; echo; lower ;;
      tagged) echo "$tag"; upper; echo; echo "$tag"; lower ;;
      signed) signed no; upper; echo; echo "$tag"; lower ;;
      yes) signed yes; upper; echo; echo "$tag"; lower ;;
      endless) printf '#[test]\nfn slow_endless() {\n    std::thread::sleep(std::time::Duration::from_secs(40));\n}\n' ;;
    esac
    # a run of the same code is answered by the last one, so each has code of its own
    printf '\n#[test]\nfn fast_run_%s() {}\n' "$EPOCHSECONDS"; } > "$at"
  read -r load _ </proc/loadavg; began=$EPOCHREALTIME
  said=$(KARO_GATE_OWN_BUILD=1 make rust-test CRATE=rust/gate/crates/author ONLY="fast_ slow_" 2>&1); code=$?
  printf 'run %s %s load %s code %s took %.1f\n' "$form" "$i" "$load" "$code" "$(bc <<<"$EPOCHREALTIME - $began")"
  grep -o 'rust-checks: SLOW.* - rewrite\|panicked.*\|^error.*' <<<"$said" | sort -u
  printf '%s\n' "$said" > "/tmp/536-t02-$form.txt"
done; done
