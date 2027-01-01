#!/usr/bin/env bash
# Tests for the guard-file guard, rust/guard, replayed through its link (feature 127, layer 3).
# Run: tests/hooks/test-guard-file-hooks.sh   (exit 0 = all green)
#
# TWO DIRECTIONS (FR-015 + FR-016). Section 2 carries the case the fidelity review put here: an edit
# to a review-subagent definition must NOT be intercepted. It was in the first draft of the spec and
# was removed as unrequested - editing an agent cannot start an expensive run, so a prompt there
# guards nothing and obstructs this project's own procedure for improving review subagents.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/guard-file-hooks.sh"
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

ROOT="$(cd "$HERE/../.." && pwd)"
PASS=0; FAIL=0
# GUARD_EDIT_OK: feature 399 - sections 1-7 run against this clone's own Makefile, so a live `make guard-edit` permit the
# session holds (an hour) let the edit through and failed the suite on correct work (2026-10-19). Its clock is set past
# any live permit; section 8, which tests permits, sets its own clock on each call.
export KARO_PERMIT_NOW=$(( EPOCHSECONDS + 7200 ))

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# The calls are spelled by the shell itself, where a start of jq for each was a third of the suite's programs (535 T39).
# js <text>: J is the text as a JSON string; a control character other than a newline or a tab is in no case here
js() { J=${1//\\/\\\\}; J=${J//\"/\\\"}; J=${J//$'\n'/\\n}; J=\"${J//$'\t'/\\t}\"; }
# ev <file> <new string> [<tool>]: EV is the call
ev() { local f n; js "$1"; f=$J; js "$2"; n=$J; EV="{\"session_id\":\"g\",\"tool_name\":\"${3:-Edit}\",\"tool_input\":{\"file_path\":$f,\"new_string\":$n}}"; }
# run <file> [<new string>] [<tool>]: RC is the guard's answer to it
run() { ev "$1" "${2:-x}" "${3:-Edit}"; "$HOOK" pretool <<<"$EV" >/dev/null 2>"$HOOK_ERR"; RC=$?; }

check() { local rc; run "$2" "${3:-x}" "${4:-Edit}"; rc=$RC
  if { [ "$1" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$1" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1: ${2##*/}"; PASS=$((PASS+1))
  else echo "  FAIL    expected $1 for $2 (rc=$rc)"; FAIL=$((FAIL+1)); fi; }

echo "1. IT FIRES on the files that ARE guards (FR-015)"
# Asserts GUARD_EDIT_STATES_REASON.reason_stated.
# Asserts GUARD_EDIT_STATES_REASON.files_held.
check blocked "/w/Makefile"  # not this tree's: in a builder's it is asked at the hand-in (S2541)
guard_named  # one real start of the launcher shows that the guard is wired in
check blocked "$ROOT/scripts/hooks/gate-hooks.sh"
check blocked "$ROOT/scripts/hooks/make-only-hooks.sh"
check blocked "$ROOT/scripts/hooks/guard-file-hooks.sh"
check blocked "$ROOT/.settings/switches.toml"

echo
echo "2. IT STAYS QUIET on everything else (FR-016)"
# Asserts GUARD_EDIT_STATES_REASON.files_held.
check ok "$ROOT/CLAUDE.md"

echo
echo "3. THE ESCAPE WORKS, and puts the intent in the diff"
# Asserts GUARD_EDIT_STATES_REASON.reason_stated.
check ok "$ROOT/scripts/hooks/make-only-hooks.sh" "GUARD_EDIT_OK - adding a verdict for a new operation"

echo

# GUARD_EDIT_OK: feature 212 - a recipe comment that would RUN is refused on any Makefile, by any
# route, marker or no marker (the GM's relayed ruling after feature 207's 914-level recursion).
echo
echo "5. A RECIPE COMMENT THAT WOULD RUN IS REFUSED (feature 212)"
# Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
# Asserts RECIPE_COMMENT_NEVER_RUNS.no_escape.
# Asserts RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass.
TAB=$(printf '\t')
# Against a Makefile below the root: every Makefile is checked for hazards, and only the root one also takes no marker (section 8).
hazard() { # label, expected, new_string (Edit)
  local rc; run "$ROOT/specs/open/features/001-x/Makefile" "$3" Edit; rc=$RC
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2, rc=$rc)"; sed 's/^/          /' "$HOOK_ERR" | head -3; FAIL=$((FAIL+1)); fi
}
hazard "the 207 shape: a backtick in a : \"...\" comment, WITH the marker" blocked "${TAB}: \"GUARD_EDIT_OK: feature 207 - \`make test-full\` is the gate's test phase\" ; \\"
hazard "the same comment without backticks passes" ok "${TAB}: \"GUARD_EDIT_OK: feature 207 - make test-full is the gate's test phase\" ; \\"
# the other shapes, refused and safe: a Rust test, `the_recipe_detector_fires_on_each_hazard_and_passes_each_safe_form`
run "$ROOT/other/Makefile" "${TAB}: \"a \`backtick\` comment\"" Write
[ "$RC" -ne 0 ] && { echo "  ok      any Makefile, by Write too"; PASS=$((PASS+1)); } || { echo "  FAIL    a Write to another Makefile was not checked"; FAIL=$((FAIL+1)); }
run "$ROOT/Makefile" "${TAB}: \"\`x\`\"" Edit
grep -q "There is no escape token" "$HOOK_ERR" && { echo "  ok      the refusal says there is no escape and how to write it"; PASS=$((PASS+1)); } || { echo "  FAIL    the refusal is unhelpful"; FAIL=$((FAIL+1)); }

echo
echo
echo "6. THE ROSTER OF ROLLED HAMLETS IS A GUARD (feature 217), with its own Read-time context"
# Asserts GUARD_EDIT_STATES_REASON.files_held.
# Asserts GUARD_EDIT_STATES_REASON.told_on_read.
ROSTER="$ROOT/tests/rolls.py"
ev "$ROSTER" "" "Read"; ctx=$("$HOOK" pretool <<<"$EV" 2>/dev/null)
if ! seen ctx -q "roll-audit" && seen ctx -q "docs/process/TEST_COST_EARNED/" && seen ctx -q "tests/soak/"; then
  echo "  ok      the Read of the roster names the doctrine and the exits, and no deleted command (feature 449 T225)"; PASS=$((PASS+1))
else echo "  FAIL    the roster's Read-time context is missing the doctrine or the command: $ctx"; FAIL=$((FAIL+1)); fi

echo
# GUARD_EDIT_OK: 2026-09-26 - the Read reminder was RECORDED on every Read, guard file or not (4,662 of 4,681 entries
# in two weeks were ordinary files that got no reminder). It records only when it said something.
echo "7. A READ IS RECORDED ONLY WHEN IT WAS REMINDED"
# Asserts GUARD_EDIT_STATES_REASON.told_on_read.
rm -rf "$GUARD_LOG_ROOT"/*
ev "$ROOT/map-data/settlement/hamletgen.py" "" "Read"; ctx=$("$HOOK" pretool <<<"$EV" 2>/dev/null)
n=$(grep -rl read-reminder "$GUARD_LOG_ROOT" 2>/dev/null | wc -l)
if [ -z "$ctx" ] && [ "$n" -eq 0 ]; then echo "  ok      an ordinary Read says nothing and records nothing"; PASS=$((PASS+1))
else echo "  FAIL    an ordinary Read said '$ctx' or recorded $n entries"; FAIL=$((FAIL+1)); fi
ev "$ROOT/scripts/hooks/gate-hooks.sh" "" "Read"; "$HOOK" pretool <<<"$EV" >/dev/null 2>&1
n=$(grep -rl read-reminder "$GUARD_LOG_ROOT" 2>/dev/null | wc -l)
if [ "$n" -eq 1 ]; then echo "  ok      a guard file's Read records its reminder"; PASS=$((PASS+1))
else echo "  FAIL    a guard file's Read recorded $n entries, not 1"; FAIL=$((FAIL+1)); fi

echo
echo "8. A GUARD FILE'S REASON OUTSIDE THE FILE: make guard-edit's permit (feature 170 amendment 1)"
# Asserts GUARD_EDIT_STATES_REASON.permit_an_hour.
# Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
scratch FIX; git -C "$FIX" init -q; mkdir -p "$FIX/scripts/hooks"; : >"$FIX/Makefile"; : >"$FIX/scripts/hooks/x-hooks.sh"
# the fixture stands for a project tree: under the temp directory a guard file's name is scratch, held only in one (451 T87)
export CLONE_MAIN="$FIX"
ev2() { local f o n; js "$1"; f=$J; js "$2"; o=$J; js "$3"; n=$J; EV="{\"session_id\":\"g\",\"tool_name\":\"Edit\",\"tool_input\":{\"file_path\":$f,\"old_string\":$o,\"new_string\":$n}}"; }
case8() { # label, expected, file, old_string, new_string [, clock]
  local rc; ev2 "$3" "$4" "$5"; KARO_PERMIT_NOW="${6:-}" "$HOOK" pretool <<<"$EV" >/dev/null 2>"$HOOK_ERR"; rc=$?
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2, rc=$rc)"; sed 's/^/          /' "$HOOK_ERR" | head -3; FAIL=$((FAIL+1)); fi; }
T0=1000000000
KARO_PERMIT_NOW=$T0 "$HOOK" permit grant "$FIX/Makefile" "adding a target for a new operation" >/dev/null
rm -rf "$GUARD_LOG_ROOT"/*
case8 "a live permit: the same edit is accepted" ok "$FIX/Makefile" "a" "b" "$((T0 + 60))"
[ -n "$(grep -rl guard-permit "$GUARD_LOG_ROOT" 2>/dev/null | xargs -r grep -l "adding a target for a new operation")" ] \
  && { echo "  ok      it is recorded as a guard-permit escape with the permit's reason"; PASS=$((PASS+1)); } || { echo "  FAIL    the permit's escape was not recorded with its reason"; FAIL=$((FAIL+1)); }
echo
echo "10. A GUARD FILE A SCRIPT CHANGED IS TOLD AFTER THE COMMAND (S1399): its path is built where no reading of the command follows it"
# Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
scratch SCR
bash_ev() { local d c; js "$FIX"; d=$J; js "$2"; c=$J; EV="{\"session_id\":\"g\",\"tool_name\":\"Bash\",\"tool_use_id\":\"$1\",\"cwd\":$d,\"tool_input\":{\"command\":$c}}"; }
# scripted <expected> <id> <command>: the call judged, run and judged again. No pause after the first: the guard takes a file put in place in the
# same tick of the clock as its mark for the command's own, and its own asks of git keep the files of the case before out of that tick
scripted() { local rc; bash_ev "$2" "$3"; "$HOOK" PreToolUse <<<"$EV" >/dev/null 2>&1; (cd "$FIX" && bash -c "$3")
  "$HOOK" PostToolUse <<<"$EV" >/dev/null 2>"$HOOK_ERR"; rc=$?
  if { [ "$1" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$1" = blocked ] && [ "$rc" -eq 2 ]; }; then echo "  ok      $1: $3"; PASS=$((PASS+1))
  else echo "  FAIL    expected $1 for $3 (rc=$rc)"; FAIL=$((FAIL+1)); fi; }
printf 'H=scripts/hooks/\necho "$1" >>"${H}y-hooks.sh"\n' >"$SCR/edit.sh"
scripted blocked toolu_gf1 "bash $SCR/edit.sh a"
grep -q 'scripts/hooks/y-hooks.sh' "$HOOK_ERR" && { echo "  ok      the message names the file"; PASS=$((PASS+1)); } || { echo "  FAIL    the message names no file"; FAIL=$((FAIL+1)); }
scripted ok toolu_gf2 "bash $SCR/edit.sh b  # GUARD_EDIT_OK: the fixture gains a line"
printf 'H=scripts/hooks/\nfor n in 1 2 3 4 5 6 7 8 9 10 11 12; do echo x >>"${H}z$n-hooks.sh"; done\n' >"$SCR/many.sh"
scripted blocked toolu_gf4 "bash $SCR/many.sh"
grep -q '^    git -C .* status --short' "$HOOK_ERR" && { echo "  ok      past five files the message says how to list the rest"; PASS=$((PASS+1)); } || { echo "  FAIL    the rest of the files cannot be found"; FAIL=$((FAIL+1)); }
# S1918: a sweep whose files a search lists names no guard file
scripted blocked toolu_gf5 'F=$(grep -rl "^a$" scripts); sed -i "s/^a$/c/" $F'
scripted ok toolu_gf6 'echo a >notes.md; F=$(grep -l "^a$" notes.md); sed -i "s/^a$/c/" $F'
scripted ok toolu_gf3 "bash -c 'echo x >notes.md'"
rm -rf "$FIX" "$SCR"
unset CLONE_MAIN

echo "passed $PASS, failed $FAIL"
[ "$FAIL" -eq 0 ]
