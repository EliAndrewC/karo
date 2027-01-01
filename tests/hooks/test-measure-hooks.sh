#!/usr/bin/env bash
# GUARD_EDIT_OK: the test companion of the new measure-hooks.sh guard (feature 146, at the GM's request).
#
# Tests for measure-hooks.sh. Feeds PreToolUse events and asserts when an expensive measurement is
# blocked. Run: tests/hooks/test-measure-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# feature 449 T008: the guard is Rust - the link `measure-hooks.sh` beside this suite runs `karo-guard --only measure-hooks`
HOOK="$HERE/measure-hooks.sh"
PASS=0; FAIL=0
# GUARD_EDIT_OK: feature 162 - EVERY vector in this file writes its guard-log entries to a
# throwaway directory. Without this the suite pollutes the real census (`make audit`), which
# exists to answer whether a guard is worth what it costs: 160 entries appeared there within
# minutes of the census landing, nearly all of them fixtures.
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch GUARD_LOG_ROOT; export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
# GUARD_EDIT_OK: 2026-09-26 - stderr is captured in a file of THIS run's own, not a fixed /tmp path that every
# concurrent hooks-test (one per session's gate) rewrote under the others (it failed the batching suite's greps).
HOOK_ERR=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$HOOK_ERR"' EXIT

# GUARD_EDIT_OK: 535 T15 - which commands count, the resets, the cadence rule and the words are the guard's Rust tests
# (rust/guard/run_state/src/guards/measure_hooks/tests.rs). This suite keeps what a run alone proves: the launcher, one
# refusal, the reminder read as JSON on stdout, the cadence window as shipped (the Rust tests give their own), and the log on disk.
# GUARD_EDIT_OK: feature 328 (2026-10-08) - every event names a throwaway tree as its cwd: the cadence rule reads that
# tree's run records (its .git/karo-records/run-log, 462 T595), and the repository's own log (whatever gate ran last) must not decide a vector here.
setup() { scratch STATE_DIR; export MEASURE_STATE_DIR="$STATE_DIR"; scratch EV_CWD; mkdir -p "$EV_CWD/.git"; export EV_CWD; }
teardown() { rm -rf "$STATE_DIR" "$EV_CWD"; }
# GUARD_EDIT_OK: feature 164 - a REAL json encode. The old printf left a multi-line command as raw
# newlines inside a JSON string, which is invalid JSON, so a hook doing a proper parse saw an empty
# command and every heredoc vector here passed for the wrong reason.
bash_ev() { CMD="$1" jq -nc '{"session_id":"m1","cwd":(env.EV_CWD // "/nonexistent"),"tool_name":"Bash","tool_input":{"command":env.CMD}}'; }
# a green gate's run-log record in the event tree's store: gate_rec <minutes ago>
gate_rec() { mkdir -p "$EV_CWD/.git/karo-records/run-log/2026-10"; local at=$(( $(date +%s) - 60 * $1 - 300 )); jq -nc --arg u "$(date -u -d "@$at" +%Y-%m-%dT%H:%M:%SZ)" --arg w "$(realpath "$EV_CWD")" '{"utc": $u, "target": "done", "seconds": 300, "result": "green", "tree": $w}' > "$EV_CWD/.git/karo-records/run-log/2026-10/$(date -u -d "@$at" +%Y%m%dT%H%M%S)-1.json"; }
edit_ev() { printf '{"session_id":"m1","tool_name":"Edit","tool_input":{"file_path":"%s"}}' "$1"; }
run() { "$HOOK" pretool <<<"$1" 2>"$HOOK_ERR"; }

check() { # label expected(ok|blocked) rc
  if { [ "$2" = ok ] && [ "$3" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$3" -ne 0 ]; }; then
    echo "  ok    $1"; PASS=$((PASS+1))
  else
    echo "  FAIL  $1 (expected $2, rc=$3)"; [ -s "$HOOK_ERR" ] && sed 's/^/        /' "$HOOK_ERR"; FAIL=$((FAIL+1))
  fi
}

# GUARD_EDIT_OK: feature 162 - the budget is 1 now (GM 2026-08-30: *"should we make it so we start
# blocking at 2 in a row instead of 3 in a row?"*), so the vectors move from "the third" to "the
# second". Nothing else about the state machine changed and every other vector below is untouched.
echo "1. THE MOTIVATING CASE: measure, write one test, measure"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once.
# Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
setup
FIRST=$(run "$(bash_ev 'make done FULL=1')"); check "the first measurement is allowed" ok $?
printf '%s' "$FIRST" | jq -e '.hookSpecificOutput.additionalContext' >/dev/null 2>&1 && { echo "  ok    ...with a reminder, as valid JSON on stdout"; PASS=$((PASS+1)); } || { echo "  FAIL  no reminder in JSON on the first run"; FAIL=$((FAIL+1)); }
run "$(edit_ev '/karo/rust/phases/src/ways/tests.rs')"
run "$(bash_ev 'make done FULL=1')"; check "the SECOND is BLOCKED" blocked $?
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T24)
run "$(bash_ev 'make done FULL=1')"; check "re-issuing goes through (blocks once, no deadlock)" ok $?
teardown

echo "9. the cadence window as shipped, by the real clock (feature 328, 535 T15)"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
setup
gate_rec 70
run "$(bash_ev 'make done')"; check "a gate 70 min after a green one is BLOCKED" blocked $?
teardown
setup
gate_rec 240
run "$(bash_ev 'make done')"; check "a gate past the window goes through" ok $?
teardown

echo "10. every firing is RECORDED (feature 162)"
setup
scratch GL; export GUARD_LOG_DIR="$GL"
run "$(bash_ev 'make done FULL=1')"                  # reminded
run "$(bash_ev 'make done FULL=1')"                  # blocked
run "$(bash_ev 'make done FULL=1  # MEASURE_OK: the record')"   # escaped
for want in reminded blocked escaped; do
  grep -lq "\"event\": \"$want\"" "$GL"/*.json 2>/dev/null && { echo "  ok    a $want entry was written"; PASS=$((PASS+1)); } || { echo "  FAIL  no $want entry in the guard log"; FAIL=$((FAIL+1)); }
done
grep -hq '"detail": "make done FULL=1"' "$GL"/*.json 2>/dev/null && { echo "  ok    the entry records the command, parsed rather than greedily matched"; PASS=$((PASS+1)); } || { echo "  FAIL  the recorded detail is not the command"; FAIL=$((FAIL+1)); }
rm -rf "$GL"; export GUARD_LOG_DIR="$GUARD_LOG_ROOT"   # GUARD_EDIT_OK: feature 162 - restore the FILE-level isolation, never unset it
teardown

echo "11. a log that cannot be written never takes the guard down with it"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once.
setup
export GUARD_LOG_DIR=/proc/nonexistent/guard-log
run "$(bash_ev 'make done FULL=1')"; check "the first run still succeeds with an unwritable log" ok $?
run "$(bash_ev 'make done FULL=1')"; check "...and the second is still blocked" blocked $?
export GUARD_LOG_DIR="$GUARD_LOG_ROOT"   # GUARD_EDIT_OK: feature 162 - restore the FILE-level isolation, never unset it
teardown

echo
# GUARD_EDIT_OK: feature 162 - THE SUITE MUST NOT WRITE TO THE REAL CENSUS. A section that borrows
# GUARD_LOG_DIR has to hand it back; one that `unset` it silently dropped the file-level isolation and
# every later vector wrote fixture events into `make audit`'s totals. Proved rather than remembered.
if [ "${GUARD_LOG_DIR:-}" = "$GUARD_LOG_ROOT" ]; then echo "  ok    the guard log stayed isolated from the real census"; PASS=$((PASS+1));
else echo "  FAIL  GUARD_LOG_DIR was left as '${GUARD_LOG_DIR:-<unset>}' - fixture events would land in make audit"; FAIL=$((FAIL+1)); fi

echo "measure-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
