#!/usr/bin/env bash
# Tests for no-poll-hooks.sh. Feeds the hook a PreToolUse payload for a Bash command and asserts
# whether it blocks. Run: tests/hooks/test-no-poll-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# feature 449 T009: the guard is Rust - the link `no-poll-hooks.sh` beside this suite runs `karo-guard --only no-poll-hooks`
HOOK="$HERE/no-poll-hooks.sh"
# GUARD_EDIT_OK: feature 164 - this guard RECORDS its firings now (feature 162's log), so the suite
# must write its fixtures to a throwaway directory. Without it the suite pollutes `make audit`, whose
# whole purpose is to price a guard from real firings: 24 fixture entries appeared there the first
# time these conversions ran their suites.
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch GUARD_LOG_ROOT; export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
# GUARD_EDIT_OK: 2026-09-26 - stderr is captured in a file of THIS run's own, not a fixed /tmp path that every
# concurrent hooks-test (one per session's gate) rewrote under the others (it failed the batching suite's greps).
HOOK_ERR=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$HOOK_ERR"' EXIT

PASS=0; FAIL=0

run() {  # feed a Bash command through the hook, return its exit code
  jq -nc '{"session_id":"t1","tool_name":"Bash","tool_input":{"command":$ARGS.positional[0]}}' --args -- "$1" \
    | "$HOOK" pretool 2>"$HOOK_ERR"
}

check() { # label, expected(ok|blocked), command
  run "$3" >/dev/null; local rc=$?
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (expected $2, rc=$rc)"; [ -s "$HOOK_ERR" ] && sed 's/^/          /' "$HOOK_ERR"; FAIL=$((FAIL+1))
  fi
}

rewritten() { # label, command, the text the corrected command must contain
  out=$(run "$2" 2>/dev/null)
  got=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.command // empty' 2>/dev/null)
  case "$got" in
    *"$3"*) echo "  ok      $1  ->  $got"; PASS=$((PASS+1)) ;;
    *) echo "  FAIL    $1 was not corrected (got '${got:-<nothing>}', wanted '$3')"; FAIL=$((FAIL+1)) ;;
  esac
}
bgrun() {  # feed a Bash command with run_in_background set, return the exit code
  jq -nc '{"session_id":"t1","tool_name":"Bash","tool_input":{"command":$ARGS.positional[0],"run_in_background":($ARGS.positional[1]=="1")}}' --args -- "$1" "$2" \
    | "$HOOK" pretool 2>"$HOOK_ERR"
}
backgrounded() { # label, command
  local out; out=$(bgrun "$2" 0 2>/dev/null); local rc=$?
  local flag; flag=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.run_in_background // empty' 2>/dev/null)
  if [ "$rc" -eq 0 ] && [ "$flag" = "true" ] && seen out -qi "backgrounded"; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (rc=$rc, run_in_background='${flag:-<unset>}')"; FAIL=$((FAIL+1))
  fi
}
alive() { # label, expected(alive|dead), args...
  local lbl="$1" want="$2"; shift 2
  "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$@" >/dev/null 2>&1; local rc=$?
  if { [ "$want" = alive ] && [ "$rc" -eq 0 ]; } || { [ "$want" = dead ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $lbl"; PASS=$((PASS+1))
  else
    echo "  FAIL    $lbl (expected $want, rc=$rc)"; FAIL=$((FAIL+1))
  fi
}
run_bg() {  # a backgrounded command through the hook; stdout is the rewrite, stderr in $HOOK_ERR
  jq -nc '{"session_id":"t1","tool_name":"Bash","cwd":"/","tool_input":{"command":$ARGS.positional[0],"run_in_background":true}}' --args -- "$1" \
    | "$HOOK" pretool 2>"$HOOK_ERR"
}
bg_case() {  # label, expected (cron|pass), command
  run_bg "$3" >/dev/null; local rc=$?
  if { [ "$2" = cron ] && [ "$rc" -eq 2 ] && grep -q 'CronCreate(cron="' "$HOOK_ERR"; } || { [ "$2" = pass ] && [ "$rc" -eq 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (expected $2, rc=$rc)"; sed 's/^/          /' "$HOOK_ERR"; FAIL=$((FAIL+1))
  fi
}

case_1() {
echo "1. the exact 2026-07-25 bug and its relatives are blocked"
# Asserts NO_POLLING.busy_waits.
# Asserts NO_POLLING.disguised_sleeps.
check "the real one: pgrep-self-match poll loop" blocked \
  'for i in $(seq 1 80); do if ! pgrep -f "make done" >/dev/null 2>&1; then break; fi; command sleep 5; done; tail -18 /tmp/out'
# GUARD_EDIT_OK: feature 164 - a STANDALONE self-matching pattern is now CORRECTED rather than
# refused (GM 2026-08-30), so these two vectors move from "blocked" to "rewritten, with the bracket".
# The loop above KEEPS its block, and that ordering is the point: the correction runs last, after the
# busy-wait refusals, because when it ran first it rewrote the original 2026-07-25 command and let
# the 10.9-minute busy-wait through. This suite caught that.
rewritten "bare literal pattern is bracketed" 'pgrep -f "resvg --width"' '[r]esvg --width'

}

case_5() {
echo "5. the detached-run wait, and nothing wider (feature 165)"
# Asserts NO_POLLING.periodic_reports.
backgrounded "a foreground file watch is backgrounded and told" "until grep -q 'gate green' /tmp/gate.log; do sleep 10; done"

}

case_4b() {
echo "4b. an escaped wait still gets the self-match correction"
ESCAPED_SELF='POLL_OK="waits on the detached page-check gate writing its log"; L=/tmp/pc.log; until grep -qE "passed|failed" $L 2>/dev/null && ! pgrep -f "make page-check" >/dev/null; do sleep 5; done; tail -6 $L'
rewritten "the 2026-09-08 waiter: escaped AND corrected (scoped since 2026-09-28)" "$ESCAPED_SELF" 'karo-gate.sh own-make page-check'
# GUARD_EDIT_OK: 2026-09-08 - both entries land: the escape (rule poll-ok) and the rewrite
if grep -rlq 'poll-ok' "$GUARD_LOG_ROOT" && grep -rlq 'escaped-self-match' "$GUARD_LOG_ROOT"; then
  echo "  ok      the escaped-and-corrected wait records both the escape and the rewrite"; PASS=$((PASS+1))
else
  echo "  FAIL    the escaped-and-corrected wait did not record both entries"; FAIL=$((FAIL+1))
fi
rewritten "a make-run wait is scoped to this tree" 'pgrep -f "make done"' 'karo-gate.sh own-make done'
grep -rlq 'self-match-scoped' "$GUARD_LOG_ROOT" && { echo "  ok      the scoping is recorded under its own rule slug"; PASS=$((PASS+1)); } || { echo "  FAIL    no self-match-scoped entry"; FAIL=$((FAIL+1)); }

}

case_4c() {
echo "4c. karo-gate own-make counts only this tree's runs"
OWN="$HERE/../../scripts/gates/karo-gate.sh own-make"
scratch PROBE_A; scratch PROBE_B; git -C "$PROBE_B" init -q
( cd "$PROBE_A" && exec -a "make own-make-probe-target" sleep 30 ) & PROBE_PID=$!
command sleep 0.3  # POLL_OK: let the probe process start before asking about it
( cd "$PROBE_B" && $OWN own-make-probe-target ) && { echo "  FAIL    another tree's run was counted"; FAIL=$((FAIL+1)); } || { echo "  ok      another tree's run is not counted"; PASS=$((PASS+1)); }
( cd "$PROBE_A" && $OWN own-make-probe-target ) && { echo "  ok      this tree's own run is counted"; PASS=$((PASS+1)); } || { echo "  FAIL    this tree's own run was missed"; FAIL=$((FAIL+1)); }
kill "$PROBE_PID" 2>/dev/null; wait "$PROBE_PID" 2>/dev/null
( cd "$PROBE_A" && $OWN own-make-probe-target ) && { echo "  FAIL    a finished run still counts"; FAIL=$((FAIL+1)); } || { echo "  ok      a finished run no longer counts"; PASS=$((PASS+1)); }
rm -rf "$PROBE_A" "$PROBE_B"

# GUARD_EDIT_OK: feature 227 (GM 2026-09-12) - THE WAIT GETS A PROOF OF LIFE, and the shape that already
# carries one stops being refused. The incident: a detached `make placement-stages` finished its work and was
# then killed before it could flush stdout - by the kernel's OOM killer, 36 firings in this container - and
# the waiter sat on a pattern that was never going to be printed. The GM: *"the hook should add the second
# proof of life check to what is being waited for"*, because *"simply telling you to set a watch properly next
# time is bad engineering practice."*
}

case_7() {
echo "7. a wait that finds itself is refused, a make wait with a path is scoped, and every wait ends"
# Asserts WAIT_BOUNDED_BY_PRODUCER.no_self_match.
# Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
# Asserts NO_POLLING.make_waits_scoped.
# Asserts NO_POLLING.patterns_bracketed.
NP_NEVER=$(mktemp)
np_cmd=$(bgrun "until grep -q NEVER-WRITTEN $NP_NEVER; do sleep 1; done; echo FALSE-SUCCESS" 1 2>/dev/null | jq -r '.hookSpecificOutput.updatedInput.command // empty' 2>/dev/null)
np_out=$(exec 9>>"$NP_NEVER"; KARO_WAIT_T0=1 timeout 20 sh -c "$np_cmd" 2>/dev/null); np_rc=$?
if [ "$np_rc" -eq 4 ] && seen np_out -q "WAIT TIMED OUT" && ! seen np_out -q FALSE-SUCCESS; then
  echo "  ok      past the ceiling the wait ends with status 4 and says so - nothing after the loop runs"; PASS=$((PASS+1))
else echo "  FAIL    the ceiling did not end the wait (rc=$np_rc, out='$np_out', cmd='$np_cmd')"; FAIL=$((FAIL+1)); fi
rm -f "$NP_NEVER"
scratch PROBE_C
( cd "$PROBE_C" && exec -a "bash -c make own-make-shell-probe & until" sleep 30 ) & NP_SHELL=$!
sleep 0.5
( cd "$PROBE_C" && "$HERE/../../scripts/gates/karo-gate.sh" own-make own-make-shell-probe ) && { echo "  FAIL    a shell that only names the make run was counted as the run"; FAIL=$((FAIL+1)); } || { echo "  ok      a shell that only names the make run is not the run"; PASS=$((PASS+1)); }
kill "$NP_SHELL" 2>/dev/null; wait "$NP_SHELL" 2>/dev/null; rm -rf "$PROBE_C"

}

case_6b() {
echo "6b. writer-alive.sh answers from the file, not from a pattern"
scratch WA_DIR
alive "nothing named: no claim either way" alive
alive "a file that does not exist yet: the producer is starting" alive "$WA_DIR/not-yet.log"
: > "$WA_DIR/fresh.log"
alive "a file just written: alive on the staleness belt" alive "$WA_DIR/fresh.log"
touch -d "2 hours ago" "$WA_DIR/fresh.log"
alive "...unheld and long unwritten: the producer is gone" dead "$WA_DIR/fresh.log"
# 451 T61: A QUIET LOG OVER A LIVE RUN. A run that appends a line between its steps (`for c in a b; do make $c > $c.log; echo
# "$c rc=$?" >> sum.txt; done`) holds the summary open only for each echo, so between steps nothing holds it and it ages past the
# belt: the helper called it gone (2026-11-21, T55's builder: `until grep -q ^total seq.times` ended at 55 s, exit 3, while the run
# ran; 8 of the 11 firings found on disk were the same false "gone"). The run's own process WRITES the file, on its command line or
# in the script it runs; a waiter or a reader naming it is no proof of anything.
# a forked child carries this suite's command line until it execs: each is read once its own line names what it must
wa_settle() { local i; for i in $(seq 100); do grep -q "$2" "/proc/$1/cmdline" 2>/dev/null && return 0; sleep 0.05; done; }
bash -c "sleep 30; echo x >> '$WA_DIR/fresh.log'" </dev/null >/dev/null 2>&1 & WA_RUN=$!
wa_settle "$WA_RUN" fresh.log
alive "a live run that writes it, quiet between its steps: alive" alive "$WA_DIR/fresh.log"
kill "$WA_RUN" 2>/dev/null; wait "$WA_RUN" 2>/dev/null
touch -d "2 hours ago" "$WA_DIR/fresh.log"
printf 'sleep 30\necho step >> %s/fresh.log\n' "$WA_DIR" > "$WA_DIR/steps.sh"
bash "$WA_DIR/steps.sh" </dev/null >/dev/null 2>&1 & WA_RUN=$!
wa_settle "$WA_RUN" steps.sh
alive "a live script whose text writes it: alive" alive "$WA_DIR/fresh.log"
kill "$WA_RUN" 2>/dev/null; wait "$WA_RUN" 2>/dev/null
# 451 T71: A COMMAND THAT OPENS WITH ITS ASSIGNMENT. The harness runs a command as `eval '<command>'`, so in `B=<dir>; ... | tee -a
# $B/phases.log` the assignment follows a quote: T151 part B's call, moved to the background by the harness at 180 s, read gone while
# it ran (2026-11-18, `bcmk2v816`, exit 3, 207 s quiet), since the walk read no `B` and its target held a `$`.
bash -c "source /dev/null && eval 'B=$WA_DIR; sleep 30; echo \"pointers rc=0\" | tee -a \$B/fresh.log'" </dev/null >/dev/null 2>&1 & WA_RUN=$!
wa_settle "$WA_RUN" fresh.log
alive "a live call whose command opens with its assignment and tees into it: alive" alive "$WA_DIR/fresh.log"
# The call is ended SHELL FIRST, its sleep after (451 T139): with the sleep killed first (`pkill -P` then `kill`), a shell that ran on
# between the two forked its `echo | tee -a fresh.log`, and that tee outlived `wait $WA_RUN` to write or hold fresh.log after the
# next case's touch - "expected dead, rc=0" under load (2026-11-22 at T118's closing run, 2026-11-27 in a batch gate; 3 of 3 red on a
# copy with the tee slowed 2 s and the second kill 0.5 s late, 0 of 3 with the order below under the same delays, measured
# 2026-11-27). A shell killed while its sleep still runs forks nothing more; the sleep's pid is read before, since `pkill -P` finds
# no child of a dead shell.
WA_KIDS=$(pgrep -P "$WA_RUN" 2>/dev/null); kill "$WA_RUN" 2>/dev/null; wait "$WA_RUN" 2>/dev/null; kill $WA_KIDS 2>/dev/null
bash -c "until grep -q NEVER-T61 '$WA_DIR/fresh.log'; do sleep 3; done" </dev/null >/dev/null 2>&1 & WA_W1=$!
bash -c "while ! grep -q NEVER-T61 '$WA_DIR/fresh.log'; do sleep 3; done" </dev/null >/dev/null 2>&1 & WA_W2=$!
wa_settle "$WA_W1" NEVER-T61; wa_settle "$WA_W2" NEVER-T61
# Quiet again, touched after the waiters settled (451 T97: the call above once ran its `tee` before this touch, 7 of 20 trials,
# measured 2026-11-21, /tmp/t97/race.sh; since 451 T139 that call forks no tee at its end, and the touch stays here all the same).
touch -d "2 hours ago" "$WA_DIR/fresh.log"
alive "two waiters on one quiet file and no run: still gone" dead "$WA_DIR/fresh.log"
kill "$WA_W1" "$WA_W2" 2>/dev/null; wait "$WA_W1" "$WA_W2" 2>/dev/null
# 451 T61: A READER IS NO RUN EITHER. The Monitor tool's `tail -f f | grep` holds the file open READ-ONLY, which `fuser` counted as a
# writer (measured 2026-11-21: `fuser -s f` exited 0 over `tail -f f | grep X`, the file two hours unwritten), and a file-test wait
# (`until [ -s f ]`) greps nothing, so no waiter test sets it aside - while the shell around each names the file. Only a descriptor
# open for WRITING, or a live process whose text writes the file, is life; each reader held a dead run's wait to its ceiling.
: > "$WA_DIR/quiet.log"; touch -d "2 hours ago" "$WA_DIR/quiet.log"
( exec 8<"$WA_DIR/quiet.log"; "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$WA_DIR/quiet.log" >/dev/null 2>&1 ) && \
  { echo "  FAIL    a descriptor held only for reading: gone (read alive)"; FAIL=$((FAIL+1)); } || \
  { echo "  ok      a descriptor held only for reading: gone"; PASS=$((PASS+1)); }
bash -c "tail -f '$WA_DIR/quiet.log' | grep --line-buffered NEVER-T61" </dev/null >/dev/null 2>&1 & WA_R1=$!
bash -c "until [ -s '$WA_DIR/quiet.log' ]; do sleep 3; done" </dev/null >/dev/null 2>&1 & WA_R2=$!
wa_settle "$WA_R1" quiet.log; wa_settle "$WA_R2" quiet.log
for i in $(seq 100); do fuser -s "$WA_DIR/quiet.log" 2>/dev/null && break; sleep 0.05; done  # the tail has opened it
alive "a Monitor's tail -f and a file-test wait on a quiet file, and no run: still gone" dead "$WA_DIR/quiet.log"
pkill -P "$WA_R1" 2>/dev/null; kill "$WA_R1" "$WA_R2" 2>/dev/null; wait "$WA_R1" "$WA_R2" 2>/dev/null
# 451 T71: a waiter and a reader whose command opens with its assignment (T178's own wait, `S=<dir>; until grep -q ... $S/phases.log`)
# read that assignment too, and still write nothing
bash -c "source /dev/null && eval 'S=$WA_DIR; until grep -q NEVER-T71 \$S/quiet.log; do sleep 3; done; tail -1 \$S/quiet.log'" </dev/null >/dev/null 2>&1 & WA_R3=$!
bash -c "source /dev/null && eval 'S=$WA_DIR; tail -f \$S/quiet.log | grep --line-buffered NEVER-T71'" </dev/null >/dev/null 2>&1 & WA_R4=$!
wa_settle "$WA_R3" quiet.log; wa_settle "$WA_R4" quiet.log
for i in $(seq 100); do fuser -s "$WA_DIR/quiet.log" 2>/dev/null && break; sleep 0.05; done  # the tail has opened it
alive "a waiter and a reader opening with their assignment, and no run: still gone" dead "$WA_DIR/quiet.log"
pkill -P "$WA_R3" 2>/dev/null; pkill -P "$WA_R4" 2>/dev/null; kill "$WA_R3" "$WA_R4" 2>/dev/null; wait "$WA_R3" "$WA_R4" 2>/dev/null
# the helper asks its own tree's wrapper by a clean path (451 T61): called as `lib/../karo-guard.sh`, the wrapper took `..` for its
# tree's name, built into ~/.cache once and never rebuilt, and every answer came from that stale binary - the two alive cases above
# passed on it while the walk's source had changed
WA_CALL=$(env -u BASH_XTRACEFD bash -x "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$WA_DIR/quiet.log" 2>&1 >/dev/null | grep -- '--finished-run alive' | head -1)
case "$WA_CALL" in
  *karo-guard.sh*) case "$WA_CALL" in */../*|*/./*) echo "  FAIL    the helper asks the wrapper by a clean path (got: $WA_CALL)"; FAIL=$((FAIL+1)) ;;
                    *) echo "  ok      the helper asks the wrapper by a clean path"; PASS=$((PASS+1)) ;; esac ;;
  *) echo "  FAIL    the helper asks the wrapper on a quiet unheld file (no call traced)"; FAIL=$((FAIL+1)) ;;
esac
# 535 T27: A CALLER'S BUILD SETTINGS STAY OUT OF THE QUESTION. They took it off develop's guard, and a build then left it unanswered.
# Asked through a copy of the helper beside a launcher that answers only where it is given none of them.
# Asserts WAIT_BOUNDED_BY_PRODUCER.writer_alive.
mkdir "$WA_DIR/lib" && cp "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$WA_DIR/lib/"
printf '#!/usr/bin/env bash\n[ -n "${KARO_GUARD_BUILD_SECS+x}${KARO_GUARD_OWN_BUILD+x}${KARO_GUARD_PRINT_FRESH+x}" ] || echo "alive 1 writes it"\n' > "$WA_DIR/karo-guard.sh"; chmod +x "$WA_DIR/karo-guard.sh"
( export KARO_GUARD_BUILD_SECS=5 KARO_GUARD_OWN_BUILD=1 KARO_GUARD_PRINT_FRESH=1; "$WA_DIR/lib/writer-alive.sh" "$WA_DIR/quiet.log" >/dev/null 2>&1 ) && \
  { echo "  ok      a caller's build settings do not reach the question"; PASS=$((PASS+1)); } || \
  { echo "  FAIL    a caller's build settings reached the question (read gone)"; FAIL=$((FAIL+1)); }
# a process holding it open says ALIVE even when the file has not been written for ages - this is the branch
# that answers for every detached run in this repository, since `cmd > log` holds that descriptor throughout
( exec 9>>"$WA_DIR/fresh.log"; "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$WA_DIR/fresh.log" >/dev/null 2>&1 ) && \
  { echo "  ok      a process holding it open: alive"; PASS=$((PASS+1)); } || \
  { echo "  FAIL    a process holding it open should read alive"; FAIL=$((FAIL+1)); }
rm -rf "$WA_DIR"

# GUARD_EDIT_OK: feature 295 items 5-7 - the periodic-report refusal, clauses fitted to their quoting, the sleep in the loop
echo "--- feature 295: the escape of the periodic-report refusal ---"
scratch P_DIR
printf 'N=${1:-3600}\nuntil [ "$SECONDS" -ge "$N" ]; do sleep 60; done\necho report\n' > "$P_DIR/watch4.sh"
bg_case "CRON_OK with a reason lets a periodic report through" pass \
  "CRON_OK='the GM asked for a watcher here' POLL_OK='hourly progress report' bash $P_DIR/watch4.sh 3600"
rm -rf "$P_DIR"

}

case_8() {
echo "8. the DETACH_OK escape is written to the guard log"
# Asserts NO_POLLING.untracked_runs.
check "DETACH_OK with a reason" ok 'make static &  # DETACH_OK: a probe of the guard here'
grep -rqs '"detach-ok"' "$GUARD_LOG_ROOT" \
  && { echo "  ok      ...and the escape is recorded in the guard log"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the DETACH_OK escape was not recorded"; FAIL=$((FAIL+1)); }
}

case_9() {
echo "9. a main-session wait slower than its check is refused, naming the 60 s form (feature 451 T16, D13)"
# Asserts NO_POLLING.slow_waits.
check "SLOW_POLL_OK with a reason" ok 'until grep -q DONE /tmp/a.log; do sleep 480; done  # SLOW_POLL_OK: the producer writes hourly'
grep -rqs '"slow-poll-ok"' "$GUARD_LOG_ROOT" \
  && { echo "  ok      ...and the escape is recorded in the guard log"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the SLOW_POLL_OK escape was not recorded"; FAIL=$((FAIL+1)); }
}

# GUARD_EDIT_OK: feature 383 amendment 4 (plan D28) - the sections as cases, run in parallel parts (tests/hooks/parts.sh)
part_env() { HOOK_ERR="$T/hook-err"; : > "$HOOK_ERR"; GUARD_LOG_ROOT=$GUARD_LOG_DIR; mkdir -p "$GUARD_LOG_ROOT"; }  # each part its own captured stderr and guard log
CASES=(case_1 case_5 case_4b case_4c case_7 case_6b case_8 case_9)
declare -A WEIGHT=()
# shellcheck source=/dev/null
source "$HERE/parts.sh"
# one start of the launcher, before the parts, which then ask the guard itself
check "a busy-wait, by the launcher" blocked 'while ! nc -z localhost 8080; do sleep 2; done'
guard_named
run_parts ${NOPOLL_PARTS:-6}

echo
echo "no-poll-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
