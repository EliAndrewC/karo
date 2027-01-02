#!/usr/bin/env bash
# static-run.sh - make static's steps, every one run and every red reported together (feature 468 T17).
# Run: scripts/gates/static-run.sh   (make static runs it; exit 0 = every step green, 1 = any step red, 2 = a usage error)
#
# WHY (468 T17; the GM 2026-12-01: "separate things that can be shown to work independently so that we don't have to rerun
# everything every time"): make static's steps were the lines of one make recipe, and make stops a recipe at its first failing line,
# so a lint red hid the coverage, dead-code, spec-lint and audit steps after it - lane-69-1.log's lint was red and `rust cover` and
# `rust dead` never ran, and r100 met a coverage red "the gate log never reached"; each hidden red cost one more fix-up round. Here
# every step runs, each a unit of its own, and the run ends with one line naming every red, as make done's phases already do.
#
# SIDE BY SIDE: no step reads what another writes - the Rust checks each keep their results in their own kept file a crate and a
# command (`rust/gate/crates/rustc/src/rustc/kept.rs`), share the one run's directory lock (`runlock.rs`: the outermost make above
# them is one run), and each compile takes a machine-wide build slot (`slot.rs`), which keeps the machine's compiles bounded as
# before; the rest read the tree and write only their own temporary directories. So every step starts at once and the wall time is
# the longest step's, not their sum (measured in F468: `rust lint` and `rust cover` are nearly all of it).
#
# REUSE: the Rust steps keep each crate's green result and run again only where its inputs moved (449 T93), so a second attempt
# re-runs only the crates its fix touched; the other steps are seconds each and run beside the Rust ones, hidden in their wall time.
#
# OUTPUT: each step's output is shown whole as the step ends (in the order they end, so a red is seen while the rest still run), under
# a header `== static: <step> == <green|RED> <seconds> s`; the last line names every red step.
#
# EACH STEP'S OWN LINE THE MOMENT IT ENDS (468 T29; the GM 2026-12-01, of every red reported together at the end: "is it better than
# having them report in parallel?"): the printed output above reaches no reader while the run goes on where make done keeps it
# (at rust-only its statics run beside the tests into static.log, shown after them), so the lane read a coverage red's files only
# when the whole gate ended. Each step, as it ends and from its own subshell, writes one `Phase` line to the feature's event log
# (`karo-gate measure event-log phase`, the one writer): step `static`, its label as `name`, its span and exit code, and for a red its
# whole output kept in the common git directory as `log` (`karo-static-failed/<utc>-<step index>-p<pid>.log`, the hook suites' form,
# 451 T414) and its first STATIC_FINDINGS non-blank lines (a GUESS knob, 3) as `findings`. The lane's stream (468 T18,
# `rust/gate/crates/lane_batch/src/run/stream.rs`) reads each red step's kept log as part of the attempt's output, each step its
# own unit, so a cover red owes its fix-up within seconds while the tests still run. STATIC_FAILED_KEEP (a GUESS knob, 50) bounds
# the kept logs, the oldest removed once a run before the fan-out; no reader but a person and the stream opens them.
#
# THE LAUNCHERS are the tree's own; a project that holds none of our tools has none, and takes those this file stands beside, the running
# build's (S3635: every step was red there, `No such file`).
#
# Seams for the suite (tests/hooks/test-static-run.sh): STATIC_GATE (the gate launcher), STATIC_GUARD (the guard launcher),
# STATIC_ROOT (the tree). LINT_OWN=<rev> reaches `rust lint --own` (462 T581).
# THE LINT IN ONE WIDE SLOT (468 T225): the lint step asks `--wide`, every owed crate's passes side by side under one wide build slot
# (`rust/gate/crates/rustc/src/rustc/lint/wide.rs`), where a builder's lint takes the small lane one pass at a time.
set -uo pipefail
ROOT=${STATIC_ROOT:-$(git rev-parse --show-toplevel 2>/dev/null)}
[ -n "$ROOT" ] || { echo "static-run.sh: not in a git tree - run it as make static from the clone or a pool tree" >&2; exit 2; }
HERE=$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd) || exit 2
# the launcher <path>: the tree's own, else this build's
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
launcher() { if [ -x "$ROOT/$1" ]; then echo "$ROOT/$1"; else echo "$HERE/$1"; fi; }
G=${STATIC_GATE:-$(launcher scripts/gates/karo-gate.sh)}
GUARD=${STATIC_GUARD:-$(launcher scripts/hooks/karo-guard.sh)}
# each run is recorded in the usage log as the check `static-run`, passed or refused
record() { "$G" log usage --tool static-run --kind check --outcome "$1" >/dev/null 2>&1 || true; }

# the steps, in make static's old order: a label (the words the gate log is searched by) and its command
LABELS=(); CMDS=()
step() { LABELS+=("$1"); shift; CMDS+=("$(printf '%q ' "$@")"); }
# is the step one the tree's project has? No only where its list says so: a list that cannot be read leaves the step in, which then refuses
listed() { ( cd "$ROOT" && "$G" check listed "$1" "$2" ) >/dev/null 2>&1; [ $? != 1 ]; }
# asked whatever `line-bar-at` says: the gate is its last place
# PROCESS: FILE_LINE_CAP.over_bar_refused
step "check file-scale --selftest"    "$G" check file-scale --selftest
step "check file-scale"               "$G" check file-scale .
if listed checks question-size; then step "check question-size --all" "$G" check question-size --all; fi
step "check md-size --all"            "$G" check md-size --all
# PROCESS: RESEARCH_CLAIMS_CHECKED.every_decision_claimed
if listed commands claims; then step "claims coverage --rust" "$G" claims --root "$ROOT" coverage --rust; fi
if [ -n "${LINT_OWN:-}" ]; then
  step "rust lint --own $LINT_OWN"    "$G" rust lint --own "$LINT_OWN" --wide
else
  step "rust lint"                    "$G" rust lint --wide
fi
# PROCESS: RUST_FORMATTED_ON_COMMIT.gate_check_kept
# PROCESS: RUST_FORMATTED_ON_COMMIT.once_at_commit
# `--by-hand`: in a tree a builder holds the step asks nothing (S3755), its hand-in formats; in every other tree it checks as ever
step "rust format --check"            "$G" rust format --check --by-hand
# PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full
# its tests start launchers of their own, which the gate's named tools are not for (534 T28; S2502)
step "rust cover"                     env -u KARO_GATE_FRESH_ALL -u KARO_GUARD_FRESH "$G" rust cover
step "rust dead"                      "$G" rust dead
step "check spec-lint --selftest"     "$G" check spec-lint --selftest
# PROCESS: SPEC_LINTED_BEFORE_REVIEW.run_before_round
step "check spec-lint --delta"        "$G" check spec-lint --delta .
# PROCESS: CODE_COMMENT_SAYS_WHY.one_comment_form
step "check comment-form --tree"      "$G" check comment-form --tree "$ROOT"
step "check audit-register --selftest" "$G" check audit-register --selftest
# PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.asked_at_landing
step "check audit-register --delta"   "$G" check audit-register --delta "$ROOT"
# PROCESS: CONFLICT_MARKERS_NEVER_STAGED.tracked_scanned
step "check conflict --selftest"      "$G" check conflict --selftest
step "check conflict --tracked"       "$G" check conflict --tracked .
# PROCESS: GUARD_CRATE_NOT_DEPENDED_ON.no_dependent
step "check guard-deps"               "$G" check guard-deps --root "$ROOT"
# PROCESS: COVERAGE_FLOOR_FULL.nothing_marked_out
step "check coverage-marks"           "$G" check coverage-marks --root "$ROOT"
# the rules that only a read of the whole tree can ask, once unit tests of the crates that hold them (491 T30)
step "check tree-scans"               "$G" check tree-scans --root "$ROOT"
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.derivation_tested
step "guard deps --check"             env KARO_GUARD_RUN=$$ KARO_GUARD_BUILD_SECS=600 "$GUARD" deps --check
step "make-docs --check"              "$G" make-docs . --check

COMMON=$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
KEEP=${STATIC_FAILED_KEEP:-50}; case $KEEP in '' | *[!0-9]*) KEEP=50 ;; esac
FINDINGS=${STATIC_FINDINGS:-3}; case $FINDINGS in '' | *[!0-9]*) FINDINGS=3 ;; esac
# the kept logs bounded once a run, before any step keeps its own
if [ -n "$COMMON" ] && [ -d "$COMMON/karo-static-failed" ]; then
  ls "$COMMON/karo-static-failed" | grep -E '^[0-9]{8}T[0-9.]+Z-.+\.log$' | sort | head -n "-$KEEP" \
    | while IFS= read -r f; do rm -f "$COMMON/karo-static-failed/$f"; done
fi
CPU_SAID=
. "$HERE/scripts/hooks/lib/cpu-spent.sh" 2> /dev/null || cpu_said() { :; }
# step <i>'s Phase line (the header's EACH STEP'S OWN LINE): <rc> <t0> <t1> its outcome and span, its log $W/<i>.log; CPU_SAID, its processor
# seconds, for one that keeps no log
said() {
  local i=$1 rc=$2 t0=$3 t1=$4 kept="" name f args=()
  name=${LABELS[$i]//:/-}
  if [ "$rc" != 0 ]; then
    if [ -n "$COMMON" ]; then
      f=$(date -u +%Y%m%dT%H%M%S.%NZ)-$i-p$$.log
      mkdir -p "$COMMON/karo-static-failed" && cp "$W/$i.log" "$COMMON/karo-static-failed/.$f.part" \
        && mv -f "$COMMON/karo-static-failed/.$f.part" "$COMMON/karo-static-failed/$f" && kept=karo-static-failed/$f
    fi
    while IFS= read -r f; do args+=(--finding "$f"); done < <(sed -e 's/\x1b\[[0-9;]*m//g' "$W/$i.log" | grep -v '^[[:space:]]*$' | head -n "$FINDINGS" | cut -c1-300)
  fi
  "$G" measure event-log phase --root "$ROOT" --src static "${args[@]}" "static:$t0:$t1:$rc:$name:${kept:-$CPU_SAID}" >/dev/null 2>&1 || true
}
W=$(mktemp -d "${TMPDIR:-/tmp}/static-run.XXXXXX") || exit 2
declare -A AT=()
# NEVER A BARE `wait` HERE (S2781): a TERM that lands as `wait -n` reaps a step leaves bash holding that step as running, and a bare
# `wait` in the trap then prints `not a child of this shell` without end (22.9 GB on 2026-12-29); `wait <pid>` asks once a step.
kill_steps() { local p; for p in "${!AT[@]}"; do kill -TERM "$p" 2>/dev/null; done; }
# waited for before their folder goes: one still writing there put its own error into the run's last lines (r804, 2026-12-31)
ended() { local p; for p in "${!AT[@]}"; do wait "$p" 2>/dev/null; done; }
stop() { trap '' TERM INT; kill_steps; ended; rm -rf "$W"; exit 143; }
trap stop TERM INT
trap 'rm -rf "$W"' EXIT

# the shell's own clock, in microseconds: a date was started twice a step
T0=${EPOCHREALTIME/[.,]/}
for i in "${!LABELS[@]}"; do
  ( cd "$ROOT" && s=${EPOCHREALTIME/,/.}; eval "${CMDS[$i]}" > "$W/$i.log" 2>&1 </dev/null; rc=$?; e=${EPOCHREALTIME/,/.}; cpu_said 0
    printf '%s %s\n' "$rc" "$(( (${e/./} - ${s/./}) / 100000 ))" > "$W/$i.rc"
    said "$i" "$rc" "$s" "$e"; exit "$rc" ) &
  AT[$!]=$i
done

red=()
while [ "${#AT[@]}" -gt 0 ]; do
  done_pid=; wait -n -p done_pid
  # no listed step named: the loop could end by nothing else, so the run ends red (S2781)
  if [ -z "${done_pid:-}" ] || [ -z "${AT[$done_pid]:-}" ]; then
    printf 'static FAILED: wait -n named no finished step, %s of %s still listed\n' "${#AT[@]}" "${#LABELS[@]}"
    kill_steps; ended; record refused; exit 1
  fi
  i=${AT[$done_pid]}; unset "AT[$done_pid]"
  read -r rc tenths < "$W/$i.rc" 2>/dev/null || { rc=1; tenths=0; }
  secs="$((tenths / 10)).$((tenths % 10))"
  if [ "$rc" = 0 ]; then verdict=green; else verdict=RED; red+=("$i"); fi
  printf '\n\033[1m== static: %s ==\033[0m %s %s s\n' "${LABELS[$i]}" "$verdict" "$secs"
  cat "$W/$i.log"
done

wall=$(( (${EPOCHREALTIME/[.,]/} - T0) / 100000 ))
if [ "${#red[@]}" -gt 0 ]; then
  names=""; for i in $(printf '%s\n' "${red[@]}" | sort -n); do names="$names, ${LABELS[$i]}"; done
  printf '\n\033[1mstatic FAILED: %s of %s steps red - %s\033[0m (every step ran, %s.%s s: fix them together, then re-run once)\n' \
    "${#red[@]}" "${#LABELS[@]}" "${names#, }" "$((wall / 10))" "$((wall % 10))"
  record refused
  exit 1
fi
printf '\nstatic: all %s steps green (%s.%s s)\n' "${#LABELS[@]}" "$((wall / 10))" "$((wall % 10))"
record passed
