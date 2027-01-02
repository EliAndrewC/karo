#!/usr/bin/env bash
# test-clone-sync-hooks.sh - exercise the pretool guards in clone-sync-hooks.sh and the
# gm-assistant refusal in sync-with-main.sh. These hooks govern EVERY session (all sessions run
# main's copy of clone-sync-hooks.sh via the absolute path in .claude/settings.json), so a bug
# here can block all editing - this suite is the regression guard. Run it from anywhere:
#   tests/hooks/test-clone-sync-hooks.sh
# It builds throwaway git repos, fake session-json files, and real/killed processes for liveness,
# drives the hooks through the CLONE_MAIN / CLONE_SESSIONS_DIR test seams, and asserts exit codes.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/main-session.sh"  # what the session above exported, cleared (S2850)

HERE=$(cd "$(dirname "$0")" && pwd)
source "$HERE/fresh-gate.sh"; name_fresh_gate "the guard log's session name"  # this tree's own gate, never an old one (S1933)
source "$HERE/uncited-scripts.sh"  # uncited_scripts <dest>: scripts/ copied into a fixture with no process decision cited (S1933)
HOOK=$HERE/clone-sync-hooks.sh
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # guard_named
SYNC=$HERE/../../scripts/sync-with-main.sh
# GUARD_EDIT_OK: feature 168 - clone-sync-hooks.sh now RECORDS its five refusals, so this suite
# writes into a throwaway log rather than the session's real one; otherwise `make audit`'s census
# counts fixture firings as things that happened to a session.
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch GUARD_LOG_ROOT; export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
trap 'rm -rf "$GUARD_LOG_ROOT"' EXIT
scratch TMP
# NB: cleanup is done EXPLICITLY at the end, NOT via a `trap ... EXIT` - an EXIT trap also fires in
# the forked subshells that `&` background jobs and pipelines create, which would rm the fixtures
# mid-run (it did: standalone passed, `... | tail` wiped $TMP). A leaked /tmp dir on early abort is
# harmless.

FAILED=0
check() { # check <label> <expected-rc> <actual-rc>
  if [ "$2" = "$3" ]; then
    printf 'ok    %s (rc=%s)\n' "$1" "$3"
  else
    printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"
    FAILED=1
  fi
}
# AN `exec -a make` FIXTURE IS WAITED FOR, TO A DEADLINE, NEVER SLEPT ON (451 T115): before its exec the process is a copy of this
# suite, which the hook's live-make test and the gate lock's test both read as no make; a fixed 0.3 s went red on a slowed exec.
# The deadline, WAIT_TRIES of 0.1 s (30 s), is a GUESS only a red run pays: the exec measured a median of 0.008 s and at most
# 0.071 s at a load of 16-17 (451 T111). argv_make <pid>: until the process's argv0 reads make; the check after it is unchanged.
WAIT_TRIES=300
argv_make() { local a0; for _ in $(seq "$WAIT_TRIES"); do a0=; IFS= read -r -d '' a0 2>/dev/null < "/proc/$1/cmdline"; [ "$a0" = make ] && return 0; sleep 0.1; done; return 1; }

# ---- fixtures ---------------------------------------------------------------------------------
# EVERY WORLD IS THE `.worktrees/` LAYOUT (S1511): a main checkout, its trees worktrees under `.worktrees/`, and the pool's registry naming the
# coordinator's, which is what the guard routes by. What it still answers for a session clone is held by `clone_sync_hooks/tests/clones.rs`
# and `parked.rs`, and goes with that code (S1512).
# layout <checkout>: the checkout, one commit on `main` that `develop` stands at too, its coordinator's tree at that commit; its sync script
# fast-forwards the tree to develop, tracked so that the tree stays clean
commit_as() { git -c user.email=t@t -c user.name=t "$@"; }
layout() {
  git init -q -b main "$1"; echo a > "$1/f"; printf '.worktrees/\n.tooling/\n' > "$1/.gitignore"
  mkdir -p "$1/scripts" "$1/.tooling/session-claims"
  printf '#!/bin/sh\ngit %s refs/heads/develop\n' "${2:-merge -q --ff-only}" > "$1/scripts/sync-with-main.sh"; chmod +x "$1/scripts/sync-with-main.sh"
  git -C "$1" add -A; commit_as -C "$1" commit -qm a; git -C "$1" branch develop
  git -C "$1" worktree add -q --detach "$1/.worktrees/coordinator"
  printf '{"trees": [{"tree": "%s/.worktrees/coordinator", "feature": "", "tasks": ["coordinator"], "since": "t"}]}\n' "$1" > "$1/.git/builder-pool.json"
}
# promoted <checkout> <text>: develop one commit past where it stood, `f` holding the text, as a promotion moves it; no tree is touched
promoted() {
  git -C "$1" worktree add -q --detach "$1/.worktrees/land" develop; echo "$2" > "$1/.worktrees/land/f"
  commit_as -C "$1/.worktrees/land" commit -qam "$2"; git -C "$1" update-ref refs/heads/develop "$(git -C "$1/.worktrees/land" rev-parse HEAD)"
  git -C "$1" worktree remove --force "$1/.worktrees/land"
}
FMAIN=$TMP/main; layout "$FMAIN"; COORD=$FMAIN/.worktrees/coordinator
MAPDIR=$FMAIN/.tooling/session-claims
SESS=$TMP/sessions; mkdir -p "$SESS"

# session-json fixtures: <pid>.json carries {id, name}
sess() { printf '{"id":"%s","name":"%s"}' "$2" "$3" > "$SESS/$1.json"; }
sess 1001 sid-me miscellaneous

# a LIVE process whose /proc cmdline names claude (via exec -a), and a DEAD one
# GUARD_EDIT_OK: feature 172 - THE FIXTURE'S "LIVE" PROCESS MUST OUTLIVE THE SUITE, and 300 s did not.
# On 2026-08-30 a `hooks-test` run took 304 s under load; this process exited at 300, so by the time
# the claim-backstop case ran the "live" session was genuinely dead, the guard correctly ALLOWED the
# edit, and the case reported a failure that was really a stopwatch. One run in dozens, and only ever
# under load - which is exactly when a session is least able to tell a flake from a regression.
# An hour is comfortably longer than any suite (the slowest recorded run of the whole set is 304 s)
# and short enough that a suite killed HARD, where the trap below never runs, leaves nothing
# lingering for a day.
bash -c 'exec -a claude-fake-live sleep 3600' & LIVE_PID=$!
sess "$LIVE_PID" sid-live-other "Karo (city)"
bash -c 'exec -a claude-fake-dead sleep 300' & DEAD_PID=$!
sess "$DEAD_PID" sid-dead-other "Karo (hamlet)"
# GUARD_EDIT_OK: feature 449 - KILL, never TERM: a TERM landing before `bash -c` reaches its exec is deferred and then dropped by the exec, so
# `sleep 300` ran its full 300 s under this `wait` (hooks-test recorded the suite at 306 s, one run in several; alone it takes 6 s).
kill -9 "$DEAD_PID" 2>/dev/null; wait "$DEAD_PID" 2>/dev/null || true

edit() { # edit <sid> <tree> [file] ; the checkout is the tree's own; sets OUT/RC
  OUT=$(printf '{"session_id":"%s","tool_input":{"file_path":"%s/%s"}}' "$1" "$2" "${3:-a.txt}" \
        | CLONE_MAIN="${2%%/.worktrees/*}" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); RC=$?
}
says() { case $OUT in *"$2"*) echo "ok    $1" ;; *) echo "FAIL  $1: $OUT"; FAILED=1 ;; esac; }

# ---- pretool scenarios ------------------------------------------------------------------------
edit sid-me "$FMAIN" README.md;                check "a path in no session's tree is ignored" 0 "$RC"
edit sid-me "$COORD";                          check "the coordinator's tree, clean, at develop, unclaimed" 0 "$RC"
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T24)
edit sid-ghost "$COORD";                       check "a session of no name -> allowed: the registry routes, never a name" 0 "$RC"
rm -f "$MAPDIR"/sid-*

# ---- the guard log's session name (feature 204) ------------------------------------------------
# the name an entry records is the coordinator's tree, which the registry names, whoever the session is
res() { # res <sid> ; OUT = the session_name guard_log records
  local L; scratch L
  ( export CLONE_MAIN="$FMAIN" CLONE_SESSIONS_DIR="$SESS" GUARD_LOG_DIR="$L"
    INPUT=$(printf '{"session_id":"%s","transcript_path":"%s/none.jsonl","cwd":"%s"}' "$1" "$TMP" "$FMAIN")
    . "$HERE/../../scripts/hooks/lib/guardlog.sh"; guard_log clone-sync-suite blocked resolve )
  OUT=$(sed -n 's/^  "session_name": "\(.*\)",$/\1/p' "$L"/*.json 2>/dev/null); rm -rf "$L"
}
res sid-me;                                    check "resolve: a named session's entry is the coordinator's tree's" coordinator "$OUT"
res sid-nobody;                                check "resolve: so is one of a session nothing names" coordinator "$OUT"

# ---- a live session's claim on the tree --------------------------------------------------------
printf '%s' "$COORD" > "$MAPDIR/sid-live-other"
edit sid-me "$COORD";                          check "claimed by a LIVE other session -> blocked" 2 "$RC"
KARO_DISPATCHER=sid-live-other edit sid-me "$COORD"; check "a page session its LIVE claimant dispatched (KARO_DISPATCHER) -> allowed" 0 "$RC"
KARO_DISPATCHER=sid-someone-else edit sid-me "$COORD"; check "a dispatcher that is NOT the live claimant -> still blocked" 2 "$RC"
# feature 451 T62: a background job runs as `claude bg-spare`, naming no parent; the session it was parked from names its jobId as parkedJobId
printf '{"id":"sid-live-other","name":"Karo (city)","parkedJobId":"job-me"}' > "$SESS/$LIVE_PID.json"
printf '{"id":"sid-me","name":"miscellaneous","kind":"bg","jobId":"job-me"}' > "$SESS/1001.json"
edit sid-me "$COORD";                          check "a background job its LIVE claimant parked (parkedJobId) -> allowed" 0 "$RC"
printf '{"id":"sid-me","name":"miscellaneous","kind":"bg","jobId":"job-other"}' > "$SESS/1001.json"
edit sid-me "$COORD";                          check "a background job the live claimant did NOT park -> still blocked" 2 "$RC"
sess "$LIVE_PID" sid-live-other "Karo (city)"; sess 1001 sid-me miscellaneous
rm -f "$MAPDIR"/sid-*
printf '%s' "$COORD" > "$MAPDIR/sid-dead-other"
edit sid-me "$COORD";                          check "claimed by a DEAD other session -> allowed" 0 "$RC"
rm -f "$MAPDIR"/sid-*

# ---- the stale base: a clean tree that lacks develop's tip ---------------------------------------
promoted "$FMAIN" b
echo dirt > "$COORD/dirt"; BEFORE=$(git -C "$COORD" rev-parse HEAD)
edit sid-me "$COORD";                          check "a DIRTY tree behind develop -> sacred, allowed" 0 "$RC"
[ "$(git -C "$COORD" rev-parse HEAD)" = "$BEFORE" ] && echo "ok    ...and nothing merged" || { echo "FAIL  develop was merged under uncommitted work"; FAILED=1; }
rm -f "$COORD/dirt"
# feature 385 T30 (the round arbiter on red-gate@2026-10-18T12:36:36Z): a clean tree whose gate runs falls behind mid-turn, and the next
# tool call must neither merge under the gate nor refuse the call
(cd "$COORD" && exec -a make sleep 120) & GATEPID=$!
argv_make "$GATEPID"
edit sid-me "$COORD"
kill "$GATEPID" 2>/dev/null; wait "$GATEPID" 2>/dev/null
check "a clean tree behind develop with a live make -> nothing merged, nothing refused (385 T30)" 0 "$RC"
[ "$(git -C "$COORD" rev-parse HEAD)" = "$BEFORE" ] && [ -z "$(git -C "$COORD" status --porcelain)" ] && echo "ok    ...HEAD and the working tree unchanged under the run" || { echo "FAIL  develop was merged under a running make"; FAILED=1; }
says "...and the session is told the merge waits" "a make runs in it"
# feature 212: the guard runs the sync itself on a clean tree that fell behind, and lets the edit proceed, told
edit sid-me "$COORD";                          check "a clean tree behind develop -> synced in, edit allowed (feature 212)" 0 "$RC"
says "...and the session is told develop was merged in" "BEHIND develop, so develop was merged in"
[ "$(git -C "$COORD" rev-parse HEAD)" = "$(git -C "$FMAIN" rev-parse develop)" ] && echo "ok    ...and the tree is at develop's tip" || { echo "FAIL  the tree was not fast-forwarded"; FAILED=1; }
# a tree merely AHEAD (the state after committing your own work) must keep working: an equality test here blocked it, which deadlocked every
# multi-commit work unit (the GM, 2026-07-25)
echo own > "$COORD/own"; git -C "$COORD" add own; commit_as -C "$COORD" commit -qm own
edit sid-me "$COORD";                          check "a clean tree AHEAD of develop -> allowed" 0 "$RC"
# each side holds a commit the other lacks: stale, and a sync that can only fast-forward cannot move it
promoted "$FMAIN" c
edit sid-me "$COORD";                          check "a clean tree diverged from develop -> sync-in block" 2 "$RC"
says "...and the refusal names develop" "but behind develop, a stale base"

# feature 468 T245: a sync-in whose MERGE stops on a conflict is aborted by the hook, the tree left as it was and the files that stopped it
# named (twice on 2026-12-05 the coordinator's tree was left mid-merge for a hand abort)
FCONF=$TMP/main-conflict; layout "$FCONF" "-c user.name=t -c user.email=t@t merge -q"; FCC=$FCONF/.worktrees/coordinator
echo ours > "$FCC/f"; commit_as -C "$FCC" commit -qam ours
promoted "$FCONF" theirs
edit sid-me "$FCC";                            check "a sync-in whose merge conflicts -> refused, the merge aborted (468 T245)" 2 "$RC"
says "...and the refusal names the file and the abort" "stopped on a conflict in f and was aborted"
! git -C "$FCC" rev-parse -q --verify MERGE_HEAD >/dev/null && [ -z "$(git -C "$FCC" status --porcelain)" ] && echo "ok    ...and the tree is left as it was" || { echo "FAIL  the tree was left mid-merge"; FAILED=1; }

# ---- sync-with-main.sh refuses a tree outside .worktrees/ ---------------------------------------
# refused whole, by the refusal that names where the procedure runs (476 T56)
git clone -q "$FMAIN" "$TMP/elsewhere"
OUT=$(cd "$TMP/elsewhere" && CLONE_MAIN="$FMAIN" "$SYNC" sync-in 2>&1); RC=$?
check "procedure refuses to run from a clone elsewhere (476 T56)" 1 "$RC"
says "...naming where it runs" "is not a tree under $FMAIN/.worktrees/"

# ---- sync-with-main.sh establishes repo-local git config itself (GUARD_EDIT_OK: new test case) --
# A fresh checkout of main lacks receive.denyCurrentBranch=updateInstead and a fresh clone copies
# no committer identity; both refused the split repository's first push (2026-08-25). The procedure
# now sets them, so a bare fixture must push cleanly and end up configured. The tree is a worktree under main's .worktrees/, sharing main's config,
# and main's origin is itself, so the tree's origin/main is the fixture main's own.
FMAIN5=$TMP/main5
git init -q -b main "$FMAIN5"   # the push-time guards check against origin/main, so the fixture's branch must be main
# the copied scripts and decisions stand on main already, as a real tree's do: pushed as new, each old reference in them was refused as one this
# push wrote (498 FR-007, 496 T29)
uncited_scripts "$FMAIN5" || { echo "FAIL  fixture: the scripts and their baseline rows were not copied"; FAILED=1; }; printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$(cd "$HERE/../.." && pwd)/scripts/gates/karo-gate.sh" > "$FMAIN5/scripts/gates/karo-gate.sh"   # the fixture has no rust/, so the gate is the real one; the push runs review-gate.sh and check-duplicate-defs.py from the tree
( export GIT_AUTHOR_NAME=Eli GIT_AUTHOR_EMAIL=eli@t GIT_COMMITTER_NAME=Eli GIT_COMMITTER_EMAIL=eli@t
  echo m0 > "$FMAIN5/f"; printf '.worktrees/\n' > "$FMAIN5/.gitignore"; git -C "$FMAIN5" add -A; git -C "$FMAIN5" commit -qm m0 )
git -C "$FMAIN5" remote add origin "$FMAIN5"; git -C "$FMAIN5" fetch -q origin
WT5=$FMAIN5/.worktrees/bare; git -C "$FMAIN5" worktree add -q --detach "$WT5"
mkdir -p "$WT5/pool/x" && echo 'def a(): return 1' > "$WT5/pool/x/a.py"   # check-duplicate-defs refuses to scan nothing
( export GIT_AUTHOR_NAME=x GIT_AUTHOR_EMAIL=x@t GIT_COMMITTER_NAME=x GIT_COMMITTER_EMAIL=x@t
  echo c1 > "$WT5/g"; echo "# c1" >> "$WT5/scripts/take-tip.sh"; git -C "$WT5" add g scripts pool; git -C "$WT5" commit -qm c1 )
( cd "$WT5" && scripts/gates/karo-gate.sh stamp --write hooks && scripts/gates/karo-gate.sh stamp --write karo )   # the commit changes scripts/, and a scripts/ change pushes only behind a green hooks-test stamp (GUARD_EDIT_OK: fixture follows the new gate)
[ -z "$(git -C "$FMAIN5" config --get receive.denyCurrentBranch || true)" ] || { echo "FAIL  fixture: main5 already had denyCurrentBranch"; FAILED=1; }
[ -z "$(git -C "$FMAIN5" config --local --get user.email || true)" ] || { echo "FAIL  fixture: main5 already had an identity"; FAILED=1; }
# 494 T93: the push sets no git setting. One that stops for want of them names each and the command that sets them, and the push after it lands
push5() { OUT=$(cd "$WT5" && HOME=$TMP CLONE_MAIN="$FMAIN5" CLONE_GITHUB="$FMAIN5" "$SYNC" push 2>&1); RC=$?; }   # CLONE_GITHUB: the fixture main stands in for GitHub (GUARD_EDIT_OK: feature 130 made origin = GitHub)
push5; check "a push from a bare fixture (no updateInstead, no identity) stops" 1 "$RC"
for key in user.email receive.denyCurrentBranch merge.plan.driver merge.keyed.driver; do
  case $OUT in *"git setting $key is missing on $FMAIN5 - set it: make -C $FMAIN5 git-settings"*) echo "ok    ...naming $key and the command that sets it" ;; *) echo "FAIL  the stopped push did not name $key: $OUT"; FAILED=1 ;; esac
done
[ -z "$(git -C "$FMAIN5" config --get receive.denyCurrentBranch || true)" ] && echo "ok    ...and sets nothing itself" || { echo "FAIL  the push set updateInstead"; FAILED=1; }
OUT=$(cd "$WT5" && HOME=$TMP scripts/container/setup-dev-env.sh --git-config 2>&1); check "the setup's git-config section runs in the fixture" 0 $?
[ "$(git -C "$FMAIN5" config --get receive.denyCurrentBranch)" = updateInstead ] || { echo "FAIL  the setup did not set updateInstead on main: $OUT"; FAILED=1; }
[ "$(git -C "$WT5" config --get user.email)" = eli@t ] || { echo "FAIL  the setup did not set the identity from main's tip author: $OUT"; FAILED=1; }
push5; check "the push after the settings are set succeeds" 0 "$RC"
case $OUT in *"is missing on"*) echo "FAIL  a push that succeeded named a missing setting: $OUT"; FAILED=1 ;; *) echo "ok    ...and names none" ;; esac
[ "$(git -C "$FMAIN5" log -1 --format=%s)" = c1 ] || { echo "FAIL  push-to-checkout did not land on main5: $OUT"; FAILED=1; }

# ---- prompt-mode: the .tooling/feature.json re-track guard -------------------------------------
# The pointer must stay gitignored. The arbiter's and the plan's tools read it and not
# SPECIFY_FEATURE, so a TRACKED copy merges between concurrent sessions and silently sends their
# writes into a PEER's specs/open/features/NNN-*/ (measured on features 115/116, 2026-08-16).
FMAIN4=$TMP/main4; layout "$FMAIN4"; C4=$FMAIN4/.worktrees/coordinator
mkdir -p "$C4/.tooling"
echo '{"feature_directory":"specs/open/features/999-peer"}' > "$C4/.tooling/feature.json"
git -C "$C4" add -f .tooling/feature.json; commit_as -C "$C4" commit -qm "track the pointer"
prompt() { # prompt [<more payload>] ; the coordinator's session, which is the one standing in its tree
  OUT=$(printf '{"session_id":"sid-me","cwd":"%s"%s}' "$C4" "${1:-}" \
        | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1); RC=$?
}
lacks() { case $OUT in *"$2"*) echo "FAIL  $1: $OUT"; FAILED=1 ;; *) echo "ok    $1" ;; esac; }
prompt; check "tracked feature.json -> prompt still exits 0 (warn, never block)" 0 "$RC"
says "tracked feature.json is named in the warning" "feature.json is TRACKED"
says "warning carries the fix command" "git rm --cached"
prompt; lacks "warning is once per session" "feature.json is TRACKED"   # one that repeats every prompt is noise the GM learns to skip
# and it must stay SILENT once the pointer is properly untracked, or it is a permanent false alarm
git -C "$C4" rm -q --cached .tooling/feature.json; commit_as -C "$C4" commit -qm untrack
[ -f "$FMAIN4/.git/karo-said/sid-me.json" ] && echo "ok    the notice is kept in the session's said-once record" || { echo "FAIL  no said-once record of the session"; FAILED=1; }
rm -f "$FMAIN4/.git/karo-said/sid-me.json"
prompt; lacks "silent when the pointer is untracked" "feature.json is TRACKED"

# 494 T93: A PROMPT SYNCS NOTHING, in a clean tree behind develop too: its sync script is not started, HEAD stays, nothing is said (the GM
# 2026-12-19: "can't we just completely get rid of the sync that happens on user prompts now")
printf '#!/usr/bin/env bash\ntouch "%s"\n' "$TMP/prompt-synced" > "$C4/scripts/sync-with-main.sh"; commit_as -C "$C4" commit -qam "a sync that tells"
promoted "$FMAIN4" m1
BEFORE=$(git -C "$C4" rev-parse HEAD)
prompt; check "a prompt in a clean tree behind develop exits 0" 0 "$RC"
check "...says nothing" "" "$OUT"
[ ! -e "$TMP/prompt-synced" ] && [ "$(git -C "$C4" rev-parse HEAD)" = "$BEFORE" ] && echo "ok    ...and starts no sync, HEAD where it was (494 T93)" || { echo "FAIL  the prompt ran the tree's sync script"; FAILED=1; }

# 461 T20 (D9): a line the landing lane owes the coordinator past its read mark is printed on the next prompt, once, and the mark moved, so a killed `make lane-wait` loses nothing and a re-armed one does not print it again
LANE4=$FMAIN4/.git/karo-lane; mkdir -p "$LANE4"
OWED="lane: batch 461-1 landed - 461 T01 (1 change(s), 1 run(s), 4.2 minutes)"
printf '{"event": "owed", "batch": "461-1", "line": "%s"}\n' "$OWED" > "$LANE4/lane.jsonl"
prompt; check "an unread lane line is printed on the prompt (461 T20)" "$OWED" "$OUT"
prompt; lacks "...once: the read mark moved past it" "lane:"
# 461 T152: a standing hold on the lane (make lane-hold) is named in one line at the prompt; 468 T107: once
# until another hold stands; a subagent's prompt, and a lane with no hold, say nothing of it
printf '{"utc": "%s", "reason": "the hand landing of T101", "who": "the tree c"}\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$LANE4/hold.json"
HELD="lane: the lane is HELD (0 min, by the tree c: the hand landing of T101), 0 hand-in(s) waiting under it - no runner starts until: make -C $C4 lane-release"
prompt; check "a standing lane hold is named on the prompt (461 T152)" "$HELD" "$OUT"
prompt; check "...and not again while it is unchanged (468 T107)" "" "$OUT"
prompt ',"agent_id":"a1b2"'; check "...and not on a subagent's prompt" "" "$OUT"
rm "$LANE4/hold.json"
prompt; check "...nor once the hold is released" "" "$OUT"

[ -n "${LIVE_PID:-}" ] && kill "$LIVE_PID" 2>/dev/null; true
rm -rf "$TMP"
echo "-----"
[ "$FAILED" = 0 ] && echo "all clone-sync-hook tests passed" || { echo "SOME TESTS FAILED"; exit 1; }
