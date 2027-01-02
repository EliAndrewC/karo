#!/usr/bin/env bash
# Tests for the Makefile's two recipes that read the layout resolver (feature 476 T54, step 11 unit R-S1, the twin of 463 T069's S1):
#   guard: refuses a make run in the main checkout - the tree `karo-gate.sh layout main-checkout` names - and nowhere else; the
#   old shape's arms (a tree holding .clones/ is main, a path under .clones/ never is) are gone, and its refusal sends the reader to
#   docs/instructions/main-session.md's 'Worktrees', where that section stands, never 'Session clones'.
#   builder-done: the switch record's home and the coordinator's tree from `layout switch-home` and `layout coordinator`; with no
#   answer it is refused naming the fix, where it once fell back to the common directory's parent (the old shape's switch home).
# And make tiers (495 T35): a read of the knobs is asked unbuilt of the tools' kept build, a set of one as before.
# And make builder-checks: a red of a binary older than its sources stands and builds none (516 T21), and its order (497 T36): the checks
#   that compile nothing first, all of them, and any red there ends it before a build. Which of them a change owes and whose red counts is
#   asked of values (rust/gate/crates/rustc/src/rustc/start/asks/tests.rs, S3748); here one real run stands for each thing the recipe does with
#   the answer, and what its two scripts decide is asked of them, no make started.
# And the arbiter's and the record's recipes (511 T76): each asked of develop's shared tools, but the judges case 10 names.
# And the own build a caller asks for (S1921): handed on by those recipes, which name no kept build then.
# Run: tests/hooks/test-makefile-layout.sh   (exit 0 = all green)
# Reads every file of: Makefile scripts/make/builder-checks.mk scripts/make/builders.mk
#
# The world is the new shape: a main checkout $M (holding a .clones/ directory, as /karo does while its live entries wait for
# their units) and its coordinator's tree $M/.worktrees/coordinator, each with this tree's Makefile and a stub gate launcher
# (scripts/gates/karo-gate.sh) answering `layout <name>` as $T/rc says (0: the new shape's answers; 1: no answer, as with no binary)
# and logging any other call to $T/calls with the launcher's own path and its KARO_GATE_TOOLS and KARO_GATE_STALE_OK. It never answers `layout shape` (exit 2, as
# once 476 T72 drops it): since 476 T96 the guard asks main-checkout alone, red before it, when the guard refused nothing here.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # makefile_text, makefile_copy: the Makefile with its pieces (S1813)
# EACH CASE BUILDS ITS OWN WORLD AND THE CASES RUN IN PARALLEL PARTS (S3678, tests/hooks/parts.sh): one after another they took
# 23.3 s alone against a bar of 10.4 s.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused
SRC="$HERE/../.."
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
source "$HERE/parts.sh"
scratch TOP; trap 'rm -rf "$TOP"' EXIT   # a case takes its own folder under TOP, and names it T
unset GIT_DIR GIT_WORK_TREE KARO_ALLOW_MAIN KARO_GATE_STALE_OK KARO_GATE_TOOLS KARO_GATE_OWN_BUILD SET REASON KARO_LAST_RUN
PATH=$(printf %s "$PATH" | tr : "\n" | grep -v "/scripts/gates/last-run$" | paste -sd:)  # a wrapped call's own make shim answered 16 cases here
export GIT_CONFIG_NOSYSTEM=1
ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          rc=$RC out: $OUT"; FAIL=$((FAIL+1)); fi; }
g() { git -c gc.auto=0 -c maintenance.auto=false -c user.name=t -c user.email=t@example.invalid -c init.defaultBranch=main "$@"; }
# A WORLD IS MADE ONCE AND COPIED TO EACH CASE (S3760): made anew for 21 cases, its git calls and copies were a third of the suite's programs.
# A stub reads its case's folder from WORLD, and starts no program but bash itself.
worlds() {
  T="$TOP/made"; mkdir -p "$T"; main_made; q_made; unset T
}
# the main checkout $M and its coordinator's tree $C, under the case's own $T
main_world() {
export WORLD="$T"; M="$T/karo" C="$T/karo/.worktrees/coordinator"
cp -a "$TOP/made/karo" "$T/"
# a linked tree and its checkout name each other by their whole paths
echo "gitdir: $M/.git/worktrees/coordinator" > "$C/.git"; echo "$C/.git" > "$M/.git/worktrees/coordinator/gitdir"
}
main_made() {
M="$T/karo" C="$T/karo/.worktrees/coordinator"
g init -q "$M"
mkdir -p "$M/scripts/gates" "$M/.settings" "$M/.clones/.tools"
makefile_copy "$SRC" "$M"
cp "$SRC/scripts/gates/last-run.sh" "$M/scripts/gates/"  # a hand-in puts itself under it (500 T89)
cat > "$M/scripts/gates/karo-gate.sh" <<'EOF'
#!/bin/bash
if [ "$1" = layout ]; then
  rc=0; [ ! -e "$WORLD/rc" ] || read -r rc < "$WORLD/rc"; [ "$rc" = 0 ] || exit "$rc"
  case $2 in main-checkout) echo "$WORLD/karo" ;; switch-home | coordinator) echo "${COORDINATOR:-$WORLD/karo/.worktrees/coordinator}" ;; *) exit 2 ;; esac
  exit 0
fi
[ "$1 ${2:-}" = "measure gatecost" ] || case $1 in log | measure) exit 0 ;; esac
echo "$0${KARO_GATE_TOOLS:+ TOOLS=$KARO_GATE_TOOLS} STALE_OK=${KARO_GATE_STALE_OK:-}${KARO_GATE_OWN_BUILD:+ OWN=$KARO_GATE_OWN_BUILD} $*" >> "$WORLD/calls"
EOF
chmod +x "$M/scripts/gates/karo-gate.sh"
printf '.worktrees/\n.clones/\n' > "$M/.git/info/exclude"
g -C "$M" add -A && g -C "$M" commit -qm base
g -C "$M" worktree add -q --detach "$C" && mkdir -p "$C/.settings"
}

run() { local d=$1; shift; OUT=$(cd "$d" && make --no-print-directory "$@" 2>&1); RC=$?; }
answer() { echo "$1" > "$T/rc"; : > "$T/calls"; }

case_guard() {
  local T; scratch -p "$TOP" T
  main_world
echo "case 1: make guard in the main checkout - refused, sent to docs/instructions/main-session.md's 'Worktrees'"
answer 0; run "$M" guard
ok "refused: exit nonzero" '[ "$RC" != 0 ]'
ok "names the main tree" 'case $OUT in *"ran from the MAIN tree ($M)"*) true ;; *) false ;; esac'
ok "sends the reader to docs/instructions/main-session.md, section 'Worktrees'" 'case $OUT in *"docs/instructions/main-session.md, section '"'"'Worktrees'"'"'"*) true ;; *) false ;; esac'
ok "never to 'Session clones' or a .clones/ workspace" 'case $OUT in *"Session clones"* | *".clones/"*) false ;; *) true ;; esac'
ok "names where work runs, a tree under .worktrees/" 'case $OUT in *"/karo/.worktrees/"*) true ;; *) false ;; esac'

echo "case 2: make guard in the coordinator's tree runs, and with KARO_ALLOW_MAIN=1 in the main checkout"
answer 0; run "$C" guard
ok "the coordinator's tree: exit 0" '[ "$RC" = 0 ] && [ -z "$OUT" ]'
OUT=$(cd "$M" && KARO_ALLOW_MAIN=1 make --no-print-directory guard 2>&1); RC=$?
ok "the GM's override: exit 0" '[ "$RC" = 0 ]'

echo "case 3: a .clones/ directory is no mark of main - a tree the resolver does not name runs with one"
answer 0; mkdir -p "$C/.clones"; run "$C" guard; rmdir "$C/.clones"
ok "exit 0" '[ "$RC" = 0 ]'

}
case_hand_in() {
  local T; scratch -p "$TOP" T
  main_world
echo "case 4: make builder-done reads the coordinator from the resolver, and no setting (S2147)"
answer 0; run "$C" builder-done T=T9 F=999 MSG=subject
ok "the coordinator's launcher hands in, on develop's shared tools, STALE_OK (511 T76)" \
   '[ "$(<"$T/calls")" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 land --hand-in T9 999" ]'

}
case_report() {
  local T; scratch -p "$TOP" T
  main_world
export KARO_HAND_IN_HELD=1   # as where the wrapper runs it already: that a hand-in puts itself under it is case 4's
echo "case 4b: REPORT= puts the report in place once the hand-in went through, and says so (S2767)"
# Would catch a report placed over a refused or a trial hand-in, one with no text said to stand, and a hand-in called failed for want of it.
# Asserts BUILDER_REPORT_FIXED_FORMAT.written_with_hand_in.
answer 0; echo "STATE: done" > "$T/text"; R="$T/reports/a.md"
run "$C" builder-done T=T9 F=999 MSG=subject REPORT="$T/text=$R"
ok "placed whole, and told" '[ "$RC" = 0 ] && cmp -s "$T/text" "$R" && case $OUT in *"the report stands whole at $R, 12 bytes"*) true ;; *) false ;; esac'
rm "$R"; run "$C" builder-done T=T9 F=999 ONTO_STAGING=1 REPORT="$T/text=$R"
ok "a trial onto staging places none" '[ "$RC" = 0 ] && [ ! -e "$R" ]'
run "$C" builder-done T=T9 F=999 MSG=subject REPORT="$T/none=$R"
ok "no text: the hand-in stands, and the one step left is told" '[ "$RC" = 0 ] && [ ! -e "$R" ] && case $OUT in *"was not placed, the work is handed in"*) true ;; *) false ;; esac'
sed -i 's/^echo "/[ "$1" != land ] || exit 3\n&/' "$C/scripts/gates/karo-gate.sh"
run "$C" builder-done T=T9 F=999 MSG=subject REPORT="$T/text=$R"
ok "a refused hand-in places none" '[ "$RC" != 0 ] && [ ! -e "$R" ]'
unset KARO_HAND_IN_HELD
}
case_no_resolver() {
  local T; scratch -p "$TOP" T
  main_world
echo "case 5: make builder-done with no resolver answer - refused naming the fix, nothing handed in"
answer 1
run "$C" builder-done T=T9 F=999 MSG=subject
ok "exit nonzero" '[ "$RC" != 0 ]'
ok "no hand-in call (the old fallback took the main checkout for the coordinator and handed in)" '[ ! -s "$T/calls" ]'
ok "names the resolver's question and its fix" \
   'case $OUT in *"layout coordinator"*"scripts/gates/karo-gate.sh layout coordinator"*) true ;; *) false ;; esac'

}
case_project() {
  local T; scratch -p "$TOP" T
  main_world
echo "case: a project with no tools of its own makes every target by the tools at TOOLS_AT (S2834)"
# Would catch a recipe that starts a script of the tree's own, where another project's tree holds none, in each form they had: from the tree's top, after
# a cd there, through $top, by the reasons' own shell, and the hand-in's, by the coordinator's tree.
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
P="$T/project"; mkdir -p "$P/scripts/make"; g init -q "$P"
printf 'TOOLS_AT := %s\nexport KARO_PROJECT_TREE := $(CURDIR)\ninclude $(TOOLS_AT)/Makefile\n' "$M" > "$P/Makefile"
printf 'include $(PROJECT_PARTS)own.mk\n' > "$P/scripts/make/project.mk"; printf 'own-target:\n\t@echo "its own"\n' > "$P/scripts/make/own.mk"
g -C "$P" add -A && g -C "$P" commit -qm base
by_tools() { # <what the tools' launcher is handed first> <make words>...
  local want=$1; shift; answer 0; run "$P" "$@"
  ok "make $1, by the tools' launcher" '[ "$RC" = 0 ] && grep -q "^$M/scripts/gates/karo-gate.sh .*STALE_OK=1\? $want" "$T/calls"'
}
by_tools "switches show" switches
by_tools "gm-review" gm-review
by_tools "check builder-steps $P --daily" builder-steps
COORDINATOR=$P by_tools "land --hand-in T9 999" builder-done T=T9 F=999 MSG=subject
run "$P" own-target
ok "a target of its own, from the file its project.mk names" '[ "$RC" = 0 ] && [ "$OUT" = "its own" ]'
run "$P" pool-index
ok "...and none of this project's own" '[ "$RC" = 2 ] && case $OUT in *"No rule to make target"*) true ;; *) false ;; esac'
cp "$SRC/scripts/gates/any-tree.mk" "$SRC/scripts/gates/any-tree.sh" "$M/scripts/gates/"
mkdir -p "$M/scripts/hooks/lib"; cp "$SRC/scripts/hooks/lib/branches.sh" "$M/scripts/hooks/lib/"
export MAKEFILES="$M/scripts/gates/any-tree.mk"
run "$P" own-target
ok "named to every make, any-tree.mk leaves a tree with a Makefile as it was" '[ "$RC" = 0 ] && [ "$OUT" = "its own" ]'
# Catches a project with no Makefile that finds no target, or in a make its recipe starts, or not its own; and a repository of nobody's list that finds one.
N="$T/shared/bare"; mkdir -p "$T/shared" "$M/.settings/project"; g init -q "$N"; ln -s "$N" "$T/bare"; g -C "$N" commit -q --allow-empty -m base
g -C "$N" worktree add -q --detach "$T/bare-tree"
lists() { printf 'shared = "%s"\n[projects.bare]\npath = "%s"\nfolder = "%s"\n' "$T/shared" "$1" "$2" > "$M/.settings/project/projects.toml"
  g -C "$M" add -A; g -C "$M" commit -qm "list $1 $2"; g -C "$M" update-ref refs/heads/develop HEAD; }
lists "$T/elsewhere" other; run "$N" gm-review
ok "no Makefile, and no listed project: no target" '[ "$RC" = 2 ] && case $OUT in *"No rule to make target"*) true ;; *) false ;; esac'
lists "$T/bare" bare
for P in "$N" "$T/bare" "$T/bare-tree"; do by_tools gm-review gm-review; done
lists "$N" other; by_tools gm-review gm-review
run "$N" -n quick; ok "...and a make that a recipe starts finds them too" '[ "$RC" = 0 ] && case $OUT in *"state write green-local quick"*) true ;; *) false ;; esac'
mkdir -p "$N/scripts/make"; cp "$T/project/scripts/make/"*.mk "$N/scripts/make/"; run "$N" own-target
ok "...and the project's own, from its project.mk" '[ "$RC" = 0 ] && [ "$OUT" = "its own" ]'
unset MAKEFILES; P="$T/project"

mkdir -p "$M/scripts/hooks/lib"; echo 'guard_log() { echo "logged $*"; }' > "$M/scripts/hooks/lib/guardlog.sh"
printf 'include $(CURDIR)/Makefile\nescape-try:\n\t$(LOGESCAPE) TRIED "a good reason"\n' > "$P/try.mk"
run "$P" -f try.mk escape-try
ok "a stated reason is logged by the tools' own shell" '[ "$RC" = 0 ] && case $OUT in *"logged make escaped a good reason tried"*) true ;; *) false ;; esac'
own='scripts/(hooks/karo-guard|gates/(karo-gate|last-run|builder-green|meets-staging))\.sh'
RC=0; OUT=$(cat "$SRC/Makefile" "$SRC"/scripts/make/*.mk | grep -v '^#' | grep -nE "\"([$][$](top|root)|[$][$]\(git rev-parse --show-toplevel\))/$own|&& ([$]\(UNBUILT\) )?$own" | cut -c1-120)
ok "no recipe starts the tree's own copy of the tools' script" '[ -z "$OUT" ]'

}
case_own_task() {
  local T; scratch -p "$TOP" T
  main_world
echo "case: a target about the tree's own task takes the T= and F= left out from the pool's registry (S2903)"
# Asserts BUILDER_TREES_FROM_POOL.task_left_out.
# Catches a target that refuses though the tree is held for a task, one that takes what the caller named another way, one whose T= is another
# task given the tree's own, and a refusal lost where the registry settles nothing. $T/held is what the tool answers.
O="$T/own"; g clone -q "$M" "$O"; mkdir -p "$O/bin"
cat > "$O/scripts/gates/karo-gate.sh" <<EOF
#!/bin/bash
case "\$1 \${2:-}" in "log "*) exit 0 ;; "builder-tree left-out") echo "asked [\$3] [\$4] [\$5]" >> "$T/own-calls"; read -r held < "$T/held"; echo "\$held"; exit 0 ;; esac
echo "ran \$*" >> "$T/own-calls"
EOF
own() { : > "$T/own-calls"; run "$O" "$@"; CALLS=$(<"$T/own-calls"); CALLS=${CALLS//$'\n'/|}; }
says() { ok "$1" '[ "$CALLS" = "'"$2"'" ]'; [ "$CALLS" = "$2" ] || echo "          calls: $CALLS"; }
echo "standalone S1,S2" > "$T/held"
own decide; says "make decide with neither: every task of the tree" "asked [] [] []|ran plan decide standalone S1,S2"
own plan-section; says "make plan-section too" "asked [] [] []|ran plan section standalone S1,S2"
own section-sha F=9 T=T1; says "both given: nothing asked" "ran plan section-sha 9 T1"
own task-start T=S7; says "a standalone task's feature is known: nothing asked" "ran task-start standalone S7"
echo "9 " > "$T/held"
own plan-delta; says "make plan-delta: the feature alone" "asked [feature] [] []|ran plan delta 9"
own plan-section STEP=3; says "a plan's step: the feature, and no task" "asked [feature] [] []|ran plan section 9 Step 3"
own plan-section STEP=3 SPECIFY_FEATURE=8-x; says "a step of the feature exported: nothing asked" "ran plan section 8-x Step 3"
echo "9 T1" > "$T/held"
own decide T=T1; says "the feature alone left out" "asked [T1] [] []|ran plan decide 9 T1"
own decide T=T1 SPECIFY_FEATURE=9-x; says "the feature exported is handed on" "asked [T1] [] [9-x]|ran plan decide 9 T1"
own task-move TO=8; says "a target whose T= is another task: nothing asked" ""
ok "...and refused as before" '[ "$RC" != 0 ]'
: > "$T/held"
own decide; says "a tree held for nothing: asked, nothing run" "asked [] [] []"
ok "...and refused as before" '[ "$RC" != 0 ] && [[ $OUT == *"T=<task id> are required"* ]]'

}
case_builds() {
  local T; scratch -p "$TOP" T
  main_world
echo "case 6: make tiers reads the knobs unbuilt (495 T35: a tree on staging ahead of develop built karo-gate for it, 4.9 min)"
answer 0; run "$C" tiers
ok "a read: the tools' kept build, else the tree's own as it stands" \
   '[ "$(<"$T/calls")" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 lane tiers" ]'
answer 0; run "$C" tiers SET=builders=4 REASON=why
ok "a set judges and writes: neither" \
   '[ "$(head -1 "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh STALE_OK= lane tiers set builders=4 --why why" ]'

# Would catch make switches finding which build fits the tree's sources before it reads one settings file (S2336: 0.6 of its 0.8 s).
# Asserts BUILDER_STEP_WEIGHED.should_stated.
answer 0; run "$C" switches
ok "make switches, a read too: the tools' kept build" \
   '[ "$(<"$T/calls")" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 switches show" ]'

echo "case 7: make help reads the gate's cost unbuilt (495 T36: 14 builds, 1,216 s, on 2026-12-18 and 19)"
answer 0; run "$C" help
ok "the tools' kept build, else the tree's own as it stands" \
   '[ "$(<"$T/calls")" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 measure gatecost done" ]'

echo "case 10: the arbiter's and the record's recipes run develop's shared tools (511 T76: a fix on develop reached no tree's own older build)"
unbuilt() { # <what the launcher is to be handed> <make words>...
  local want=$1; shift; answer 0; run "$C" "$@"
  ok "make $1" '[ "$RC" = 0 ] && case $(<"$T/calls") in *"karo-gate.sh TOOLS=1 STALE_OK=1 '"$want"'"*) true ;; *) false ;; esac'
}
unbuilt "arbiter bundle hour:1@1" arbiter-bundle TRIGGER=hour:1@1
unbuilt "record check-bundle" check-bundle Q=0041
unbuilt "research-backlog" research-backlog
# PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind
# every other such line of the Makefile: a new one is unbuilt, or is named here as a judge. The map project's own recipes stand in its repository (S2932)
built='arbiter gate-held|record check '
OUT=$(grep -nE 'karo-gate\.sh"? (arbiter|record|research-[a-z]+) ' <(makefile_text "$SRC") | grep -vF '$(UNBUILT)' | grep -vE "karo-gate\\.sh\"? ($built)")
RC=0; ok "no other arbiter or record recipe runs a tree's own build" '[ -z "$OUT" ]'

echo "case: the own build a caller asks for is not withheld by a recipe that runs develop's tools (S1921: make agent-sync read a moved page at its old path)"
# Would catch UNBUILT naming the kept build beside KARO_GATE_OWN_BUILD: the launcher takes the kept one of the two.
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
answer 0; run "$C" agent-sync
ok "agent-sync, nothing asked: develop's tools" '[ "$RC" = 0 ] && [ "$(<"$T/calls")" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 reviews agent-sync" ]'
KARO_GATE_OWN_BUILD='' run "$C" agent-sync
ok "...the setting there but empty: the same" '[ "$RC" = 0 ] && [ "$(sort -u "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 reviews agent-sync" ]'
for how in "agent-sync|reviews agent-sync" "research-backlog|research-backlog"; do
  answer 0; KARO_GATE_OWN_BUILD=1 run "$C" "${how%%|*}"
  ok "${how%%|*}, the own build asked: left to the launcher" '[ "$RC" = 0 ] && case $(<"$T/calls") in "$C/scripts/gates/karo-gate.sh STALE_OK= OWN=1 ${how#*|}"*) true ;; *) false ;; esac'
done

}
case_names() {
  local T; scratch -p "$TOP" T
  main_world
echo "case: a name nobody gave reads as empty (530 T23: make's own AS=as went to make note-mark, which refused every mark)"
# Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
called() { # <what the launcher is to be handed, whole> <make words>...
  local want=$1; shift; answer 0; run "$C" "$@"
  ok "make $*" '[ "$RC" = 0 ] && [ "$(sed "s/.*STALE_OK=1\? //" "$T/calls" 2>/dev/null)" = "$want" ]'
}
called "reviews note-mark --note RN-1 --state full --evidence x" note-mark NOTE=RN-1 STATE=full EVIDENCE=x
called "reviews note-mark --why a reason --undo RN-1" note-mark UNDO=RN-1 WHY="a reason"
called "reviews note-mark --take /x" note-mark TAKE=/x
called "reviews note-mark --note RN-1 --state not-begun --as rule --touches y" note-mark NOTE=RN-1 STATE=not-begun AS=rule TOUCHES=y
called "plan record 530 /x --as main" plan-verdict F=530 FILE=/x
called "arbiter ruled t /x --as main" arbiter-ruled TRIGGER=t FILE=/x
AS=rule called "reviews note-mark --note RN-1 --as rule" note-mark NOTE=RN-1
# every argument a `##` line names, against every name make or the Makefile sets when none is given; would catch a new variable or
# argument that takes the other's name
OUT=$(cd "$C" && make -pn help 2>/dev/null | grep -A1 -E '^# (default|makefile|.override. directive)' | grep -oE '^((export|override) )*[A-Z_][A-Z_0-9]* :?=' | grep -oE '[A-Z_][A-Z_0-9]+' | sort -u)
RC=0; ok "the names the Makefile sets are read" 'grep -qx STATE_WRITE <<<"$OUT" && grep -qx MAKE_PARTS <<<"$OUT"'
OUT=$(comm -12 <(echo "$OUT") <(makefile_text "$SRC" | grep '##' | grep -oE '\b[A-Z][A-Z_0-9]+=' | tr -d = | sort -u))
ok "no target's argument is a name make or the Makefile sets" '[ -z "$OUT" ]'

echo "case: a target runs for a caller whose environment holds no SHELL, as the watchdog's holds none (S2174)"
# Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
# would catch make's own SHELL undefined with the names nobody gave: every recipe then ended "make: -c: No such file or directory", Error 127
answer 0; OUT=$(cd "$C" && env -i WORLD="$WORLD" PATH="$PATH" HOME="$HOME" make --no-print-directory note-mark NOTE=RN-1 STATE=full EVIDENCE=x 2>&1); RC=$?
ok "a bare environment runs the recipe, the names nobody gave still empty" '[ "$RC" = 0 ] && grep -q "reviews note-mark --note RN-1 --state full --evidence x$" "$T/calls"'

}
case_process_idents() {
  local T; scratch -p "$TOP" T
echo "case 8: make builder-checks asks process-idents of the karo-gate there is and builds none (516 T21: a median 92 s each, 78 in two days)"
# the real launcher over a fake cargo, whose build would be a fresh one; each answer is logged to $T/asked. What the recipe makes of an
# answer is asked of stubs below, and whose red counts of values (rust/gate/crates/rustc/src/rustc/start/asks/tests.rs, S3748)
B="$T/b" D="$T/target/tool"; mkdir -p "$B/scripts/gates" "$B/scripts/hooks/lib" "$B/rust/gate" "$B/rust/guard" "$D"
makefile_copy "$SRC" "$B"; cp "$SRC/scripts/gates/"{karo-gate,builder-green,meets-staging}.sh "$B/scripts/gates/"
cp "$SRC/scripts/hooks/lib/"tool-{source,refresh,command}.sh "$SRC/scripts/hooks/lib/lld-path.sh" "$SRC/scripts/hooks/lib/"build-slot{,-pool}.sh "$SRC/scripts/hooks/lib/tool-store.sh" "$SRC/scripts/hooks/lib/engines.sh" "$SRC/scripts/hooks/lib/branches.sh" "$SRC/scripts/hooks/lib/put-back.sh" "$B/scripts/hooks/lib/"
: > "$B/rust/Cargo.toml"; : > "$B/rust/Cargo.lock"; echo a > "$B/rust/gate/lib.rs"; echo a > "$B/rust/guard/lib.rs"
g init -q "$B" && g -C "$B" add -A && g -C "$B" commit -qm base
# a karo-gate that answers every other ask 0
printf '#!/bin/bash\n[ "$1 ${2:-}" = "check process-idents" ] || exit 0\necho old >> "%s/asked"\necho "the old answer" >&2\nexit 1\n' "$T" > "$D/karo-gate"
printf '#!/bin/bash\ncase "$*" in *"-p karo_gate") echo built >> "%s/asked"; exit 101 ;; esac\n' "$T" > "$T/cargo"
printf '#!/bin/bash\nexit 0\n' > "$D/karo-rust"; chmod +x "$T/cargo" "$D/"karo-*; touch -d '+1 hour' "$D/karo-rust"; touch -d '-1 day' "$D/karo-gate"
KARO_TOOLS_DIR="$T/tools" KARO_GATE_TARGET="$T/target" KARO_GATE_CARGO="$T/cargo" run "$B" builder-checks CRATE=rust/gate
ok "a binary older than its sources: its red stands, nothing built" '[ "$RC" != 0 ] && [ "$(<"$T/asked")" = old ] && said "the old answer" && ! said "does not count here"'

}
# a tree $Q whose stub launcher logs each step to $T/steps, and exits as $T/exits says, a `<code> <step>` a line. $T/owes is what it says the
# change owes (`owes`, below), and $T/old makes it a build from before that question
q_world() {
export WORLD="$T"; Q="$T/q"; cp -a "$TOP/made/q" "$T/"
: > "$T/exits"; owes ""; GREEN=$Q/.git/builder-green
}
q_made() {
Q="$T/q"; mkdir -p "$Q/scripts/gates"; makefile_copy "$SRC" "$Q"; cp "$SRC/scripts/gates/"{builder-green,meets-staging}.sh "$Q/scripts/gates/"
cat > "$Q/scripts/gates/karo-gate.sh" <<'EOF'
#!/bin/bash
# <file>: its lines; the exit that a file holds, 0 where there is none
say() { local l; while IFS= read -r l; do echo "$l"; done < "$1"; }
ends() { local c=0; [ ! -e "$1" ] || read -r c < "$1"; exit "$c"; }
[ -z "${KARO_GATE_PRINT_FRESH:-}" ] || { [ ! -e "$WORLD/opening" ] || . "$WORLD/opening"; echo "$1" >> "$WORLD/there"; [ ! -e "$WORLD/ran.$1" ] || say "$WORLD/ran.$1"; exit 0; }
[ "$1 ${2:-}" != "measure event-log" ] || { echo "$*" >> "$WORLD/told"; exit 0; }
[ ! -e "$WORLD/together" ] || . "$WORLD/together"
[ "$1" != check ] || echo "${KARO_GATE_AS_BUILT:-}" >> "$WORLD/handed"
case "$1 ${2:-}" in "check "*) echo "${KARO_TREE_READ:-}" >> "$WORLD/read" ;; "rust test") echo "${KARO_TREE_READ:-none} ${KARO_PICK_TREE:-}" > "$WORLD/picked"; echo "${KARO_GATE_RUN_AS_BUILT:-none}" > "$WORLD/runner" ;; esac
# the hand-in's questions (S3518) are an ask of their own, with an answer of their own
[ "$1 ${2:-}" != "meets-staging asks" ] || { echo "$*" >> "$WORLD/hand-asked"; [ ! -e "$KARO_MEETS_STEPS" ] || echo "$EPOCHREALTIME a slow question" >> "$KARO_MEETS_STEPS"; echo "the hand-in's questions"; ends "$WORLD/hand"; }
[ "$1" != meets-staging ] || { echo "$*" >> "$WORLD/met"; [ ! -e "$KARO_MEETS_STEPS" ] || echo "$EPOCHREALTIME a slow step" >> "$KARO_MEETS_STEPS"; echo "the conflict"; ends "$WORLD/meets"; }
[ "$1" != escape ] || { read -r why; [[ $why == *" "* ]]; exit; }
case $1 in rust | check) ;; *) exit 0 ;; esac
step="$1 $2"
# a test run waits for the word of the checks beside it, as the real one does (reaching.rs), and is a step only once it goes on
case "$*" in *" --after /dev/fd/4") say /dev/fd/4 > "$WORLD/word"; [ ! -e "$KARO_CHECKS_WROTE" ] || say "$KARO_CHECKS_WROTE" > "$WORLD/wrote"; [ -s "$WORLD/word" ] || exit 1 ;; esac
[ "$step" != "check process-idents" ] || [ ! -e "$WORLD/lists" ] || say "$WORLD/lists"
echo "$step" >> "$WORLD/steps"
if [ "$step" = "rust base" ]; then
  [ "${3:-}" = --asks ] || { echo the-base; exit 0; }
  [ ! -e "$WORLD/old" ] || exit 2
  echo "$4 $5 ${KARO_TREE_READ:-}" > "$WORLD/base"; say "$WORLD/owes"
fi
[ "$step" != "check md-size" ] || echo "$4" > "$WORLD/size"
[ ! -e "$WORLD/during" ] || . "$WORLD/during"
while read -r code red; do [ "$red" != "$step" ] || { echo "the $step red" >&2; exit "$code"; }; done < "$WORLD/exits"
EOF
chmod +x "$Q/scripts/gates/karo-gate.sh"
g init -q "$Q" && g -C "$Q" add -A && g -C "$Q" commit -qm base
}
owes() { echo "the-base asks ${1:+$1 }lacks ${2:+$2 }" > "$T/owes"; } # <the checks the change owes> <those the build lacks a change of>
# the scripts a case is not about answer at once, since each starts some thirty programs a run: staging meets no conflict, and for `green`
# nothing moved and the green is kept nowhere
quiet() { # meets-staging | builder-green ...
  local w; for w; do printf '#!/bin/sh\n[ "$1" != tree ] || git rev-parse HEAD^{tree}\n' > "$Q/scripts/gates/$w.sh"; done
}
# the steps asked, in order: the quick checks start at once (S2905), so each batch of them is sorted; a check met again begins another
asked() {
  local l b=() out=() i
  put() { out+=("${b[@]}"); b=(); }
  while read -r l; do
    case $l in "check "*) ;; *) put; out+=("$l"); continue ;; esac
    case ,$(IFS=,; echo "${b[*]}"), in *",$l,"*) put ;; esac
    for ((i = ${#b[@]}; i > 0; i--)); do [[ ${b[i-1]} > $l ]] || break; b[i]=${b[i-1]}; done
    b[i]=$l
  done < "$T/steps"
  put; (IFS=,; echo "${out[*]}")
}
steps() { # <the exits> [a knob]
  printf '%s\n' "$1" > "$T/exits"; : > "$T/steps"
  run "$Q" builder-checks CRATE=rust/gate ${2:+"$2"}
  ASKED=$(asked)
}
# the delta's base is read first (`rust base`, 490 T43), a read and no check
QUICK="rust base,check md-size,check process-idents"
BUILT="rust test"
AGAIN=$QUICK   # asked once more where a document moved
ALL="check feature-sets,check make-lists,check md-size,check merge-rules,check pipe-race,check process-idents,check rust-tooling,check tool-signals"
OWED="features lists merges scans signals tooling"
said() { local w; for w; do case $OUT in *"$w"*) ;; *) return 1 ;; esac; done; } # <words>...: all of them
stops() { said "stopped before compiling"; }
now() { (cd "$Q" && scripts/gates/builder-green.sh tree); }
case_quick() {
  local T C; scratch -p "$TOP" T
  q_world
echo "case 9: make builder-checks compiles nothing past a quick check's red (497 T36: a red known after 20 min of builds)"
# each program's build, kept with the commit it was made from, which is not HEAD
mkdir -p "$T/gate" "$T/rust"; echo "$T/gate/karo-gate" > "$T/ran.check"; echo "$T/rust/karo-rust" > "$T/ran.rust"
C=$(g -C "$Q" rev-parse HEAD); echo "$C" > "$T/gate/commit"
g -C "$Q" commit -q --allow-empty -m two; C="$C $(g -C "$Q" rev-parse HEAD)"; echo "${C#* }" > "$T/rust/commit"; g -C "$Q" commit -q --allow-empty -m three
# S2900: would catch the two asks which build answers and the first reading of the tree put in a row again: each ask goes on only once the
# other has begun and the reading is told, or says after ten seconds that it stood alone
cat > "$T/opening" <<'EOF'
at=${BASH_SOURCE[0]}; touch "$at.$1"; n=0
until [ -e "$at.rust" ] && [ -e "$at.check" ] && grep -q ^green-tree: "$KARO_STEP_SPANS"; do
  n=$((n + 1)); [ "$n" -le 100 ] || { echo "$1 stood alone" >&2; break; }; sleep 0.1
done
EOF
mkdir "$T/tmp"; TMPDIR="$T/tmp" steps ''; rm -f "$T/opening" "$T/opening."*
# Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
# Would catch a check asked that the change does not owe, and the two of every change left out.
ok "all green: every quick check the change owes, then every step that compiles" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ] && ! stops'
# S3760: would catch the folder of what the recipe writes down left behind by every run
ok "the run leaves nothing where it wrote" '! compgen -G "$T/tmp/*" > /dev/null'
ok "which build answers is asked for both programs beside the reading of the tree" '! said "stood alone"'
# S2225: which build answers is asked once a program and handed on, and the time between the checks told to the event log in one call.
# Would catch a check that asks again, and a step of the recipe that nothing logs.
ok "the build that answers is asked once, and handed to every check" \
   '[ "$(sort "$T/there" | paste -sd,)" = check,rust ] && [ "$(sort -u "$T/handed")" = "$T/gate/karo-gate" ]'
# S1971, S3748: would catch the change judged by the wrong build's commit, or read from the disk, and its base not handed on
ok "what the change owes is asked with the commit of each build, and the base handed on" \
   '[ "$(<"$T/base")" = "$C $(now) $Q" ] && [ "$(<"$T/size")" = the-base ]'
ok "the steps between them are logged in one call" \
   '[ "$(wc -l < "$T/told")" = 1 ] && grep -q -- "--make builder-checks green-tree:.* meets-staging:" "$T/told"'
# S2320: what the tree holds is read once and handed to each step, and read again where one wrote a file. Would catch a step that is handed
# nothing, one handed what stood before that, and a test run whose tests are handed what is the pick's alone.
ok "one reading is handed to every step that asks what changed, and to the test run for its pick alone" \
   '[ "$(wc -l < "$T/read")" = 2 ] && [ "$(sort -u "$T/read")" = "$(now) $Q" ] && [ "$(<"$T/picked")" = "none $(now) $Q" ]'
# S3103: would catch the format put back into every run, as a write or as a question
# Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit.
ok "nothing is asked of the format" '! grep -q format "$T/steps"'
# S2502: the test run tells a change of comments itself, so it is started on the build there is, named to it alone. Would catch one that
# compiles or waits for a tool first
ok "the test run is handed the build that answers, and told to go on" '[ "$(<"$T/runner")" = "$T/rust/karo-rust" ] && [ "$(<"$T/word")" = go ]'
# 516 T01: each green is kept for the hand-in, which asks nothing again: the tree it read and its crates; a red keeps none
ok "a green is kept with its tree and its crates" '[ "$(<"$GREEN")" = "$(now) rust/gate" ]'
}
case_reds() {
  local T; scratch -p "$TOP" T
  q_world
# S2905: would catch a quick check that waits for another: each of four goes on only once the last of them has begun
cat > "$T/together" <<EOF
case "\$1 \${2:-}" in "check md-size" | "check process-idents" | "meets-staging "*) echo "\$1" >> "$T/begun"
  for i in \$(seq 100); do [ "\$(wc -l < "$T/begun")" -lt 4 ] || break; sleep 0.1; done; [ "\$i" -lt 100 ] || touch "$T/alone" ;; esac
EOF
sed -i 's/owes features/owes zz-new/' "$Q/scripts/make/builder-checks.mk"   # a check whose name the build that answers does not know
owes every; steps "$(tr , '\n' <<< "$ALL" | sed 's/^/1 /')"; rm "$T/together"
# Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
# Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
# Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
# Would catch a check the change owes left unasked, one whose name an older build does not know too (the hand-in's faults of r812, r813, r815, check-5083), and one's red that hides another's.
ok "every check owed and every one red: each asked, each red printed, nothing compiled" \
   '[ "$RC" != 0 ] && [ "$ASKED" = "rust base,$ALL" ] && stops && ! said "does not count here" && (IFS=,; for c in $ALL; do said "the $c red" || exit 1; done)'
ok "the quick checks, the ask of staging and the hand-in's questions run together" '[ "$(wc -l < "$T/begun")" = 4 ] && [ ! -e "$T/alone" ]'
ok "a red run's steps are logged in one call too" '[ "$(wc -l < "$T/told")" = 1 ]'
# S156: the test run reads the tree beside those checks
ok "the test run is told nothing, and no green is kept" '[ ! -s "$T/word" ] && [ ! -e "$GREEN" ]'
# Would catch one red of many let by, a usage exit passed over for a check with no flag to lack, and a red spared for another check's change
owes signals tooling; steps '2 check tool-signals'
ok "one red alone stops the run, its exit the usage one, another check's change no reason to pass it over" \
   '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,check tool-signals" ] && stops && ! said "does not count here"'
owes ""; steps '1 check audit-register' BUILDER_AUDIT_REGISTER=1
ok "the audit register's, on its knob: the same" '[ "$RC" != 0 ] && [ "${ASKED%rust test*}" = "$ASKED" ] && stops'
}
case_judged() {
  local T; scratch -p "$TOP" T
  q_world; quiet meets-staging builder-green
# Would catch a tree that mends a check refused by a kept build without the mend (S164, S1971), and an older binary's usage exit read as a red
echo "check-process-idents: written: docs/process/X/refs.json" > "$T/lists"; owes "$OWED" "idents scans signals tooling"
steps $'2 check feature-sets\n2 check make-lists\n2 check merge-rules\n1 check process-idents\n1 check pipe-race\n1 check tool-signals\n1 check rust-tooling'; rm "$T/lists"
ok "the reds of checks whose change the build lacks: shown, not counted, and the crates compiled" \
   '[ "$RC" = 0 ] && [ "$ASKED" = "rust base,$ALL,$BUILT" ] && said "the check pipe-race red" {process-idents,pipe-race,tool-signals,rust-tooling}" (above) does not count here"'
ok "a usage exit of an older binary is skipped, and said" 'said {feature-sets,make-lists,merge-rules}" --delta skipped"'
# S2286: which list, by a file, so that a run whose crates do not read it keeps its pick
ok "a list written: the test run is told to read the tree again and which list, the list said" \
   '[ "$(<"$T/wrote")" = docs/process/X/refs.json ] && [ "$(<"$T/word")" = "go again" ] && said "written: docs/process/X/refs.json"'
# S2502: would catch the tree's own build refused to a builder who asks for it, and a red that hides which build judged
older() { said "is a build without what this tree"; }
echo "$T/some/karo-rust" > "$T/ran.rust"; owes "" runner; steps $'2 check process-idents\n1 rust test'
ok "a test red of a program this tree has changed says that the build lacks the change" '[ "$RC" != 0 ] && older && said "process-idents --delta skipped"'
steps '1 rust test' KARO_GATE_OWN_BUILD=1
ok "...and where the tree's own is asked for, that one runs and nothing is said" '[ "$RC" != 0 ] && [ "$(<"$T/runner")" = none ] && ! older'
}
# the hook suites' runner and the names it reads, for the roster's question and the suites step
suites_world() {
mkdir -p "$Q/tests/hooks" "$Q/scripts/hooks/lib" "$Q/.settings/project"; cp "$SRC/tests/hooks/hookrun.sh" "$Q/tests/hooks/"; cp "$SRC/scripts/hooks/lib/engines.sh" "$Q/scripts/hooks/lib/"
printf '[lists]\npush-gates = []\ngated-route-gates = []\n' > "$Q/.settings/project/names.toml"
printf '#!/bin/bash\necho "guard $1" >> "%s/steps"\n[ "$2 $(git cat-file -t "$3")" = "the-base tree" ] || exit 9\nexit "$(cat "%s/suites" 2>/dev/null || echo 0)"\n' "$T" "$T" > "$Q/scripts/hooks/karo-guard.sh"
chmod +x "$Q/scripts/hooks/karo-guard.sh"
}
case_suites() {
  local T; scratch -p "$TOP" T
  q_world; suites_world; quiet meets-staging
# S3498: would catch a suite on no roster met first at promotion (r812, r813, r815), one the roster names refused, and the roster's red let
# through with a pipe-race red that does not count
# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
for s in zz-stray karo-hook; do printf '#!/bin/sh\n' > "$Q/tests/hooks/test-$s.sh"; done; owes "scans suites" scans; steps '1 check pipe-race'
ok "a new suite on no roster: it alone named, and nothing compiled, though pipe-race's red does not count" \
   '[ "$RC" != 0 ] && stops && said "SUITE ON NO ROSTER: test-zz-stray.sh" "pipe-race (above) does not count here" && ! said "ROSTER: test-karo-hook.sh"'
rm "$Q/tests/hooks/test-zz-stray.sh"
echo "case 10b: a changed guard's own suite runs last, and a red one is red (535 T07)"
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
owes suites; steps ''
ok "asked once the crates are green, and the green kept" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT,guard suites" ] && [ -s "$GREEN" ]'
echo 1 > "$T/suites"; rm -f "$GREEN"; steps ''
ok "a red suite: red, and no green" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT,guard suites" ] && [ ! -e "$GREEN" ]'
# Would catch a build from before the question that leaves every check unasked
touch "$T/old"; steps '1 rust test' BUILDER_LINT=1
ok "a build from before the question: every check is asked; past a test's red the step after it runs, and no suite" \
   '[ "$RC" != 0 ] && [ "$ASKED" = "rust base,rust base,$ALL,$BUILT,rust lint" ] && ! stops && [ "$(<"$T/size")" = the-base ]'
}
case_moved() {
  local T; scratch -p "$TOP" T
  q_world; quiet meets-staging; mkdir -p "$Q/specs"
# S1831: a plan section written while the tests run. Would catch a green of the code lost for it, and one kept over code that moved.
# Asserts CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green.
echo '[ "$step" != "rust test" ] || echo a >> specs/plan.md' > "$T/during"; steps ''
ok "a document moved while the tests ran: the quick checks asked again, the crate not, and the green is of what stands" \
   '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT,$AGAIN" ] && [ "$(tail -1 "$GREEN")" = "$(now) rust/gate" ]'
rm -f "$GREEN"; echo 'case "$step" in "rust test") echo a >> specs/plan.md; echo "1 check md-size" > "'"$T"'/exits" ;; esac' > "$T/during"; steps ''
ok "a red in the document then: red, the crate keeping its own green" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT,$AGAIN" ] && [ "$(sed "s/^[0-9a-f]* //" "$GREEN")" = "--tests rust/gate" ]'
}
case_not_still() {
  local T; scratch -p "$TOP" T
  q_world; quiet meets-staging; mkdir -p "$Q/specs" "$Q/rust"   # rust/: the code that moves, below
# Asserts CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green.
rm -f "$GREEN"; echo 'case "$step" in "rust test" | "check md-size") echo a >> specs/plan.md ;; esac' > "$T/during"; steps '' DOCS_AGAIN=1
ok "a document that never stands still: red after as many more looks as DOCS_AGAIN says" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT,$AGAIN" ] && said "once the files stand still"'
rm -f "$GREEN"; echo '[ "$step" != "rust test" ] || echo a >> rust/new.rs' > "$T/during"; steps ''
ok "code that moved: red, nothing asked again and no green" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ] && [ ! -e "$GREEN" ]'
}
case_greens() {
  local T OWN; scratch -p "$TOP" T
  q_world
# S2230: a green that still stands is said and nothing runs. Would catch a run of every check for a task's own section, or one left out.
# S2286: the tree is read once for a green that stands, and twice, before and after, for checks that run
sed -i 's/^tree() ($/&\n  [ -z "${READS:-}" ] || echo read >> "$READS"/' "$Q/scripts/gates/builder-green.sh"; export READS="$T/reads"
echo 3 > "$T/meets"; run "$Q" builder-checks; ASKED=$(asked)
ok "no crate named: the quick checks, nothing compiled, said, and a green naming none" \
   '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK" ] && said "nothing was compiled or tested" && [ "$(tail -1 "$GREEN" | wc -w)" = 1 ]'
ok "...the two checks alone reading the tree, which is read before and after" '[ "$(wc -l < "$T/read")" = 2 ] && [ "$(wc -l < "$READS")" = 2 ]'
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused.
ok "...staging not asked, but the hand-in's questions" '[ ! -s "$T/met" ] && [ "$(<"$T/hand-asked")" = "meets-staging asks" ]'
OWN="$Q/specs/open/standalone-tasks/S1.md"; mkdir -p "${OWN%/*}"; printf -- '---\nid: S1\n---\na\n' > "$OWN"
# Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
: > "$T/steps"; : > "$T/told"; : > "$READS"; run "$Q" builder-checks
ok "a task filed since: none runs, and it is said" '[ "$RC" = 0 ] && [ ! -s "$T/steps" ] && said "still stands"'
ok "...the tree read once for it, and that reading told to the event log" '[ "$(wc -l < "$READS")" = 1 ] && [ "$(wc -l < "$T/told")" = 1 ] && grep -q -- "--make builder-checks green-tree:" "$T/told"'
unset READS; run "$Q" builder-checks LAST_RUN_OK="a look at it"; ok "a stated reason runs them" '[ "$RC" = 0 ] && [ -s "$T/steps" ]'
stands() { OUT=$(cd "$Q" && scripts/gates/builder-green.sh stands --keep); RC=$?; }   # the recipe's question, asked of the script alone
stands; ok "nothing moved since: it stands" '[ "$RC" = 0 ] && [ "$OUT" = stands ]'
echo b >> "$OWN"; stands; ok "the text of a standalone task's own file moved: it stands, and is of what stands" '[ "$RC" = 0 ] && [ "$(tail -1 "$GREEN")" = "$(now) " ]'
echo c > "$Q/docs.md"; stands; ok "another document moved: it does not, and the tree it read is handed back" '[ "$RC" = 1 ] && [ "$OUT" = "$(now)" ]'
# S3760: would catch the greens before it dropped with each new one, and a record that only grows
for n in {1..50}; do echo "old$n "; done > "$GREEN"; (cd "$Q" && scripts/gates/builder-green.sh record "$(now)" one > /dev/null)
ok "a green is kept with the 49 before it" '[ "$(wc -l < "$GREEN")" = 50 ] && [ "$(head -1 "$GREEN")" = "old2 " ] && [ "$(tail -1 "$GREEN")" = "$(now) one" ]'
# S1319: a second run records its green just as the first moves its own into place. Would catch one name for both, the first's mv finding none.
MV="$T/mv-shim"; mkdir -p "$MV"
printf '#!/bin/bash\n[ -n "${IN:-}" ] || IN=1 scripts/gates/builder-green.sh record "$BEGAN" two\nexec %s "$@"\n' "$(command -v mv)" > "$MV/mv"; chmod +x "$MV/mv"
BEGAN=$(now); OUT=$(cd "$Q" && BEGAN=$BEGAN PATH="$MV:$PATH" scripts/gates/builder-green.sh record "$BEGAN" one 2>&1); RC=$?
ok "two greens recorded at once: neither fails" '[ "$RC" = 0 ] && ! said "mv:" && [ "$(tail -1 "$GREEN")" = "$BEGAN one" ]'
}
case_crate_checks() {
  local T; scratch -p "$TOP" T
  q_world; mkdir -p "$Q/specs"
echo '1 rust cover' > "$T/exits"; run "$Q" crate-checks CRATE=rust/gate
ok "a make crate-checks red keeps no green" '[ "$RC" != 0 ] && [ ! -e "$GREEN" ]'
# Asserts CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green.
: > "$T/exits"; echo '[ "$step" != "rust cover" ] || echo a >> specs/plan.md' > "$T/during"; run "$Q" crate-checks CRATE=rust/gate
ok "its green is kept as one of the crates' tests alone, though a document moved while it ran" '[ "$RC" = 0 ] && [[ $(<"$GREEN") = *" --tests rust/gate" ]]'
}
case_conflict() {
  local T; scratch -p "$TOP" T
  q_world
echo "case 11: a conflict with staging is told before anything compiles (scripts/gates/meets-staging.sh)"
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused.
echo 3 > "$T/meets"; steps ''
ok "make builder-checks refuses it beside the quick checks, nothing compiled" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && said "the conflict" && stops'
# S3518: would catch a fault the hand-in would refuse told and then compiled past, or let by with a reason given for a conflict
echo 3 > "$T/hand"; steps '' STAGING_CONFLICT_OK="measuring it first"; rm "$T/hand"
ok "what the hand-in would refuse stops it too, nothing compiled, a conflict's reason no answer to it" \
   '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && stops && said "the hand-in'"'"'s questions" && ! said "the conflict"'
}
case_stopped() {
  local T; scratch -p "$TOP" T
  q_world
# S2433: would catch a compile made after a stop that owes none, the quick checks lost with it, and a reason that no longer compiles
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.documents_told.
echo 4 > "$T/meets"; mkdir -p "$Q/.git/karo-hand-in"; : > "$Q/.git/karo-hand-in/t.left"; steps ''
ok "a stop that owes no compile: the quick checks alone, green" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK" ] && said "the conflict"'
steps '1 check md-size'
ok "...a red among them is red still" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ]'
steps '' LAST_RUN_OK="testing it on the tip"
ok "...and a stated reason compiles" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ]'
}
case_targets() {
  local T; scratch -p "$TOP" T
  q_world
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused.
for target in rust-test crate-checks; do
  echo 3 > "$T/meets"; : > "$T/met"; : > "$T/steps"; run "$Q" "$target" CRATE=rust/gate
  ok "make $target refuses a conflict too, nothing compiled" '[ "$RC" != 0 ] && said "the conflict" && [ ! -s "$T/steps" ] && [ "$(<"$T/met")" = "meets-staging compile" ]'
  echo 0 > "$T/meets"; run "$Q" "$target" CRATE=rust/gate
  ok "...and goes on past what is only told" '[ "$RC" = 0 ] && said "the conflict" && [ -s "$T/steps" ]'
done
}
case_meets() {
  local T; scratch -p "$TOP" T
  q_world
# what the recipes ask, asked of the script alone: exit 3 is the one that stops them, 4 that no compile is owed
meets() { echo "${2:-0}" > "$T/meets"; : > "$T/met"; OUT=$(cd "${3:-$Q}" && scripts/gates/meets-staging.sh "$1" 2>&1); RC=$?; } # <question> <the answer's exit> [tree]
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused.
meets refuse 3; ok "a conflict is refused" '[ "$RC" = 3 ] && said "the conflict"'
STAGING_CONFLICT_OK=one meets refuse 3
ok "an escape of one word is no reason" '[ "$RC" = 3 ] && said "two words or more" && [ ! -s "$T/met" ]'
STAGING_CONFLICT_OK="measuring it first" meets refuse 3
ok "a stated reason goes on, and nothing is asked" '[ "$RC" = 0 ] && [ ! -s "$T/met" ]'
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.unaskable_goes_on.
for red in 1 2; do
  meets refuse "$red"; ok "exit $red is no answer: one line, and the checks go on" '[ "$RC" = 0 ] && [ "$(grep -c "not asked whether" <<< "$OUT")" = 1 ]'
done
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.silence_refused.
meets refuse 124
ok "no answer in its time is a refusal, which says what the time went to" '[ "$RC" = 3 ] && case $OUT in *"not answered in 10 s. The time went to: starting the program "*" s, a slow step "*" s"*"the coordinating session must look"*) true ;; *) false ;; esac'
# S3567: would catch questions passed over with nothing to say where their seconds went
echo 124 > "$T/hand"; meets asks
ok "the hand-in's questions out of time go on, and say what the time went to" '[ "$RC" = 0 ] && case $OUT in *"questions were not answered in 10 s, the checks go on. The time went to: starting the program "*" s, a slow question "*" s"*) true ;; *) false ;; esac'
# S2433: would catch the question asked of a tree with no stop, and no answer read as none owed
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.documents_told.
meets settled 4; ok "with no stop the tree is not asked whether its hand-in owes a compile" '[ "$RC" = 0 ] && [ ! -s "$T/met" ]'
mkdir -p "$Q/.git/karo-hand-in"; : > "$Q/.git/karo-hand-in/t.left"
meets settled 4; ok "a stop that owes none says so" '[ "$RC" = 4 ] && [ "$(<"$T/met")" = "meets-staging settled" ]'
meets settled 2; ok "one that no build can say owes none: a compile is made" '[ "$RC" = 0 ]'
meets settled 124; ok "no answer in its time is said, and no word that none is owed" '[ "$RC" = 0 ] && said "not answered in 10 s whether the stopped hand-in asks a compile"'
}
case_kept_copy() {
  local T; scratch -p "$TOP" T
  q_world
# the copy kept with develop's tools build answers a linked tree of the repository it serves, the tree's own launcher not started (S8: its
# look for a build that fits took 7 to 10 s of the 10); would catch it asked for another repository's tree, or a store with no build waited on
K="$T/kept/good"; mkdir -p "$K/scripts/gates"; g -C "$Q" worktree add -q --detach "$T/linked"
printf '#!/bin/bash\necho "the kept copy, $1 $2 in ${PWD##*/}"\nexit 3\n' > "$K/scripts/gates/karo-gate.sh"
printf '#!/bin/sh\n' > "$K/karo-gate"; chmod +x "$K/karo-gate" "$K/scripts/gates/karo-gate.sh"; echo 3 > "$T/meets"
asks() { # <the checkout the kept copy serves>
  echo "$1" > "$K/main-checkout"; : > "$T/met"; OUT=$(cd "$T/linked" && KARO_TOOLS_DIR="$T/kept" scripts/gates/meets-staging.sh compile 2>&1); RC=$?
}
asks "$Q"
ok "the kept copy answers its repository's linked tree" '[ "$RC" = 3 ] && [ ! -s "$T/met" ] && said "the kept copy, meets-staging compile in linked"'
asks "$T/another"
ok "...and not another repository's, whose own launcher does" '[ "$RC" = 3 ] && said "the conflict" && [ -s "$T/met" ]'
rm "$K/karo-gate"; asks "$Q"
ok "...nor with no build in it" '[ "$RC" = 3 ] && said "the conflict" && [ -s "$T/met" ]'
# what the ask writes stands in memory and is gone after it, none of it in the repository (S121: each file it made on a busy disk waited for
# what was being synced there); would catch an object or an index written in the repository, scratch left behind, and memory's directory filled
printf '#!/bin/sh\n' > "$K/karo-gate"; chmod +x "$K/karo-gate"
cat > "$K/scripts/gates/karo-gate.sh" <<EOF
#!/bin/bash
echo "\$TMPDIR" > "$T/where"; echo "written by the ask \$TMPDIR" | git hash-object -w --stdin > "$T/object"
git cat-file -e "\$(<"$T/object")" && git cat-file -e HEAD && echo "read, locks \${GIT_OPTIONAL_LOCKS:-1}" >> "$T/where"
EOF
left() { git -C "$Q" cat-file -e "$(<"$T/object")" 2>/dev/null || [ -e "$(head -n 1 "$T/where")" ]; }
asks "$Q"
ok "the ask writes in memory, and leaves nothing" '[ "$RC" = 0 ] && [[ $(tr "\n" " " < "$T/where") = "/dev/shm/karo-meets."*" read, locks 0 " ]] && ! left'
mkdir -p "$T/full"; printf '#!/bin/sh\nprintf "Avail\\n  100\\n"\n' > "$T/full/df"; chmod +x "$T/full/df"
PATH="$T/full:$PATH" asks "$Q"
ok "...and on the disk where memory has no room, leaving nothing there either" '[ "$RC" = 0 ] && [[ $(tr "\n" " " < "$T/where") = *"/karo-meets."*" read, locks 0 " && $(<"$T/where") != /dev/shm/* ]] && ! left'
g -C "$Q" worktree remove --force "$T/linked"
}
case_number() {
  local T; scratch -p "$TOP" T
echo "case: a feature's number is asked of the one lookup (498 T05): found-list, found-close and use-feature in the new layout"
N="$T/number"; mkdir -p "$N/scripts/gates"; makefile_copy "$SRC" "$N"
cat > "$N/scripts/gates/karo-gate.sh" <<EOF
#!/bin/bash
case "\$1" in
  find) [ "\$2" = 140 ] || { echo "find: no feature \$2" >&2; exit 3; }; echo specs/open/features/140-x ;;
  record | check) echo "\$*" >> "$T/calls" ;;
esac
EOF
chmod +x "$N/scripts/gates/karo-gate.sh"; g init -q "$N"
: > "$T/calls"; run "$N" found-list F=140
ok "found-list reads the feature where it stands" '[ "$RC" = 0 ] && grep -qx "record found list --feature specs/open/features/140-x" "$T/calls"'
: > "$T/calls"; run "$N" found-close F=140 ROWS=3 TASK=T61
ok "found-close closes its rows there" '[ "$RC" = 0 ] && grep -qx "record found close --feature specs/open/features/140-x --rows 3 --task T61" "$T/calls"'
run "$N" use-feature F=140
ok "use-feature points at it, SPECIFY_FEATURE its bare name" '[ "$RC" = 0 ] && grep -qF "\"specs/open/features/140-x\"" "$N/.tooling/feature.json" && case $OUT in *"export SPECIFY_FEATURE=140-x") true ;; *) false ;; esac'
: > "$T/calls"; cp "$N/.tooling/feature.json" "$T/pointer"
for t in found-list "found-close ROWS=3 TASK=T61" use-feature; do
  run "$N" $t F=141
  ok "$t of a number no feature has: refused with the lookup's words" '[ "$RC" != 0 ] && [ ! -s "$T/calls" ] && case $OUT in *"find: no feature 141"*) true ;; *) false ;; esac'
done
ok "...the pointer left as it was" 'cmp -s "$N/.tooling/feature.json" "$T/pointer"'

}
CASES=(case_guard case_hand_in case_report case_no_resolver case_project case_own_task case_builds case_names case_process_idents case_quick case_reds case_judged case_suites case_moved case_not_still case_greens case_crate_checks case_conflict case_stopped case_targets case_meets case_kept_copy case_number)
# tenths of a second of each at a load of 30 to 50 (2027-01-01, KARO_SUITE_CASES, S3760). Declared always: under set -u parts.sh reading one not declared runs no case
declare -A WEIGHT=([case_greens]=15 [case_suites]=12 [case_project]=17 [case_reds]=11 [case_report]=3 [case_judged]=5 [case_moved]=9 [case_not_still]=7 [case_stopped]=9 [case_conflict]=6 [case_quick]=9 [case_process_idents]=11 [case_own_task]=7 [case_meets]=5 [case_builds]=6 [case_kept_copy]=6 [case_hand_in]=3 [case_targets]=5 [case_names]=4 [case_no_resolver]=4 [case_guard]=2 [case_crate_checks]=4 [case_number]=3)
worlds
run_parts 8
echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
