# sync-with-main-cases.land.sh - the push's cases of test-sync-with-main.sh (its fixture, helpers and runner are there): the routes, a
# feature in progress, the gates at the push, the landing cohort, the backup branch. Sourced, never run. One case: SYNC_CASES="case_05".

case_05() {
echo "4. DIRECT route: a docs-only delta pushes straight to GitHub main, no build, mirror follows; an open task nobody has started holds nothing"
D=$(topology d)
( cd "$D/main/.worktrees/c" && feature_140 '- [ ] T01 open\n' && echo docs > note.md && git add -A && git commit -qm docs )
# GUARD_EDIT_OK: S2936 - the landing mark is the map project's program's to end: a clean push asks the project's own, once, after it has landed
# the fixture's launcher logs each start and names a program that logs each ask (535 T18)
mkdir "$D/named"; real=$(sed -n 's,^exec "\(.*\)" "$@"$,\1,p' "$D/main/.worktrees/c/scripts/gates/karo-gate.sh")
printf '#!/bin/sh\necho "$*" >> "%s/owed"; exec "%s" "$@"\n' "$D" "$real" > "$D/named/karo-gate"; chmod +x "$D/named/karo-gate"
printf '#!/bin/sh\necho "$*" >> "%s/starts"\n[ -z "${KARO_GATE_NAME_TO:-}" ] || printf "%%s\\n" "%s/named/karo-gate" "%s" "" "" > "$KARO_GATE_NAME_TO"; unset KARO_GATE_NAME_TO\nexec "%s/named/karo-gate" "$@"\n' "$D" "$D" "$D/main/.worktrees/c" "$D" > "$D/main/.worktrees/c/scripts/gates/karo-gate.sh"
( cd "$D/main/.worktrees/c" && git commit -qam "asks logged" ); stamp_hooks "$D"; rm -f "$D/starts" "$D/owed"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "direct push" 0 $?
case "$(tail -1 "$D/owed" 2>/dev/null)" in *"--landing-mark off") yes_ ;; *) no_ "a clean push did not end the landing's mark: $(cat "$D/owed" 2>/dev/null)" ;; esac
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
# Would catch a question of the push that starts the launcher again.
[ "$(grep -vc '^push-checks' "$D/starts")" = 1 ] && yes_ || no_ "the push's own asks started its launcher more than once: $(cat "$D/starts")"
[ "$(rref "$D" main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "GitHub main did not receive the direct push"
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(rref "$D" main)" ] && yes_ || no_ "mirror did not follow"
# the tree is a worktree, its .git a file: the stamp once failed the step after the push there
[ -f "$(gitdir "$D/main/.worktrees/c")/sync-with-main.stamp" ] && yes_ || no_ "no stamp in the worktree's git dir: $OUT"
expect_out "route DIRECT"
}

case_11() {
echo "7d. A FEATURE IN PROGRESS LANDS NOTHING (feature 133): the task being worked and an unrelated file are refused, naming both, before any slow check"
# which started task holds what (its edits, a landing's ticks and rulings, a standalone task's) is `holding`'s, tested on it in Rust
D=$(topology fp)
( cd "$D/main/.worktrees/c" && feature_140 '- [ ] T01 open\n' && echo docs > note.md && git add -A && git commit -qm "the task's work" ); start "$D"
OUT=$(CI_ROUTE=GATED CI_MERGE="touch $D/merged" syncmain "$D" push); check "IT FIRES: the task being worked + an unrelated file -> refused" 1 $?
expect_out "IN PROGRESS"
expect_out "note.md"
expect_out "holds: T01 [touches: none] open"
expect_out "make builder-done F=140 T=T01"
case "$OUT" in *"conflict-markers:"*) no_ "the holding rule ran after karo-gate push-checks (405 T34: cheap questions first)" ;; *) yes_ ;; esac
[ ! -e "$D/merged" ] && [ "$(rref "$D" main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "a feature in progress landed, or its gated route was asked"
}

case_11d() {
echo "7d (cont). the spec directory alone, the pointer, the plan gate, and a status line that closes the feature"
# Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
D=$(topology fq)
( cd "$D/main/.worktrees/c" && feature_140 '- [ ] T01 open\n' && git add -A && git commit -qm "the claim" ); start "$D"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "the spec directory ALONE (the number claim) is allowed" 0 $?
expect_out "the claim), allowed"
# the one push of the suite past a started task whose feature is neither in the delta nor named by the pointer: a push that asked every open feature would be refused here
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: a docs push, a started task's feature outside the delta and no pointer -> lands" 0 $?
( cd "$D/main/.worktrees/c" && mkdir -p .tooling && echo '{"feature_directory": "specs/open/features/140-x"}' > .tooling/feature.json && echo more > note.md && git add -A && git commit -qm docs2 )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the pointer names a feature with a started task -> refused even for docs" 1 $?
expect_out "IN PROGRESS"
# the review-tier line: for a tool built before 534 T02, which promotion runs the suites on: without it such a tool reads develop-to-main and asks no review (534 T05 takes it out)
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n' > specs/open/features/140-x/tasks.md && task_files_only specs/open/features/140-x && printf '# report\n' > specs/open/features/140-x/report.md \
  && printf '[review-tier]\nstate = "builder"\n' > .settings/switches.toml && git add -A && git commit -qm done )
# GUARD_EDIT_OK: feature 243 - the plan gate is WIRED into the push: refused without the record before it lands with one
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: ticked tasks with no plan review -> refused (feature 243)" 1 $?
expect_out "PLAN GATE"
# feature 330 (FR-002): ONE state rule with `make open-features` - a feature its status line closes is not in progress though a started
# box is unticked; the same box under a status that closes nothing is refused
( cd "$D/main/.worktrees/c" && printf -- '- [x] T01 done\n- [ ] T02 the report [lands-open]\n' > specs/open/features/140-x/tasks.md && task_files_only specs/open/features/140-x \
  && printf -- '# Feature Specification: x\n\n**Status**: Done (2026-10-08): landed in abc1234; only the report was left unticked\n\n## Review history\n- spec-fidelity round 1: FAITHFUL\n' > specs/open/features/140-x/spec.md \
  && printf '# plan\n' > specs/open/features/140-x/plan.md && reviewed specs/open/features/140-x && settled && git add -A && git commit -qm "closed by its status line, the plan reviewed" ); start "$D" T02
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "STAYS QUIET: the plan reviewed, an open box under a closing status line (Done) -> lands" 0 $?
( cd "$D/main/.worktrees/c" && reopened && printf -- '# Feature Specification: x\n\n**Status**: Implemented, mostly\n' > specs/open/features/140-x/spec.md && echo again > note.md && git add -A && git commit -qm "not closed" )
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: the same open box under a status that closes nothing -> refused" 1 $?
expect_out "IN PROGRESS"
}

case_27() {
echo "W2. THE PROJECT'S OWN GATES (S2936): each it holds in scripts/gates/ is asked, the cohort's on the GATED route alone; a refusal stops the push, as a route nobody could decide does"
# Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
# Asserts PAID_CI_RUN_CONDITIONS.undecided_refused.
# Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
D=$(topology lc)
# a real-shaped tree (a Makefile: the seams are off), whose gated-check would pass and whose route is what `.route` says
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@cat %s/route\ngated-check:\n\t@true\nwork-budget-review:\n\t@echo budget >> %s/asked\n' "$D" "$D" > Makefile \
  && for g in entry-gate claims-gate cohort-gate; do printf '#!/bin/sh\necho %s >> %s/asked\n[ %s != cohort-gate ] || { echo "make cohort-landing"; exit 1; }\n' "$g" "$D" "$g" > "scripts/gates/$g.sh"; chmod +x "scripts/gates/$g.sh"; done \
  && echo 'def a(): return 7' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"
# an unknown word is not a free push, and the seam that would say DIRECT is ignored in a real-shaped tree (feature 132)
echo GATED-LOCAL > "$D/route"
OUT=$(CI_ROUTE=DIRECT CI_MERGE=true syncmain "$D" push); check "an unknown route refuses the push, CI_ROUTE=DIRECT or not" 1 $?
expect_out "could not decide the route"; expect_out "said 'GATED-LOCAL'"
[ ! -e "$D/asked" ] && [ "$(rref "$D" main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "a push with no route landed or asked a gate"
echo GATED > "$D/route"
OUT=$(syncmain "$D" push); check "IT FIRES: a gate of the project's refuses -> the gated push is refused" 1 $?
expect_out "make cohort-landing"
expect_out "refused by cohort-gate"
[ "$(sort "$D/asked" | paste -sd ' ')" = "claims-gate cohort-gate entry-gate" ] && yes_ || no_ "the project's gates were not each asked once: $(cat "$D/asked")"
[ "$(rref "$D" main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "a push that a project's gate refused landed"
echo DIRECT > "$D/route"; rm -f "$D/asked"
OUT=$(syncmain "$D" push); check "on the DIRECT route the cohort is not asked -> lands" 0 $?
[ "$(sort "$D/asked" | paste -sd ' ')" = "budget claims-gate entry-gate" ] && yes_ || no_ "the DIRECT route asked: $(cat "$D/asked")"
}

case_27b() {
echo "W3. A PROJECT WITH NO GATES, BUDGET OR PICTURES OF ITS OWN (S2936): its GATED push lands nothing while the conditions refuse and lands once they hold; its render says there is nothing to draw"
# Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
# Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
D=$(topology lr)
( cd "$D/main/.worktrees/c" && printf 'ci-status:\n\t@echo GATED\ngated-check:\n\t@test -e %s/holds\n' "$D" > Makefile \
  && echo 'def a(): return 7' > pool/x/a.py && git add -A && git commit -qm engine ); stamp_hooks "$D"
gh_before=$(rref "$D" main)
OUT=$(syncmain "$D" push); check "gated route refused by its conditions -> push fails" 1 $?
expect_out "route GATED"; expect_out "nothing landed"
[ "$(rref "$D" main)" = "$gh_before" ] && yes_ || no_ "something landed on GitHub main"
: > "$D/holds"
OUT=$(syncmain "$D" push); check "STAYS QUIET: the gated push lands when its conditions hold" 0 $?
[ "$(rref "$D" main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "clone and GitHub main differ after the gated landing"
[ "$(git -C "$D/main" rev-parse HEAD)" = "$(rref "$D" main)" ] && yes_ || no_ "mirror did not follow the gated landing"
# 449 T218: a sync-in once filled a tree's roll cache from a sibling's; a tree's own is left as it is
mkdir -p "$D/main/.worktrees/c/.gencache" && echo MINE > "$D/main/.worktrees/c/.gencache/mine.txt"
OUT=$(syncmain "$D" sync-in); check "a sync-in" 0 $?
[ "$(cd "$D/main/.worktrees/c/.gencache" && find . -type f && cat mine.txt)" = $'./mine.txt\nMINE' ] && yes_ || no_ "sync-in changed the tree's own roll cache"
case "$OUT" in *"failed in the clone"*|*"was read from"*) no_ "a sync-in asked for an index the project has none of: $OUT" ;; *) yes_ ;; esac
OUT=$(syncmain "$D" render-sync); check "render-sync exits 0" 0 $?
expect_out "has no target render-sync - nothing to draw"
}

case_18() {
echo "11b. SYNC_BACKUP=off (land-tooling's worktree) backs nothing up, even on a refused stop"
# Asserts UNLANDED_WORK_BACKED_UP.off_in_tool_trees.
D=$(topology bkoff)
unlanded "$D"
OUT=$(SYNC_BACKUP=off syncmain "$D" done); check "a refused done keeps its exit code with the backup off" 1 $?
[ -z "$(git -C "$D/github.git" for-each-ref --format='%(refname)' refs/heads/backup/)" ] && yes_ || no_ "a backup branch was pushed with SYNC_BACKUP=off"
}

case_19() {
echo "11. a REFUSED stop backs the clone's HEAD up to backup/<clone-name>, and nothing else (feature 321, SC-001, SC-002)"
# Asserts UNLANDED_WORK_BACKED_UP.backed_up_at_stop.
# Asserts UNLANDED_WORK_BACKED_UP.remote_branch_only.
D=$(topology bk)
git -C "$D/github.git" config core.logAllRefUpdates always
unlanded "$D"
OUT=$(syncmain "$D" done); check "a refused done keeps its exit code" 1 $?
expect_out "uncommitted changes - commit first"; expect_out "backed up HEAD"
[ "$(rref "$D" backup/c)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "backup/c is not the clone's HEAD"
[ "$(git -C "$D/main/.worktrees/c" for-each-ref --format='%(refname)' refs/heads)" = "refs/heads/main" ] && yes_ || no_ "the clone has a local branch beside main"
[ "$(git -C "$D/github.git" for-each-ref --format='%(refname)' | tr '\n' ' ')" = "refs/heads/backup/c refs/heads/main " ] && yes_ || no_ "the remote carries refs beyond main and backup/c: $(git -C "$D/github.git" for-each-ref --format='%(refname)')"
OUT=$(syncmain "$D" done); check "a second refused done, nothing new" 1 $?
case "$OUT" in *"backed up HEAD"*) no_ "a second stop with nothing new pushed again" ;; *) yes_ ;; esac
[ "$(git -C "$D/github.git" reflog show refs/heads/backup/c | wc -l)" = 1 ] && yes_ || no_ "the backup ref moved more than once"
bk_before=$(rref "$D" backup/c)
( cd "$D/seed" && echo more > g && git add -A && git commit -qm upstream && git push -q "$D/github.git" HEAD:main )
( cd "$D/main/.worktrees/c" && echo again > note2.md && git add note2.md && git commit -qm "more work" )
OUT=$(syncmain "$D" sync-in); check "sync-in after more work" 0 $?
[ "$(rref "$D" backup/c)" = "$bk_before" ] && yes_ || no_ "sync-in moved the backup"
OUT=$(syncmain "$D" push); check "push (the stop without the render) is refused too" 1 $?
[ "$(rref "$D" backup/c)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "push did not back up the new HEAD"
}

case_20() {
echo "12. a DIVERGED backup is never forced; the message says HEAD is NOT backed up and prints the GM's merge (SC-003)"
# Asserts UNLANDED_WORK_BACKED_UP.fast_forward_only.
D=$(topology bd)
( cd "$D/seed" && echo old > lost && git add -A && git commit -qm "a dead clone's work" && git push -q "$D/github.git" HEAD:refs/heads/backup/c )
old=$(rref "$D" backup/c)
unlanded "$D"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a refused done with a diverged backup" 1 $?
expect_out "uncommitted changes - commit first"; expect_out "HEAD is NOT backed up"; expect_out "merges that backup's commits into this clone's HEAD, so they land on main"
[ "$(rref "$D" backup/c)" = "$old" ] && yes_ || no_ "the diverged backup was overwritten"
FIX=$(printf '%s\n' "$OUT" | grep '^  git -C .* fetch origin refs/heads/backup/c && ' || true)
[ -n "$FIX" ] && yes_ || no_ "no resolving command printed"
case "$FIX" in *--force*|*" +"*|*--delete*|*" :refs"*) no_ "the command forces or deletes: $FIX" ;; *merge*push\ origin\ HEAD:refs/heads/backup/c) yes_ ;; *) no_ "the command is not fetch, merge, push: $FIX" ;; esac
head=$(git -C "$D/main/.worktrees/c" rev-parse HEAD)
( export CLONE_GITHUB=; eval "$FIX" ) >/dev/null 2>&1 && yes_ || no_ "the printed command failed"
new=$(rref "$D" backup/c)
git -C "$D/github.git" merge-base --is-ancestor "$old" "$new" && git -C "$D/github.git" merge-base --is-ancestor "$head" "$new" && yes_ || no_ "the resolved backup does not hold both the old tip and HEAD"
}

case_21() {
echo "13. a remote that refuses or cannot be reached changes nothing about the stop (SC-004)"
# Asserts UNLANDED_WORK_BACKED_UP.failure_is_one_line.
D=$(topology bu)
printf '#!/bin/sh\nwhile read o n r; do case "$r" in refs/heads/backup/*) echo "backups refused here"; exit 1 ;; esac; done\n' > "$D/github.git/hooks/pre-receive"; chmod +x "$D/github.git/hooks/pre-receive"
unlanded "$D"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a refused done whose backup push is rejected" 1 $?
expect_out "uncommitted changes - commit first"; expect_out "backup NOT pushed to backup/c: "; expect_out "backups refused here"
[ "$(printf '%s\n' "$OUT" | grep -c 'backup NOT')" = 1 ] && yes_ || no_ "the failure is not one line"
mv "$D/github.git" "$D/github.gone"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "an unreachable remote: the stop fails as it would anyway" 1 $?
mv "$D/github.gone" "$D/github.git"
expect_out "backup NOT checked - cannot reach origin"
[ "$(printf '%s\n' "$OUT" | grep -c 'backup NOT')" = 1 ] && yes_ || no_ "the failure is not one line"
D=$(topology bv)
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs && git push -q origin HEAD:refs/heads/backup/c )
printf '#!/bin/sh\nwhile read o n r; do case "$r" in refs/heads/backup/*) echo "backups refused here"; exit 1 ;; esac; done\n' > "$D/github.git/hooks/pre-receive"; chmod +x "$D/github.git/hooks/pre-receive"
# Asserts SYNC_IN_LOCK_BOUNDED.render_detached.
# Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
# feature 405 T35 (D7): a landing returns once its work is on main; main's renders refresh behind it (T12's push waited 2.5 min)
# the fake render held until a release, as in case 17 (a 30 s sleep before, its 15 s poll outwaited every run)
printf 'render-sync:\n\t@for i in $$(seq 1 400); do [ -f %s ] && break; sleep 0.05; done; git -C %s rev-parse --short HEAD >> %s\n' "$D/release" "$D/main" "$D/rendered" > "$D/main/Makefile"
OUT=$(CI_ROUTE=DIRECT syncmain "$D" done); check "a landing whose backup delete is rejected still lands, main's render in the background" 0 $?
expect_out "backup/c NOT deleted"
# the property is that done RETURNS BEFORE THE RENDER: the render held until the release, so no mark is the proof, however long
# the push took (a 6 s render and a 5 s bound failed under load three times on 2026-10-24; a 30 s render then cost every run)
[ ! -f "$D/rendered" ] && yes_ || no_ "done waited for the render"
expect_out "render-sync started in the background"
[ "$(rref "$D" main)" = "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "the work did not land"
: > "$D/release"
for _ in $(seq 1 300); do grep -q '^ok' "$D/main/.worktrees/.render-sync.status" 2>/dev/null && break; sleep 0.05; done
}

case_22() {
echo "14. landing deletes the clone's backup; the sweep deletes exactly the backups main contains (SC-006)"
# Asserts UNLANDED_WORK_BACKED_UP.deleted_once_on_main.
D=$(topology bl)
( cd "$D/main/.worktrees/c" && echo docs > note.md && git add -A && git commit -qm docs )
OUT=$(CI_ROUTE=DIRECT CI_WORK_BUDGET_REVIEW="echo 'web: 2,000 counted operations, over its accepted 1,500'; false" syncmain "$D" done); check "IT FIRES: a work-budget-review refusal stops the push, and the stop backs up" 1 $?
expect_out "make work-budget-review refused (or failed to run)"; expect_out "over its accepted 1,500"
[ "$(rref "$D" main)" != "$(git -C "$D/main/.worktrees/c" rev-parse HEAD)" ] && yes_ || no_ "the push landed though the work budget refused"
[ -n "$(rref "$D" backup/c)" ] && yes_ || no_ "no backup after the refused stop"
( cd "$D/seed" && git push -q "$D/github.git" HEAD:refs/heads/backup/old HEAD:refs/heads/staging HEAD:refs/heads/develop && echo ahead > ahead && git add -A && git commit -qm ahead && git push -q "$D/github.git" HEAD:refs/heads/backup/ahead )
OUT=$(CI_ROUTE=DIRECT CI_WORK_BUDGET_REVIEW="echo every accepted stage within its figures" syncmain "$D" done); check "STAYS QUIET: the budget held, the stop that lands" 0 $?
expect_out "every accepted stage within its figures"
expect_out "deleted backup/c on GitHub"
[ -z "$(rref "$D" backup/c)" ] && yes_ || no_ "the landed clone's backup is still there"
[ -z "$(rref "$D" backup/old)" ] && yes_ || no_ "the sweep kept a backup main contains"
[ -n "$(rref "$D" backup/ahead)" ] && yes_ || no_ "the sweep deleted a backup ahead of main"
# the sweep reaches backup/ names only: the tools' staging and develop backups (461 T145), main holding both, are left standing
[ -n "$(rref "$D" staging)" ] && [ -n "$(rref "$D" develop)" ] && yes_ || no_ "the sweep deleted origin's staging or develop"
( cd "$D/main/.worktrees/c" && echo more > note.md && git add -A && git commit -qm more && git push -q origin HEAD:refs/heads/backup/c && echo left > unsaved )
OUT=$(syncmain "$D" done); check "a stop with the backup already at HEAD" 1 $?
case "$OUT" in *"backed up HEAD"*) no_ "pushed a backup that was already at HEAD" ;; *) yes_ ;; esac
}

case_25() {
echo "17. a check's pass with no row in the review ledger is refused at the push, with the row to add (feature 371)"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
D=$(topology lo)
( cd "$D/main/.worktrees/c" && mkdir -p .settings .tooling/logs/review-ledger && printf '# ledger\n\n## Review checks, measured (feature 294 on)\n\n| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n' > .tooling/logs/review-ledger/2026-10.md \
  && echo docs > note.md && git add -A && git commit -qm "a ledger" )
printf '%s\n' '{"date": "2026-10-10", "check": "glyph-check", "subject": "copse", "agent": "a1", "wall": "80 s", "tokens": "244k in (199k cached) / 7.8k out"}' > "$(common "$D/main/.worktrees/c")/check-passes.jsonl"
OUT=$(CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a logged pass with no row -> refused" 1 $?
expect_out "| 2026-10-10 | glyph-check | copse | ? |"
# Asserts FEATURE_CLOSES_WITH_REPORT.push_escape.
OUT=$(LEDGER_ROWS_OK="a fixture's escape with its reason" CLOSE_OK="exempt" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "IT FIRES: a CLOSE_OK under the reason floor -> refused, not ignored" 1 $?
expect_out "CLOSE_OK needs a REASON"
OUT=$(LEDGER_ROWS_OK="a fixture's escape with its reason" CLOSE_OK="its report is carried" CI_ROUTE=DIRECT CI_MERGE="false" syncmain "$D" push); check "both escapes with a reason land" 0 $?
}

case_32() {
echo "Z3. the push refuses an unfinished carry-over with the command that finishes it (451 T292)"
# Asserts UNFINISHED_CARRY_LANDS_NOTHING.asked_first.
# red first (2026-11-26): without the check a merge standing with nothing left to stage (MERGE_HEAD, a clean status) was pushed,
# its merge never concluded; a stopped cherry-pick met only "uncommitted changes - commit first", which names no command
D=$(topology uf)
local c=$D/main/.worktrees/c
# on a branch of the tree's own: `main` is the main checkout's, which no other worktree may check out
git -C "$c" checkout -qb work && git -C "$c" checkout -qb side && echo side > "$c/s" && git -C "$c" add -A && git -C "$c" commit -qm side && git -C "$c" checkout -q work
echo ours > "$c/o" && git -C "$c" add -A && git -C "$c" commit -qm ours
git -C "$c" merge -q -s ours --no-commit side
[ -f "$(gitdir "$c")/MERGE_HEAD" ] && [ -z "$(git -C "$c" status --porcelain)" ] && yes_ || no_ "the fixture: a merge standing, the status clean"
OUT=$(syncmain "$D" push); check "a merge in progress is refused" 1 $?
expect_out "unfinished: a merge is in progress in"
expect_out "-c core.editor=true merge --continue"
git -C "$c" -c core.editor=true merge --continue >/dev/null 2>&1
# T270's state: a cherry-pick stopped on a conflict, the code staged
git -C "$c" checkout -qb builder HEAD~1 2>/dev/null && echo theirs > "$c/f" && echo code > "$c/code" && git -C "$c" add -A && git -C "$c" commit -qm builder && git -C "$c" checkout -q work
echo mine > "$c/f" && git -C "$c" commit -qam mine
git -C "$c" cherry-pick builder >/dev/null 2>&1
OUT=$(syncmain "$D" push); check "a stopped cherry-pick is refused" 1 $?
expect_out "unfinished: a cherry-pick is in progress in"
expect_out "resolve 1 unmerged path(s) (f)"
expect_out "-c core.editor=true cherry-pick --continue"
case "$OUT" in *"uncommitted changes - commit first"*) no_ "the refusal with the command comes first" ;; *) yes_ ;; esac
}

case_40() {
echo "40. a backup push the remote never answers is cut at its bound and changes nothing about the stop (463 T069, r111)"
# Asserts UNLANDED_WORK_BACKED_UP.failure_is_one_line.
# check-554 (2026-12-01): this suite hung 77 minutes in a backup push into a local bare repository, blocked in git-receive-pack while the
# container ran out of processes (its pids cgroup at its limit); a push GitHub never answers held a stop the same way. red before the fix:
# the push had no bound, so the stop waited on the hook below until the outer timeout cut it (rc=124)
D=$(topology bx)
# the hook says a line before it hangs: what git printed before the bound cut it is not the reason (check-601: a killed push's own
# 'send-pack: unexpected disconnect' leaked into the line in 2 of 6 runs alone, a race this line makes certain; red before the fix)
printf '#!/bin/sh\nwhile read o n r; do case "$r" in refs/heads/backup/*) echo "hook: holding the push" >&2; sleep 600 ;; esac; done\n' > "$D/github.git/hooks/pre-receive"; chmod +x "$D/github.git/hooks/pre-receive"
unlanded "$D"
s0=$(date +%s)
OUT=$(cd "$D/main/.worktrees/c" && SYNC_BACKUP_SECS=2 CLONE_MAIN="$D/main" CLONE_GITHUB="$D/github.git" GITHUB_TOKEN=unused timeout 60 "$SYNC" done 2>&1); check "a refused done whose backup push never returns ends as it would anyway" 1 $?
[ $(( $(date +%s) - s0 )) -lt 30 ] && yes_ || no_ "the stop waited $(( $(date +%s) - s0 )) s on a backup push bounded at 2 s"
expect_out "backup NOT pushed to backup/c: no answer in 2 s"
[ "$(printf '%s\n' "$OUT" | grep -c 'backup NOT')" = 1 ] && yes_ || no_ "the failure is not one line"
}
