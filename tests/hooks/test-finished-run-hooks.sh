#!/usr/bin/env bash
# test-finished-run-hooks.sh - prove a finished run is surfaced once, and never mistaken for a running one.
# (GUARD_EDIT_OK: the companion of a NEW guard, feature 170 - rust/guard/guide/04-writing-a-guard.md.)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # makefile_text, makefile_copy: the Makefile with its pieces (S1813)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/finished-run-hooks.sh"
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T
trap 'endruns "$T/co/.worktrees/b1"; endruns "$T/co/.worktrees/b2"; endruns "$T/co/.worktrees/b12"; rm -rf "$T"' EXIT
# GUARD_EDIT_OK: a per-run token, so the pkill cleanups below never reach another tree's concurrent run of this suite
NEVER="NEVER_APPEARS_${T##*/}"
export GUARD_LOG_DIR="$T/guard-log"

# the develop branch layout's world (476 T66): the checkout N holds the common directory CM, where the run records are; the
# coordinator's tree COORD stands under its .worktrees/, the registry naming it so, and its own git directory holds its mark
N=$T/co; CM=$N/.git; COORD=$N/.worktrees/coordinator
LOG=$CM/karo-records/run-log
git init -q "$N" && git -C "$N" -c user.name=t -c user.email=t@t commit -q --allow-empty -m base
printf '.worktrees/\n' >> "$CM/info/exclude"
tree() { git -C "$N" worktree add -q --detach "$1"; }  # tree <path>: a linked worktree of N, its .git a file
tree "$COORD"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$COORD" > "$CM/builder-pool.json"
gitdir() { git -C "$1" rev-parse --absolute-git-dir; }  # a tree's own git directory
mkdir -p "$LOG"

rec() { # rec <name> <utc> <target> <result> <seconds>
  printf '{"utc":"%s","target":"%s","scope":"reference","seconds":%s,"result":"%s","commit":"abc1234"}' \
    "$2" "$3" "$5" "$4" > "$LOG/$1.json"
  # GUARD_EDIT_OK: 462 T598 - the gate names its run in the tree's git dir (`karo-gate log run`), and the hook reads only that
  printf '%s' "$LOG/$1.json" > "$(gitdir "$COORD")/last-run-record"
}
say() { printf '{"session_id":"t","cwd":"%s"}' "$COORD" | "$HOOK" "$1" 2>&1; }
check() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected %s, got %s)\n' "$1" "$2" "$3"; FAIL=$((FAIL+1)); fi; }
has() { case "$1" in *"$2"*) echo yes ;; *) echo no ;; esac; }
# GUARD_EDIT_OK: 462 T173 - A FIXTURE RUN LIVES UNTIL THE SUITE ENDS IT. Each live run was `sleep 12`, so every check of a section had to
# finish inside 12 s of its start: a Stop call slowed 13 s (a guard rebuild's wait, or load) failed section 6's five refusal cases
# exactly, the run gone before they asked, measured 2026-11-27. RUN_S (600 s, a GUESS no green run waits out) outlives any slow call;
# endruns ends a tree's runs and their children (a killed make leaves its sleep), and the EXIT trap ends what a red run left.
RUN_S=600
endone() { [ -n "$1" ] && pkill -P "$1" 2>/dev/null; [ -n "$1" ] && kill "$1" 2>/dev/null; }
endruns() { local p; for p in $("$HOOK" live "$1" 2>/dev/null | cut -d' ' -f1); do endone "$p"; done; }
# GUARD_EDIT_OK: feature 383 amendment 4 (plan D28) - a fixed settle sleep after starting or stopping a fixture's process
# became a READINESS POLL: the condition the next check needs, asked every 0.05 s. The suite was 39 s of wall for 5 s of work;
# the hook's own intervals are untouched.
# A STATE THAT NEVER COMES IS A FAILURE, NOT A CHECK RUN UNREADY (451 T115): at its 1 s (or 2 s) deadline settle returned 0 and the
# check after it ran anyway, red on a slowed start and green on a waiter that never started. Its deadline is SETTLE_S (30 s, a
# GUESS only a red run pays), one for every call, and at it settle fails, naming the condition.
SETTLE_S=30
settle() { local i; for ((i = 0; i < SETTLE_S * 20; i++)); do eval "$1" && return 0; sleep 0.05; done
  printf 'FAIL  settle: never held in %s s: %s\n' "$SETTLE_S" "$1"; FAIL=$((FAIL+1)); return 1; }

echo "1. nothing to say when there is no run at all"
# Asserts FINISHED_RUN_REPORTED.own_tree_run.
check "no run-log, silent" "" "$(say prompt)"

echo "2. THE REPORTED DEFECT: a run that failed hours ago is surfaced, with its age"
# Asserts FINISHED_RUN_REPORTED.told_once.
rec 20260830T000000 "$(date -u -d '4 hours ago' +%Y-%m-%dT%H:%M:%SZ)" done failed 212
OUT=$(say prompt)
check "a failed run four hours old is surfaced" yes "$(has "$OUT" 'finished-run:')"
check "...and says it is NOT still running" yes "$(has "$OUT" 'NOT still running')"
check "...and names the result" yes "$(has "$OUT" failed)"
check "...and gives the age in hours" yes "$(has "$OUT" '4 h')"

guard_named  # the cases above started the launcher; those below ask the guard alone (535 T10)

echo "3. surfaced ONCE - a session is not nagged about a run it has been told about"
# Asserts FINISHED_RUN_REPORTED.told_once.
check "the same run is not surfaced again" "" "$(say prompt)"
echo "7b. a background make of any target is said once it has ended, and each recorded run since the last report (522 T53)"
# Asserts FINISHED_RUN_REPORTED.told_once.
# GUARD_EDIT_OK: 522 T53 - the cases that render the guard's new lines
LG=$T/bg.log
launch() { # launch <task id> <command>: the PostToolUse of a call the harness sent to the background
  jq -nc --arg cwd "$COORD" --arg id "$1" --arg c "$2" \
    '{session_id: "t", cwd: $cwd, tool_name: "Bash", tool_input: {command: $c}, tool_response: {backgroundTaskId: $id}}' | "$HOOK" PostToolUse 2>&1; }
printf 'make: *** [Makefile:3: static] Error 2\n' > "$LG"
check "a launch says nothing" "" "$(launch b1 "make static > $LG 2>&1")"
OUT=$(say prompt)
check "a run that failed is said with make's own error" yes "$(has "$OUT" 'and it failed: make: *** [Makefile:3: static] Error 2')"
check "...once" "" "$(say prompt)"
check "the report records as finished-not-running" yes "$(has "$(cat "$GUARD_LOG_DIR"/*.json)" finished-not-running)"


# GUARD_EDIT_OK: GM 2026-09-12 - THE SECOND RULE: a run still GOING must not be abandoned. The first rule
# reports a run that finished and was never read; this is its mirror image, and it happened the same
# afternoon - a detached `make done` failed 58 s after the turn ended on "the gate is running" and sat
# unread for 52 minutes. Detection is by CWD out of /proc, never by a process pattern, so nothing here can
# match its own command line.
echo "6. a run STILL GOING holds the turn (GM 2026-09-12)"
# Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
# Asserts LIVE_RUN_NOT_ABANDONED.runs_by_tree.
# Asserts LIVE_RUN_NOT_ABANDONED.once_per_root.
LV=$N/.worktrees/b1; tree "$LV"; LVG=$(gitdir "$LV")  # a pool tree; its told marker in its own git directory
check "a tree with no make running reports nothing live" "" "$("$HOOK" live "$LV")"

cat > "$LV/Makefile" <<MK
done:
	@sleep $RUN_S
MK
( cd "$LV" && make done >/dev/null 2>&1 & ) ; settle 'o=$("$HOOK" live "$LV") && seen o -q done'
check "a live make in the tree is found, with its target" yes "$(has "$("$HOOK" live "$LV")" done)"

lstop() { printf '{"session_id":"t","cwd":"%s"%s}' "$LV" "${1:-}" | "$HOOK" stop >/dev/null 2>"$T/fr.err"; }
lstop; check "stop refuses a turn that would close over a live run" 2 "$?"
check "...and says so" yes "$(has "$(cat "$T/fr.err")" 'IS STILL RUNNING; nothing will wake')"
check "...and what to do about it" yes "$(has "$(cat "$T/fr.err")" 'report what it said')"
lstop; check "ONCE per run, never a loop" 0 "$?"

# NO TOKEN ESCAPE EXISTS, and this is the test that established why: a Stop payload carries no command, so
# there is nowhere to put one. The once-per-run release is the only way through, and it is enough.
rm -f "$LVG/live-run.told"
lstop ',"tool_input":{"command":"true RUN_OK=the GM asked something else"}'
check "a token in a command cannot escape a Stop hook (it never sees one)" 2 "$?"
lstop; check "...and the second attempt closes the turn, which IS the release" 0 "$?"
# Asserts FINISHED_RUN_REPORTED.told_once.
printf '{"utc":"%s","target":"done","seconds":212,"result":"failed"}' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$LOG/20260830T140000.json"
printf '%s' "$LOG/20260830T140000.json" > "$LVG/last-run-record"; rm -f "$LVG/live-run.told"
lstop; check "a refused turn's end says the finished run beside the live one" yes "$(has "$(cat "$T/fr.err")" 'Another run, `make done`, finished ')"
check "...and marks it told" 20260830T140000.json "$(cat "$LVG/finished-run.seen")"
RULES=$(jq -rs 'map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "the refusal is recorded with its own rule" yes "$(has "$RULES" "'blocked', 'run-still-going'")"

endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ]'  # section 6's run ends before the next one starts
echo "6c. a detached run with a WAITER on its log is let through; one on another file is not"
# Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
# Asserts LIVE_RUN_NOT_ABANDONED.watched_passes.
# Asserts LIVE_RUN_NOT_ABANDONED.wait_named.
# Asserts LIVE_RUN_NOT_ABANDONED.pass_silent.
rm -f "$LVG/live-run.told"
( setsid nohup bash -c "cd $LV && exec make done" </dev/null > "$T/run.log" 2>&1 & )
settle 'o=$("$HOOK" live "$LV") && seen o -q done'
check "detached and unwatched: the judge says so, naming the log" yes "$(has "$("$HOOK" judge "$LV")" " unwatched $T/run.log")"
setsid nohup bash -c "until grep -q $NEVER $T/other.log 2>/dev/null; do sleep 3; done" </dev/null >/dev/null 2>&1 &
settle 'pgrep -f "grep -q $NEVER $T/other.log" >/dev/null'
lstop; check "a waiter on a DIFFERENT file does not count: refused" 2 "$?"
check "...and the refusal prescribes a wait on the process, then the run's OWN log" yes "$(has "$(cat "$T/fr.err")" "/dev/null; tail -20 $T/run.log")"
setsid nohup bash -c "until grep -q $NEVER $T/run.log; do sleep 3; done" </dev/null >/dev/null 2>&1 &
settle 'pgrep -f "grep -q $NEVER $T/run.log" >/dev/null'
rm -f "$LVG/live-run.told"
check "the judge sees the run as watched, with its waiter" yes "$(has "$("$HOOK" judge "$LV")" " done watched ")"
OUT=$(printf '{"session_id":"t","cwd":"%s"}' "$LV" | "$HOOK" stop 2>"$T/fr.err"); RC=$?
check "stop lets a watched run through" 0 "$RC"
check "...and says nothing of it (468 T131)" yes "$([ -z "$OUT" ] && echo yes || echo no)"
pkill -f "$NEVER" 2>/dev/null; endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ] && ! pgrep -f "$NEVER" >/dev/null'

# GUARD_EDIT_OK: GM 2026-09-12 - THE THIRD RULE: a waiter spinning on a DEAD PRODUCER. The GM found three in
# their own status line, re-grepping every 15 s for EIGHT HOURS on logs from the OOM-killed runs of that
# morning - the same incident that produced the proof-of-life clause, whose waiters predate it. Two census
# attempts by this session missed them: at any instant the visible process is the loop's own 15 s `sleep`, so
# filtering by process AGE cannot see the loop and filtering by NAME sees only `sleep`.
echo "7. a waiter spinning on a dead producer is reported (GM 2026-09-12)"
# Asserts WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported.
# Asserts WAIT_BOUNDED_BY_PRODUCER.writer_alive.
DEAD=$T/deadlog.txt; echo stub > "$DEAD"; touch -d "2 hours ago" "$DEAD"
check "no waiter, nothing reported" "" "$("$HOOK" stale "$COORD")"
( cd "$COORD" && setsid nohup bash -c "until grep -q $NEVER $DEAD; do sleep 3; done" </dev/null >/dev/null 2>&1 & )
settle 'pgrep -f "grep -q $NEVER $DEAD;" >/dev/null'
check "the spinning waiter is found, with the file it watches" yes "$(has "$("$HOOK" stale "$COORD")" "$DEAD")"
OUT=$(printf '{"session_id":"t","cwd":"%s"}' "$COORD" | "$HOOK" stop 2>&1)
check "...and it is reported at turn end" yes "$(has "$OUT" 'SPINNING ON A DEAD PRODUCER')"
check "...with what to do about it" yes "$(has "$OUT" 'DOES have, then: kill ')"
check "it REPORTS rather than blocks (the loop is harmless; not knowing is not)" 0 "$(printf '{"session_id":"t","cwd":"%s"}' "$COORD" | "$HOOK" stop >/dev/null 2>&1; echo $?)"
# a waiter whose producer is ALIVE must not be reported
LIVEF=$T/livelog.txt; : > "$LIVEF"
( cd "$COORD" && setsid nohup bash -c "exec 9>>$LIVEF; until grep -q $NEVER $LIVEF; do sleep 3; done" </dev/null >/dev/null 2>&1 & )
settle 'pgrep -f "grep -q $NEVER $LIVEF;" >/dev/null'
check "a waiter whose file is still held open is NOT reported" no "$(has "$("$HOOK" stale "$COORD")" "$LIVEF")"
# GUARD_EDIT_OK: scoped to the fixture's tree - unscoped, this cleanup killed EVERY dead-producer waiter on the machine,
# other sessions' included (found 2026-09-26, when the unscoped census here reported a real session's loop).
for p in $("$HOOK" stale "$COORD" | cut -d' ' -f1); do kill -TERM "$p" 2>/dev/null; done
pkill -f "$NEVER" 2>/dev/null
RULES2=$(jq -rs 'map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "the report records with its own rule" yes "$(has "$RULES2" "waiter-on-a-dead-producer")"

echo "9. the targets a Stop is held for are the Makefile's (the verdicts themselves are the guard's Rust tests, 535 T11)"
# Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
LISTED=$(sed -n '/^pub(crate) const VERDICT_RUNS/,/^];/s/^ *"\(.*\)",$/\1/p' "$HERE/../../rust/guard/run_state/src/guards/finished_run_hooks/runs.rs")
check "the list of held targets is read" yes "$(has "$LISTED" 'rust-test')"
check "...and each is a target of the Makefile, so none falls off it renamed" "" "$(for t in $LISTED; do grep -q "^$t:" <(makefile_text "$HERE/../..") || echo "$t"; done)"
endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ]'
echo "-----"
printf 'test-finished-run-hooks: passed %s, failed %s\n' "$PASS" "$FAIL"
[ "$FAIL" = 0 ] || exit 1
