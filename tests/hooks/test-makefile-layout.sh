#!/usr/bin/env bash
# Tests for the Makefile's two recipes that read the layout resolver (feature 476 T54, step 11 unit R-S1, the twin of 463 T069's S1):
#   guard: refuses a make run in the main checkout - the tree `karo-gate.sh layout main-checkout` names - and nowhere else; the
#   old shape's arms (a tree holding .clones/ is main, a path under .clones/ never is) are gone, and its refusal sends the reader to
#   docs/instructions/main-session.md's 'Worktrees', where that section stands, never 'Session clones'.
#   builder-done: the switch record's home and the coordinator's tree from `layout switch-home` and `layout coordinator`; with no
#   answer it is refused naming the fix, where it once fell back to the common directory's parent (the old shape's switch home).
# And make tiers (495 T35): a read of the knobs is asked unbuilt of the tools' kept build, a set of one as before.
# And make builder-checks' process-idents step (497 T28): a red of a binary older than its sources is asked again of a fresh one,
#   and a tree that edits the gate's sources asks the fresh one first (495 T88). A red of a build that lacks the base's own change of
#   the check is not counted (S1971).
# And its order (497 T36): the checks that compile nothing first, all of them, and any red there ends it before a build.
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
g() { git -c user.name=t -c user.email=t@example.invalid -c init.defaultBranch=main "$@"; }
# the main checkout $M and its coordinator's tree $C, under the case's own $T
main_world() {
M="$T/karo" C="$T/karo/.worktrees/coordinator"
g init -q "$M"
mkdir -p "$M/scripts/gates" "$M/.settings" "$M/.clones/.tools"
makefile_copy "$SRC" "$M"
cp "$SRC/scripts/gates/last-run.sh" "$M/scripts/gates/"  # a hand-in puts itself under it (500 T89)
cat > "$M/scripts/gates/karo-gate.sh" <<EOF
#!/usr/bin/env bash
if [ "\$1" = layout ]; then
  rc=\$(cat "$T/rc" 2>/dev/null || echo 0); [ "\$rc" = 0 ] || exit "\$rc"
  case \$2 in main-checkout) echo "$M" ;; switch-home | coordinator) echo "$C" ;; *) exit 2 ;; esac
  exit 0
fi
[ "\$1 \${2:-}" = "measure gatecost" ] || case \$1 in log | measure) exit 0 ;; esac
echo "\$0\${KARO_GATE_TOOLS:+ TOOLS=\$KARO_GATE_TOOLS} STALE_OK=\${KARO_GATE_STALE_OK:-}\${KARO_GATE_OWN_BUILD:+ OWN=\$KARO_GATE_OWN_BUILD} \$*" >> "$T/calls"
EOF
chmod +x "$M/scripts/gates/karo-gate.sh"
printf '.worktrees/\n.clones/\n' > "$M/.git/info/exclude"
g -C "$M" add -A && g -C "$M" commit -qm base
g -C "$M" worktree add -q --detach "$C" && mkdir -p "$C/.settings"
}

run() { local d=$1; shift; OUT=$(cd "$d" && make --no-print-directory "$@" 2>&1); RC=$?; }
answer() { echo "$1" > "$T/rc"; rm -f "$T/calls"; }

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
   '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 land --hand-in T9 999" ]'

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
cp "$M/scripts/gates/karo-gate.sh" "$T/stub"; sed -i 's/^echo "/[ "$1" != land ] || exit 3\n&/' "$C/scripts/gates/karo-gate.sh"
run "$C" builder-done T=T9 F=999 MSG=subject REPORT="$T/text=$R"
ok "a refused hand-in places none" '[ "$RC" != 0 ] && [ ! -e "$R" ]'
cp "$T/stub" "$C/scripts/gates/karo-gate.sh"

echo "case 5: make builder-done with no resolver answer - refused naming the fix, nothing handed in"
answer 1
run "$C" builder-done T=T9 F=999 MSG=subject
ok "exit nonzero" '[ "$RC" != 0 ]'
ok "no hand-in call (the old fallback took the main checkout for the coordinator and handed in)" '[ ! -e "$T/calls" ]'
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
sed -i "s|coordinator) echo \"$C\"|coordinator) echo \"$P\"|" "$M/scripts/gates/karo-gate.sh"
by_tools "land --hand-in T9 999" builder-done T=T9 F=999 MSG=subject
sed -i "s|coordinator) echo \"$P\"|coordinator) echo \"$C\"|" "$M/scripts/gates/karo-gate.sh"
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
#!/usr/bin/env bash
case "\$1 \${2:-}" in "log "*) exit 0 ;; "builder-tree left-out") echo "asked [\$3] [\$4] [\$5]" >> "$T/own-calls"; cat "$T/held"; exit 0 ;; esac
echo "ran \$*" >> "$T/own-calls"
EOF
own() { rm -f "$T/own-calls"; run "$O" "$@"; CALLS=$(paste -sd'|' "$T/own-calls" 2>/dev/null); }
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
   '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 lane tiers" ]'
answer 0; run "$C" tiers SET=builders=4 REASON=why
ok "a set judges and writes: neither" \
   '[ "$(head -1 "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh STALE_OK= lane tiers set builders=4 --why why" ]'

# Would catch make switches finding which build fits the tree's sources before it reads one settings file (S2336: 0.6 of its 0.8 s).
# Asserts BUILDER_STEP_WEIGHED.should_stated.
answer 0; run "$C" switches
ok "make switches, a read too: the tools' kept build" \
   '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 switches show" ]'

echo "case 7: make help reads the gate's cost unbuilt (495 T36: 14 builds, 1,216 s, on 2026-12-18 and 19)"
answer 0; run "$C" help
ok "the tools' kept build, else the tree's own as it stands" \
   '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 measure gatecost done" ]'

echo "case 10: the arbiter's and the record's recipes run develop's shared tools (511 T76: a fix on develop reached no tree's own older build)"
unbuilt() { # <what the launcher is to be handed> <make words>...
  local want=$1; shift; answer 0; run "$C" "$@"
  ok "make $1" '[ "$RC" = 0 ] && case $(cat "$T/calls" 2>/dev/null) in *"karo-gate.sh TOOLS=1 STALE_OK=1 '"$want"'"*) true ;; *) false ;; esac'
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
ok "agent-sync, nothing asked: develop's tools" '[ "$RC" = 0 ] && [ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 reviews agent-sync" ]'
KARO_GATE_OWN_BUILD='' run "$C" agent-sync
ok "...the setting there but empty: the same" '[ "$RC" = 0 ] && [ "$(sort -u "$T/calls" 2>/dev/null)" = "$C/scripts/gates/karo-gate.sh TOOLS=1 STALE_OK=1 reviews agent-sync" ]'
for how in "agent-sync|reviews agent-sync" "research-backlog|research-backlog"; do
  answer 0; KARO_GATE_OWN_BUILD=1 run "$C" "${how%%|*}"
  ok "${how%%|*}, the own build asked: left to the launcher" '[ "$RC" = 0 ] && case $(cat "$T/calls" 2>/dev/null) in "$C/scripts/gates/karo-gate.sh STALE_OK= OWN=1 ${how#*|}"*) true ;; *) false ;; esac'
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
answer 0; OUT=$(cd "$C" && env -i PATH="$PATH" HOME="$HOME" make --no-print-directory note-mark NOTE=RN-1 STATE=full EVIDENCE=x 2>&1); RC=$?
ok "a bare environment runs the recipe, the names nobody gave still empty" '[ "$RC" = 0 ] && grep -q "reviews note-mark --note RN-1 --state full --evidence x$" "$T/calls"'

}
case_process_idents() {
  local T; scratch -p "$TOP" T
echo "case 8: make builder-checks asks process-idents of the karo-gate there is and builds none (516 T21: a median 92 s each, 78 in two days)"
# the real launcher over a fake cargo, whose build would be a fresh one; each answer is logged to $T/asked
B="$T/b" D="$T/target/tool"; mkdir -p "$B/scripts/gates" "$B/scripts/hooks/lib" "$B/rust/gate" "$B/rust/guard" "$D"
makefile_copy "$SRC" "$B"; cp "$SRC/scripts/gates/"{karo-gate,builder-green,meets-staging}.sh "$B/scripts/gates/"
cp "$SRC/scripts/hooks/lib/"tool-{source,refresh,command}.sh "$SRC/scripts/hooks/lib/lld-path.sh" "$SRC/scripts/hooks/lib/"build-slot{,-pool}.sh "$SRC/scripts/hooks/lib/tool-store.sh" "$SRC/scripts/hooks/lib/engines.sh" "$SRC/scripts/hooks/lib/branches.sh" "$SRC/scripts/hooks/lib/put-back.sh" "$B/scripts/hooks/lib/"
: > "$B/rust/Cargo.toml"; : > "$B/rust/Cargo.lock"; echo a > "$B/rust/gate/lib.rs"; echo a > "$B/rust/guard/lib.rs"
g init -q "$B" && g -C "$B" add -A && g -C "$B" commit -qm base
binary() { # <whose> <its process-idents exit>: a karo-gate answering every other ask 0
  printf '#!/usr/bin/env bash\n[ "$1 ${2:-}" = "check process-idents" ] && [ "${3:-}" != --refresh-work ] || exit 0\necho %s >> "%s/asked"\necho "check-process-idents: the %s answer" >&2\nexit %s\n' "$1" "$T" "$1" "$2"
}
cat > "$T/cargo" <<EOF
#!/usr/bin/env bash
case "\$*" in *"-p karo_gate") ;; *) exit 0 ;; esac
echo built >> "$T/asked"; [ -e "$T/fresh-karo-gate" ] || exit 101
cp "$T/fresh-karo-gate" "$D/karo-gate"
EOF
printf '#!/usr/bin/env bash\nexit 0\n' > "$D/karo-rust"; chmod +x "$T/cargo" "$D/karo-rust"; touch -d '+1 hour' "$D/karo-rust"
checks() { # <the old binary's exit> <its age> <the fresh one's exit, or none: it does not compile>
  rm -f "$T/asked" "$T/fresh-karo-gate"; binary old "$1" > "$D/karo-gate"
  [ "$3" = none ] || { binary fresh "$3" > "$T/fresh-karo-gate"; chmod +x "$T/fresh-karo-gate"; }
  chmod +x "$D/karo-gate"; touch -d "$2" "$D/karo-gate"
  KARO_TOOLS_DIR="$T/tools" KARO_GATE_TARGET="$T/target" KARO_GATE_CARGO="$T/cargo" run "$B" builder-checks CRATE=rust/gate
  ASKED=$(paste -sd' ' "$T/asked" 2>/dev/null)
}
says() { case $OUT in *"the $1 answer"*) true ;; *) false ;; esac; }
uncounted() { case $OUT in *"process-idents (above) does not count here"*) true ;; *) false ;; esac; }
checks 0 '-1 day' 1
ok "a stale binary's green stands, nothing built" '[ "$RC" = 0 ] && [ "$ASKED" = old ] && says old'
checks 1 '-1 day' 0
ok "its red stands too, nothing built" '[ "$RC" != 0 ] && [ "$ASKED" = old ] && says old && ! uncounted'
checks 2 '-1 day' 1
ok "a usage exit is skipped" '[ "$RC" = 0 ] && [ "$ASKED" = old ] && case $OUT in *"process-idents --delta skipped"*) true ;; *) false ;; esac'
echo b > "$B/rust/gate/lib.rs"; checks 1 '-1 day' 0
ok "an edit of a gate crate that is not the check's: the red counts, nothing built" '[ "$RC" != 0 ] && [ "$ASKED" = old ] && ! uncounted'
# the build that ran may lack the tree's own edit of the check, so its red may be false: shown, and left to promotion
mkdir -p "$B/rust/gate/crates/process_checks"; echo new > "$B/rust/gate/crates/process_checks/new.rs"; checks 1 '-1 day' 0
ok "an untracked file of the check's crate: the red shown and not counted, nothing built" '[ "$RC" = 0 ] && [ "$ASKED" = old ] && says old && uncounted'
g -C "$B" add -A; g -C "$B" commit -qm "the check's crate"; echo b > "$B/rust/gate/crates/process_checks/new.rs"; checks 1 '-1 day' 0
ok "an edit of it: the same" '[ "$RC" = 0 ] && [ "$ASKED" = old ] && says old && uncounted'
checks 0 '-1 day' 0
ok "...and a green is a green" '[ "$RC" = 0 ] && [ "$ASKED" = old ] && ! uncounted'
# S1971: the build kept is develop's and the base staging's: a base that brought the check's change with the data it reads is no red of
# the builder's, and a kept build that holds the check as the tree does is believed
kept() { # develop brought to HEAD, and its build kept, whose process-idents is red
  local d; d="$T/tools/good.$(g -C "$B" rev-parse HEAD)"; rm -rf "$T/tools"; mkdir -p "$d"; echo "$B" > "$T/tools/on"
  binary kept 1 > "$d/karo-gate"; printf '#!/usr/bin/env bash\nexit 0\n' > "$d/karo-rust"; chmod +x "$d"/karo-*
  g -C "$B" rev-parse HEAD > "$d/commit"; echo "$B" > "$d/clone"
  ln -s "${d##*/}" "$T/tools/good"; g -C "$B" branch -f develop HEAD
}
g -C "$B" add -A; g -C "$B" commit -qm "the check as develop has it"; kept; echo c > "$B/rust/gate/lib.rs"; checks 1 '-1 day' 0
ok "a kept build with the check as the tree holds it: its red counts, nothing built" '[ "$RC" != 0 ] && [ "$ASKED" = kept ] && says kept && ! uncounted'
mkdir -p "$B/rust/gate/crates/process_checks/tests"; echo a > "$B/rust/gate/crates/process_checks/tests/t.rs"; echo a > "$B/rust/gate/crates/process_checks/tests.rs"
g -C "$B" add -A; g -C "$B" commit -qm "the check's tests alone"; checks 1 '-1 day' 0
ok "...as it does where the base changed only the check's tests" '[ "$RC" != 0 ] && [ "$ASKED" = kept ] && ! uncounted'
echo c > "$B/rust/gate/crates/process_checks/new.rs"; g -C "$B" commit -qam "a base that changed the check"; checks 1 '-1 day' 0
ok "a base that changed the check since: the red shown and not counted, nothing built" '[ "$RC" = 0 ] && [ "$ASKED" = kept ] && says kept && uncounted'
kept; checks 1 '-1 day' 0
ok "...and counted once a kept build holds that change" '[ "$RC" != 0 ] && [ "$ASKED" = kept ] && ! uncounted'

}
# a tree $Q whose stub launcher logs each step to $T/steps, and exits as $T/exits says, a `<code> <step>` a line
q_world() {
Q="$T/q"; mkdir -p "$Q/scripts/gates"; makefile_copy "$SRC" "$Q"; cp "$SRC/scripts/gates/"{builder-green,meets-staging}.sh "$Q/scripts/gates/"
cat > "$Q/scripts/gates/karo-gate.sh" <<EOF
#!/usr/bin/env bash
[ -z "\${KARO_GATE_PRINT_FRESH:-}" ] || { [ ! -e "$T/opening" ] || . "$T/opening"; echo "\$1" >> "$T/there"; cat "$T/ran" 2>/dev/null; exit 0; }
[ "\$1 \${2:-}" != "measure event-log" ] || { echo "\$*" >> "$T/told"; exit 0; }
[ ! -e "$T/together" ] || . "$T/together"
[ "\$1" != check ] || echo "\${KARO_GATE_AS_BUILT:-}" >> "$T/handed"
case "\$1 \${2:-}" in "check "*) echo "\${KARO_TREE_READ:-}" >> "$T/read" ;; "rust test") echo "\${KARO_TREE_READ:-none} \${KARO_PICK_TREE:-}" > "$T/picked"; echo "\${KARO_GATE_RUN_AS_BUILT:-none}" > "$T/runner" ;; esac
# the hand-in's questions (S3518) are an ask of their own, with an answer of their own
[ "\$1 \${2:-}" != "meets-staging asks" ] || { echo "\$*" >> "$T/hand-asked"; [ ! -e "\$KARO_MEETS_STEPS" ] || echo "\$EPOCHREALTIME a slow question" >> "\$KARO_MEETS_STEPS"; echo "the hand-in's questions"; exit "\$(cat "$T/hand" 2>/dev/null || echo 0)"; }
[ "\$1" != meets-staging ] || { echo "\$*" >> "$T/met"; [ ! -e "\$KARO_MEETS_STEPS" ] || echo "\$EPOCHREALTIME a slow step" >> "\$KARO_MEETS_STEPS"; echo "the conflict"; exit "\$(cat "$T/meets" 2>/dev/null || echo 0)"; }
[ "\$1" != escape ] || { grep -q ' '; exit; }
case \$1 in rust | check) ;; *) exit 0 ;; esac
step="\$1 \$2"; case "\$*" in *--refresh-work*) step="\$step --refresh-work" ;; esac
# a test run waits for the word of the checks beside it, as the real one does (reaching.rs), and is a step only once it goes on
case "\$*" in *" --after /dev/fd/4") cat /dev/fd/4 > "$T/word"; cat "\$KARO_CHECKS_WROTE" > "$T/wrote" 2>/dev/null; [ -s "$T/word" ] || exit 1 ;; esac
[ "\$step" != "check process-idents" ] || cat "$T/lists" 2>/dev/null
echo "\$step" >> "$T/steps"
[ ! -e "$T/during" ] || . "$T/during"
while read -r code red; do [ "\$red" != "\$step" ] || { echo "the \$step red" >&2; exit "\$code"; }; done < "$T/exits"
EOF
chmod +x "$Q/scripts/gates/karo-gate.sh"
g init -q "$Q" && g -C "$Q" add -A && g -C "$Q" commit -qm base
: > "$T/exits"; GREEN=$(g -C "$Q" rev-parse --absolute-git-dir)/builder-green
}
# the steps asked, in order: the quick checks start at once (S2905), so each batch of them is sorted; a check met again begins another
asked() {
  local l b=
  put() { [ -z "$b" ] || sort <<< "${b%$'\n'}"; b=; }
  { while read -r l; do
    case $l in "check "*) case $'\n'$b in *$'\n'"$l"$'\n'*) put ;; esac; b+=$l$'\n' ;; *) put; echo "$l" ;; esac
  done < "$T/steps"; put; } 2>/dev/null | paste -sd,
}
steps() { # <the exits> [a knob]
  printf '%s\n' "$1" > "$T/exits"; rm -f "$T/steps"
  run "$Q" builder-checks CRATE=rust/gate ${2:+"$2"}
  ASKED=$(asked)
}
# the delta's base is read first (`rust base`, 490 T43), a read and no check
QUICK="rust base,check md-size,check process-idents"
BUILT="rust test"
stops() { case $OUT in *"stopped before compiling"*) true ;; *) false ;; esac; }
case_quick() {
  local T; scratch -p "$TOP" T
  q_world
echo "case 9: make builder-checks compiles nothing past a quick check's red (497 T36: a red known after 20 min of builds)"
# Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
steps ''
ok "all green: every quick check, then every step that compiles" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ] && ! stops'
steps $'1 check md-size\n1 check process-idents'
ok "two quick reds: both printed, every quick check asked, nothing compiled" \
   '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && stops && case $OUT in *"the check md-size red"*"the check process-idents red"*) true ;; *) false ;; esac'
for red in "check process-idents" "check md-size"; do
  steps "1 $red"
  ok "$red red alone: the same" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && stops'
done
# S2905: would catch a quick check that waits for another: each of four goes on only once the last of them has begun
rm -f "$T/begun" "$T/alone"; cat > "$T/together" <<EOF
case "\$1 \${2:-}" in "check md-size" | "check process-idents" | "meets-staging "*) echo "\$1" >> "$T/begun"
  for i in \$(seq 100); do [ "\$(wc -l < "$T/begun")" -lt 4 ] || break; sleep 0.1; done; [ "\$i" -lt 100 ] || touch "$T/alone" ;; esac
EOF
steps '1 check process-idents'; rm "$T/together"
ok "the quick checks, the ask of staging and the hand-in's questions run together, and one's red still stops the run" \
   '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && stops && [ "$(wc -l < "$T/begun")" = 4 ] && [ ! -e "$T/alone" ]'
# S2900: would catch the two asks which build answers and the first reading of the tree put in a row again: each ask goes on only once the
# other has begun and the reading is told, or says after ten seconds that it stood alone
cat > "$T/opening" <<'EOF'
at=${BASH_SOURCE[0]}; touch "$at.$1"; n=0
until [ -e "$at.rust" ] && [ -e "$at.check" ] && grep -q ^green-tree: "$KARO_STEP_SPANS"; do
  n=$((n + 1)); [ "$n" -le 100 ] || { echo "$1 stood alone" >&2; break; }; sleep 0.1
done
EOF
steps ''; rm -f "$T/opening" "$T/opening."*
ok "which build answers is asked for both programs beside the reading of the tree" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ] && case $OUT in *"stood alone"*) false ;; *) true ;; esac'
# S2225: which build answers is asked once a program and handed on, and the time between the checks told to the event log in one call.
# Would catch a check that asks again, and a step of the recipe that nothing logs.
echo "$T/some/karo-gate" > "$T/ran"; rm -f "$T/there" "$T/handed" "$T/told"; steps ''; rm "$T/ran"
ok "the build that answers is asked once, and handed to every check" \
   '[ "$RC" = 0 ] && [ "$(sort "$T/there" | paste -sd,)" = check,rust ] && [ "$(sort -u "$T/handed")" = "$T/some/karo-gate" ]'
ok "the steps between them are logged in one call" \
   '[ "$(wc -l < "$T/told")" = 1 ] && grep -q -- "--make builder-checks green-tree:.* meets-staging:" "$T/told"'
rm -f "$T/told"; steps '1 check md-size'
ok "...a red run's too, its exit kept" '[ "$RC" != 0 ] && [ "$(wc -l < "$T/told")" = 1 ]'
# S2320: what the tree holds is read once and handed to each step, and read again where one wrote a file. Would catch a step that is handed
# nothing, one handed what stood before that, and a test run whose tests are handed what is the pick's alone.
now() { echo "$(cd "$Q" && scripts/gates/builder-green.sh tree) $Q"; }
rm -f "$T/read"; steps ''
ok "one reading is handed to every step that asks what changed, and to the test run for its pick alone" \
   '[ "$RC" = 0 ] && [ "$(wc -l < "$T/read")" = 2 ] && [ "$(sort -u "$T/read")" = "$(now)" ] && [ "$(cat "$T/picked")" = "none $(now)" ]'
# S3103: would catch the format put back into every run, as a write or as a question
# Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit.
ok "nothing is asked of the format" '[ "$RC" = 0 ] && ! grep -q format "$T/steps"'
# S156: the test run reads the tree beside those checks, and afresh where they wrote a list
steps ''
ok "green: the test run started beside them is told to go on" '[ "$RC" = 0 ] && [ "$(cat "$T/word")" = go ]'
echo "check-process-idents: written: docs/process/X/refs.json" > "$T/lists"; steps ''; rm -f "$T/lists"
# S2286: which list, by a file, so that a run whose crates do not read it keeps its pick
ok "a list written: it is told to read the tree again and which list, the list said" '[ "$RC" = 0 ] && [ "$(cat "$T/wrote")" = docs/process/X/refs.json ] && [ "$(cat "$T/word")" = "go again" ] && case $OUT in *"written: docs/process/X/refs.json"*) true ;; *) false ;; esac'
steps '1 check md-size'
ok "a red: it is told nothing, and no step after it runs" '[ "$RC" != 0 ] && [ ! -s "$T/word" ] && [ "$ASKED" = "$QUICK" ]'
steps '1 check audit-register' BUILDER_AUDIT_REGISTER=1
ok "the audit register's, on its knob: the same" '[ "$RC" != 0 ] && [ "${ASKED%rust test*}" = "$ASKED" ] && stops'
steps '2 check process-idents'
ok "a usage exit of an older binary is skipped, and the builds run" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ] && ! stops'
}
case_feature_sets() {
  local T; scratch -p "$TOP" T
  q_world
# S164: a kept build without the tree's own edit of the feature sets' list refuses falsely, so its red is shown and not counted there alone
unasked() { case $OUT in *"feature-sets (above) does not count here"*) true ;; *) false ;; esac; }
FS="$Q/rust/gate/crates/checks/src/checks/guard_deps/feature_sets.rs"; mkdir -p "${FS%/*}"; echo a > "$FS"; echo a > "$Q/rust/gate/Cargo.toml"
g -C "$Q" add -A; g -C "$Q" commit -qm "a manifest and the list"; echo b > "$Q/rust/gate/Cargo.toml"
steps '1 check feature-sets'
ok "feature-sets' red, the list unedited: it counts" '[ "$RC" != 0 ] && stops && ! unasked'
echo b > "${FS%/*}/near.rs"; g -C "$Q" add -A; steps '1 check feature-sets'; g -C "$Q" rm -qf "${FS%/*}/near.rs"
ok "...nor does an edit beside the list spare it" '[ "$RC" != 0 ] && stops && ! unasked'
steps '2 check feature-sets'
ok "...a usage exit is skipped" '[ "$RC" = 0 ] && ! stops && ! unasked'
echo b > "$FS"; steps '1 check feature-sets'
ok "the list edited: the red shown and not counted" '[ "$RC" = 0 ] && ! stops && unasked && case $OUT in *"the check feature-sets red"*) true ;; *) false ;; esac'
mkdir -p "$T/kept"; g -C "$Q" rev-parse HEAD > "$T/kept/commit"; echo "$T/kept/karo-gate" > "$T/ran"
g -C "$Q" commit -qm "a base that changed the list" -- "$FS"; steps '1 check feature-sets'
ok "a base that changed the list since the build that ran: the same (S1971)" '[ "$RC" = 0 ] && ! stops && unasked'
g -C "$Q" rev-parse HEAD > "$T/kept/commit"; steps '1 check feature-sets'; rm "$T/ran"
ok "...and counted where that build holds the change" '[ "$RC" != 0 ] && stops && ! unasked'
g -C "$Q" reset -q --hard
}
case_scans() {
  local T; scratch -p "$TOP" T
  q_world
# S862: a make file's additions are held to their lists only where one moved, new to git or not
# Asserts CHECK_RUN_AT_LATEST_STAGE.make_lists_in_builder.
listed() { case ",$ASKED," in *",check make-lists,"*) true ;; *) false ;; esac; }
steps ''
ok "no make file moved: its lists are not asked" '[ "$RC" = 0 ] && ! listed'
echo "zz: ; true" > "$Q/scripts/make/zz-new.mk"; steps '1 check make-lists'
ok "a new make file: they are, and a red stops the run" '[ "$RC" != 0 ] && listed && stops'
steps '2 check make-lists'
ok "...a usage exit of an older binary is skipped" '[ "$RC" = 0 ] && listed && ! stops'
rm "$Q/scripts/make/zz-new.mk"
# 532 T88: would catch a verb added with no recipe met first at promotion, its lists asked for a make file alone
for moved in rust/gate/programs/rest/src/lib.rs rust/gate/src/tests/operations.rs rust/gate/crates/core/src/via_make.rs; do
  mkdir -p "$Q/${moved%/*}"; echo a > "$Q/$moved"; steps '1 check make-lists'
  ok "$moved moved and no make file: they are asked, and a red stops the run" '[ "$RC" != 0 ] && listed && stops'
  rm "$Q/$moved"
done
# S2352: would catch the disk asked again whether a make file moved, by a line put back to its two questions
ok "...and the disk is not asked for one: the tree already read says" \
   '! grep -q "check make-lists --delta.*ls-files\|ls-files.*check make-lists --delta" "$Q/scripts/make/builder-checks.mk"'
# S3315: would catch a new file with no merge rule met first at promotion, and the check started for work that adds none but of the known kinds
# Asserts CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder.
merges() { case ",$ASKED," in *",check merge-rules,"*) true ;; *) false ;; esac; }
for new in a.md a.rs a.sh a.jsonl scripts/make/zz-new.mk; do echo a > "$Q/$new"; done; steps ''
ok "new files of the kinds that are merged by kind: their rules are not asked" '[ "$RC" = 0 ] && ! merges'
rm "$Q/a.md" "$Q/a.rs" "$Q/a.sh" "$Q/a.jsonl" "$Q/scripts/make/zz-new.mk"
mkdir -p "$Q/scripts/gates"; echo a > "$Q/scripts/gates/zz-any.mk"; steps '1 check merge-rules'
ok "a new file of another kind: they are, and a red stops the run" '[ "$RC" != 0 ] && merges && stops'
steps '2 check merge-rules'
ok "...a usage exit of an older binary is skipped" '[ "$RC" = 0 ] && merges && ! stops'
MR="$Q/rust/gate/crates/core/src/merge_rules.rs"; mkdir -p "${MR%/*}"; echo a > "$MR"; g -C "$Q" add -A; g -C "$Q" commit -qm "the rules"
echo b > "$MR"; echo a > "$Q/zz.bin"; steps '1 check merge-rules'
ok "the rules' own code edited: the red shown and not counted" '[ "$RC" = 0 ] && ! stops && case $OUT in *"merge-rules (above) does not count here"*) true ;; *) false ;; esac'
rm "$Q/zz.bin"; g -C "$Q" checkout -q -- "$MR"
# S3498: would catch a suite on no roster, or a pipe into grep, met first at promotion (r812, r813, r815), and the two asked of work that
# changes nothing under tests/ or scripts/
# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
scans() { case ",$ASKED," in *",check pipe-race,"*) true ;; *) false ;; esac; }
stray() { case $OUT in *"SUITE ON NO ROSTER: test-zz-stray.sh"*) true ;; *) false ;; esac; }
echo a > "$Q/zz.md"; steps ''
ok "nothing under tests/ or scripts/ changed: neither scan" '[ "$RC" = 0 ] && ! scans'
rm "$Q/zz.md"; mkdir -p "$Q/tests/hooks" "$Q/scripts/hooks/lib"; cp "$SRC/tests/hooks/hookrun.sh" "$Q/tests/hooks/"; cp "$SRC/scripts/hooks/lib/engines.sh" "$Q/scripts/hooks/lib/"
printf '#!/bin/sh\n' > "$Q/scripts/hooks/karo-guard.sh"; chmod +x "$Q/scripts/hooks/karo-guard.sh"   # the suites step's own, asked since tests/ changed
mkdir -p "$Q/.settings/project"; printf '[lists]\npush-gates = []\ngated-route-gates = []\n' > "$Q/.settings/project/names.toml"
printf '#!/bin/sh\n' > "$Q/tests/hooks/test-zz-stray.sh"; steps ''
ok "a new suite on no roster: named, and nothing compiled" '[ "$RC" != 0 ] && scans && stray && stops'
rm "$Q/tests/hooks/test-zz-stray.sh"; printf '#!/bin/sh\n' > "$Q/tests/hooks/test-karo-hook.sh"; steps ''
ok "...one the roster names passes" '[ "$RC" = 0 ] && scans && ! stray'
steps '1 check pipe-race'
ok "a pipe-race red stops the run" '[ "$RC" != 0 ] && scans && stops'
# would catch a tree that mends pipe-race refused by a kept build without the mend, and the roster's red let through with it
PR="$Q/rust/gate/crates/checks/src/checks/pipe_race.rs"; mkdir -p "${PR%/*}"; echo a > "$PR"; g -C "$Q" add "$PR"
passed_over() { case $OUT in *"pipe-race (above) does not count here"*) true ;; *) false ;; esac; }
steps '1 check pipe-race'
ok "...but where the tree changed that check: shown and not counted" '[ "$RC" = 0 ] && scans && ! stops && passed_over'
printf '#!/bin/sh\n' > "$Q/tests/hooks/test-zz-stray.sh"; steps '1 check pipe-race'
ok "...a suite on no roster still stops it" '[ "$RC" != 0 ] && stray && stops && passed_over'
g -C "$Q" rm -qf "$PR"
rm -r "$Q/tests" "$Q/scripts/hooks" "$Q/.settings/project"
steps '1 rust test' BUILDER_LINT=1
ok "a test's red: the step after it still runs" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT,rust lint" ] && ! stops'
# S3530: would catch either scan met first at promotion (check-5083, check-5131), and one asked where nothing it reads changed
# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
signals() { case ",$ASKED," in *",check tool-signals,"*) true ;; *) false ;; esac; }
tooling() { case ",$ASKED," in *",check rust-tooling,"*) true ;; *) false ;; esac; }
echo a > "$Q/zz.md"; steps ''
ok "a document alone: neither tool-signals nor rust-tooling" '[ "$RC" = 0 ] && ! signals && ! tooling'
rm "$Q/zz.md"; echo a > "$Q/zz.py"; g -C "$Q" add zz.py; steps '1 check rust-tooling'
ok "a Python file: rust-tooling alone, and its red stops the run" '[ "$RC" != 0 ] && tooling && ! signals && stops'
g -C "$Q" rm -qf zz.py; mkdir -p "$Q/.claude"; echo a > "$Q/.claude/settings.json"; g -C "$Q" add .claude; steps '1 check tool-signals'
ok "the hooks' settings: tool-signals alone, and its red stops the run" '[ "$RC" != 0 ] && signals && ! tooling && stops'
g -C "$Q" rm -qf .claude/settings.json
for own in tool_signals:tool-signals rust_tooling:rust-tooling; do
  F="$Q/rust/gate/crates/checks/src/checks/${own%:*}.rs"; mkdir -p "${F%/*}"; echo a > "$F"; g -C "$Q" add "$F"; steps "1 check ${own#*:}"
  ok "the tree changed ${own#*:}: its red shown and not counted" '[ "$RC" = 0 ] && ! stops && case $OUT in *"${own#*:} (above) does not count here"*) true ;; *) false ;; esac'
  g -C "$Q" rm -qf "$F"
done

}
case_runner() {
  local T; scratch -p "$TOP" T
  q_world
# S2502: the test run tells a change of comments itself, so it is started on the build there is, named to it alone. Would catch one that
# compiles or waits for a tool first, the tree's own build refused to a builder who asks for it, and a red that hides which build judged.
older() { case $OUT in *"is a build without what this tree"*) true ;; *) false ;; esac; }
echo "$T/some/karo-rust" > "$T/ran"; steps ''
ok "the test run is handed the build that answers" '[ "$RC" = 0 ] && [ "$(cat "$T/runner")" = "$T/some/karo-rust" ]'
steps '' KARO_GATE_OWN_BUILD=1
ok "...but where the tree's own is asked for" '[ "$RC" = 0 ] && [ "$(cat "$T/runner")" = none ]'
steps '1 rust test'
ok "a red of a program this tree has not changed says nothing of its build" '[ "$RC" != 0 ] && ! older'
mkdir -p "$Q/rust/gate/crates/rustc"; echo a > "$Q/rust/gate/crates/rustc/new.rs"; g -C "$Q" add -A; steps '1 rust test'
ok "...and of one it has changed, that the build lacks the change" '[ "$RC" != 0 ] && older'
g -C "$Q" rm -qf rust/gate/crates/rustc/new.rs; rm "$T/ran"
}
case_greens() {
  local T; scratch -p "$TOP" T
  q_world
# 516 T01: each green is kept for the hand-in, which asks nothing again: the tree it read and its crates; a red keeps none
GREEN=$(g -C "$Q" rev-parse --absolute-git-dir)/builder-green
rm -f "$GREEN"; steps '1 check md-size'
ok "a red keeps no green" '[ "$RC" != 0 ] && [ ! -e "$GREEN" ]'
steps ''
ok "a green is kept with its tree and its crates" '[ "$RC" = 0 ] && [ "$(cat "$GREEN")" = "$(cd "$Q" && scripts/gates/builder-green.sh tree) rust/gate" ]'
# S1319: a second run records its green just as the first moves its own into place. Would catch one name for both, the first's mv finding none.
MV="$T/mv-shim"; mkdir -p "$MV"
printf '#!/usr/bin/env bash\n[ -n "${IN:-}" ] || IN=1 scripts/gates/builder-green.sh record "$BEGAN" two\nexec %s "$@"\n' "$(command -v mv)" > "$MV/mv"; chmod +x "$MV/mv"
rm -f "$GREEN"; BEGAN=$(cd "$Q" && scripts/gates/builder-green.sh tree)
OUT=$(cd "$Q" && BEGAN=$BEGAN PATH="$MV:$PATH" scripts/gates/builder-green.sh record "$BEGAN" one 2>&1); RC=$?
ok "two greens recorded at once: neither fails" '[ "$RC" = 0 ] && case $OUT in *mv:*) false ;; *) true ;; esac && [ "$(tail -1 "$GREEN")" = "$BEGAN one" ]'
# S1831: a plan section written while the tests run. Would catch a green of the code lost for it, and one kept over code that moved.
# Asserts CHECK_RUN_AT_LATEST_STAGE.documents_moved_keep_green.
AGAIN="check md-size,check process-idents"; mkdir -p "$Q/specs" "$Q/rust"   # rust/: the code that moves, below
kept_now() { [ "$(tail -1 "$GREEN")" = "$(cd "$Q" && scripts/gates/builder-green.sh tree) rust/gate" ]; }
rm -f "$GREEN"; echo '[ "$step" != "rust test" ] || echo a >> specs/plan.md' > "$T/during"; steps ''
ok "a document moved while the tests ran: the quick checks asked again, the crate not, and the green is of what stands" \
   '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT,$AGAIN" ] && kept_now'
rm -f "$GREEN"; echo 'case "$step" in "rust test") echo a >> specs/plan.md; echo "1 check md-size" > "'"$T"'/exits" ;; esac' > "$T/during"; steps ''
ok "a red in the document then: red, the crate keeping its own green" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT,$AGAIN" ] && [ "$(sed "s/^[0-9a-f]* //" "$GREEN")" = "--tests rust/gate" ]'
rm -f "$GREEN"; echo 'case "$step" in "rust test" | "check md-size") echo a >> specs/plan.md ;; esac' > "$T/during"; steps ''
ok "a document that never stands still: red after three more looks" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT,$AGAIN,$AGAIN,$AGAIN" ] && case $OUT in *"once the files stand still"*) true ;; *) false ;; esac'
rm -f "$GREEN"; echo '[ "$step" != "rust test" ] || echo a >> rust/new.rs' > "$T/during"; steps ''
ok "code that moved: red, nothing asked again and no green" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ] && [ ! -e "$GREEN" ]'
rm -f "$T/during" "$Q/rust/new.rs" "$Q/specs/plan.md"
rm -f "$T/steps" "$T/read"; run "$Q" builder-checks; ASKED=$(asked)
ok "no crate named: the quick checks, nothing compiled, said, and a green naming none" \
   '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK" ] && case $OUT in *"nothing was compiled or tested"*) true ;; *) false ;; esac && [ "$(tail -1 "$GREEN" | wc -w)" = 1 ]'
ok "...the two checks alone reading the tree" '[ "$(wc -l < "$T/read")" = 2 ]'
# S2230: a green that still stands is said and nothing runs. Would catch a run of every check for a task's own section, or one left out.
# Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
again() { rm -f "$T/steps"; run "$Q" builder-checks "$@"; }
none_ran() { [ "$RC" = 0 ] && [ ! -e "$T/steps" ] && case $OUT in *"still stands"*) true ;; *) false ;; esac; }
OWN="$Q/specs/open/standalone-tasks/S1.md"; mkdir -p "${OWN%/*}"; printf -- '---\nid: S1\n---\na\n' > "$OWN"
again; ok "a task filed since: none runs" 'none_ran'
again; ok "nothing moved since: none runs" 'none_ran'
echo b >> "$OWN"; again; ok "the text of a standalone task's own file moved: none runs, and the green is of what stands" \
   'none_ran && [ "$(tail -1 "$GREEN")" = "$(cd "$Q" && scripts/gates/builder-green.sh tree) " ]'
again LAST_RUN_OK="a look at it"; ok "a stated reason runs them" '[ "$RC" = 0 ] && [ -e "$T/steps" ]'
# S2286: the tree is read once for a green that stands, and twice, before and after, for checks that run
reads() { sed 's/^tree() ($/&\n  echo read >> "$READS"/' "$SRC/scripts/gates/builder-green.sh" > "$Q/scripts/gates/builder-green.sh"; }
cp "$Q/scripts/gates/builder-green.sh" "$T/green.sh"; reads; export READS="$T/reads"; again; rm -f "$READS"
rm -f "$T/told"; again; ok "the tree is read once where the green stands" 'none_ran && [ "$(wc -l < "$READS")" = 1 ]'
ok "...and that reading is told to the event log" '[ "$(wc -l < "$T/told")" = 1 ] && grep -q -- "--make builder-checks green-tree:" "$T/told"'
rm -f "$READS"; echo c > "$Q/docs.md"; again; ok "...and twice where the checks run" '[ -e "$T/steps" ] && [ "$(wc -l < "$READS")" = 2 ]'
rm "$Q/docs.md"; cp "$T/green.sh" "$Q/scripts/gates/builder-green.sh"; unset READS; again
echo c > "$Q/docs.md"; again; ok "another document moved: the checks run" '[ "$RC" = 0 ] && [ -e "$T/steps" ]'
rm -r "$Q/specs/open" "$Q/docs.md"; again
rm -f "$GREEN"; echo '1 rust cover' > "$T/exits"; run "$Q" crate-checks CRATE=rust/gate
ok "a make crate-checks red keeps no green" '[ "$RC" != 0 ] && [ ! -e "$GREEN" ]'
: > "$T/exits"; run "$Q" crate-checks CRATE=rust/gate
ok "its green is kept as one of the crates' tests alone" '[ "$RC" = 0 ] && case "$(cat "$GREEN")" in *" --tests rust/gate") true ;; *) false ;; esac'
rm -f "$GREEN"; echo '[ "$step" != "rust cover" ] || echo a >> specs/plan.md' > "$T/during"; run "$Q" crate-checks CRATE=rust/gate; rm -f "$T/during" "$Q/specs/plan.md"
ok "...and stands where a document moved while it ran" '[ "$RC" = 0 ] && case "$(cat "$GREEN")" in *" --tests rust/gate") true ;; *) false ;; esac'

}
case_suites() {
  local T; scratch -p "$TOP" T
  q_world
echo "case 10b: a changed guard's own suite runs last, and a red one is red (535 T07)"
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
mkdir -p "$Q/scripts/hooks/lib" "$Q/tests/hooks" "$Q/.settings/project"; cp "$SRC/tests/hooks/hookrun.sh" "$Q/tests/hooks/"; cp "$SRC/scripts/hooks/lib/engines.sh" "$Q/scripts/hooks/lib/"
printf '[lists]\npush-gates = []\ngated-route-gates = []\n' > "$Q/.settings/project/names.toml"
printf '#!/usr/bin/env bash\necho "guard $1" >> "%s/steps"\n[ "$(git cat-file -t "$3")" = tree ] || exit 9\nexit "$(cat "%s/suites" 2>/dev/null || echo 0)"\n' "$T" "$T" > "$Q/scripts/hooks/karo-guard.sh"
chmod +x "$Q/scripts/hooks/karo-guard.sh"; : > "$T/exits"; steps ''
suited() { # the scans of a change under scripts/ run too, each left out of the comparison
  local a=$ASKED k; for k in merge-rules pipe-race tool-signals rust-tooling; do a=${a/,check $k/}; done
  [ "$a" = "$QUICK,$BUILT$1" ]
}
ok "asked once the crates are green, and the green kept" '[ "$RC" = 0 ] && suited ",guard suites" && [ -s "$GREEN" ]'
echo 1 > "$T/suites"; rm -f "$GREEN"; steps ''
ok "a red suite: red, and no green" '[ "$RC" != 0 ] && suited ",guard suites" && [ ! -e "$GREEN" ]'
steps '1 rust test'
ok "a red crate: no suite is run" '[ "$RC" != 0 ] && suited ""'
rm -rf "$T/suites" "$Q/tests" "$Q/scripts/hooks" "$Q/.settings/project"; : > "$T/exits"

}
case_conflict() {
  local T; scratch -p "$TOP" T
  q_world
echo "case 11: a conflict with staging is told before anything compiles (scripts/gates/meets-staging.sh)"
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused.
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.silence_refused.
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.unaskable_goes_on.
told() { case $OUT in *"the conflict"*) true ;; *) false ;; esac; }
echo 3 > "$T/meets"; steps ''
ok "make builder-checks refuses it beside the quick checks, nothing compiled" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && told && stops'
rm -f "$T/met" "$T/hand-asked"; run "$Q" builder-checks
ok "a run with no CRATE= is not asked" '[ "$RC" = 0 ] && [ ! -e "$T/met" ]'
ok "...but is asked the hand-in's questions" '[ "$(cat "$T/hand-asked")" = "meets-staging asks" ]'
# S3518: would catch a fault the hand-in would refuse told and then compiled past, or let by with a reason given for a conflict
echo 0 > "$T/meets"; echo 3 > "$T/hand"; steps '' STAGING_CONFLICT_OK="measuring it first"; rm "$T/hand"; echo 3 > "$T/meets"
ok "what the hand-in would refuse stops it too, nothing compiled, a conflict's reason no answer to it" \
   '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && stops && case $OUT in *"the hand-in'"'"'s questions"*) true ;; *) false ;; esac'
steps '' STAGING_CONFLICT_OK=one
ok "an escape of one word is no reason" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && case $OUT in *"two words or more"*) true ;; *) false ;; esac'
steps '' STAGING_CONFLICT_OK="measuring it first"
ok "a stated reason goes on" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ]'
for red in 1 2; do
  echo "$red" > "$T/meets"; steps ''
  ok "exit $red is no answer: one line, and the checks go on" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ] && [ "$(grep -c "not asked whether" <<< "$OUT")" = 1 ]'
done
echo 124 > "$T/meets"; steps ''
ok "no answer in its time is a refusal, which says what the time went to" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ] && case $OUT in *"not answered in 10 s. The time went to: starting the program "*" s, a slow step "*" s"*"the coordinating session must look"*) true ;; *) false ;; esac'
# S3567: would catch questions passed over with nothing to say where their seconds went
echo 0 > "$T/meets"; echo 124 > "$T/hand"; steps ''; rm "$T/hand"
ok "the hand-in's questions out of time go on, and say what the time went to" '[ "$RC" = 0 ] && case $OUT in *"questions were not answered in 10 s, the checks go on. The time went to: starting the program "*" s, a slow question "*" s"*) true ;; *) false ;; esac'
for target in rust-test crate-checks; do
  echo 3 > "$T/meets"; rm -f "$T/met" "$T/steps"; run "$Q" "$target" CRATE=rust/gate
  ok "make $target refuses it too, nothing compiled" '[ "$RC" != 0 ] && told && [ ! -e "$T/steps" ] && [ "$(cat "$T/met")" = "meets-staging compile" ]'
  rm -f "$T/met"; run "$Q" "$target" CRATE=rust/gate STAGING_CONFLICT_OK="measuring it first"
  ok "...and goes on for a stated reason" '[ "$RC" = 0 ] && ! told && [ ! -e "$T/met" ] && [ -s "$T/steps" ]'
  echo 0 > "$T/meets"; rm -f "$T/steps"; run "$Q" "$target" CRATE=rust/gate
  ok "...and past what is only told" '[ "$RC" = 0 ] && told && [ -s "$T/steps" ]'
done
# S2433: would catch a compile made after a stop that owes none, the quick checks lost with it, a reason that no longer compiles, and the
# question asked of a tree with no stop
# Asserts CONFLICT_ASKED_BEFORE_COMPILE.documents_told.
echo 4 > "$T/meets"; rm -f "$T/met"; steps ''
ok "with no stop the tree is not asked whether its hand-in owes a compile" '[ "$RC" = 0 ] && ! grep -q settled "$T/met" && [ "$ASKED" = "$QUICK,$BUILT" ]'
mkdir -p "$Q/.git/karo-hand-in"; : > "$Q/.git/karo-hand-in/t.left"; steps ''
ok "a stop that owes no compile: the quick checks alone, green" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK" ] && told'
steps '' LAST_RUN_OK="testing it on the tip"
ok "...and a stated reason compiles" '[ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ]'
steps '1 check md-size'
ok "...a red among the quick checks is red still" '[ "$RC" != 0 ] && [ "$ASKED" = "$QUICK" ]'
echo 2 > "$T/meets"; rm -f "$T/met"; steps ''
ok "one that no build can say owes none: the crate is compiled" '[[ $(head -n 1 "$T/met") = *settled ]] && [ "$RC" = 0 ] && [ "$ASKED" = "$QUICK,$BUILT" ]'
echo 124 > "$T/meets"; steps ''
ok "no answer in its time is said, and no word that none is owed" 'case $OUT in *"not answered in 10 s whether the stopped hand-in asks a compile"*) true ;; *) false ;; esac'
rm -rf "$Q/.git/karo-hand-in"
# the copy kept with develop's tools build answers a linked tree of the repository it serves, the tree's own launcher not started (S8: its
# look for a build that fits took 7 to 10 s of the 10); would catch it asked for another repository's tree, or a store with no build waited on
K="$T/kept/good"; mkdir -p "$K/scripts/gates"; g -C "$Q" worktree add -q --detach "$T/linked"
printf '#!/usr/bin/env bash\necho "the kept copy, $1 $2 in ${PWD##*/}"\nexit 3\n' > "$K/scripts/gates/karo-gate.sh"
printf '#!/bin/sh\n' > "$K/karo-gate"; chmod +x "$K/karo-gate" "$K/scripts/gates/karo-gate.sh"; echo 3 > "$T/meets"
asks() { # <the tree asked> <the checkout the kept copy serves>
  echo "$2" > "$K/main-checkout"; rm -f "$T/met"; KARO_TOOLS_DIR="$T/kept" run "$1" rust-test CRATE=rust/gate
}
asks "$T/linked" "$Q"
ok "the kept copy answers its repository's linked tree" '[ "$RC" != 0 ] && [ ! -e "$T/met" ] && case $OUT in *"the kept copy, meets-staging compile in linked"*) true ;; *) false ;; esac'
asks "$T/linked" "$T/another"
ok "...and not another repository's, whose own launcher does" '[ "$RC" != 0 ] && told && [ -e "$T/met" ]'
rm "$K/karo-gate"; asks "$T/linked" "$Q"
ok "...nor with no build in it" '[ "$RC" != 0 ] && told && [ -e "$T/met" ]'
# what the ask writes stands in memory and is gone after it, none of it in the repository (S121: each file it made on a busy disk waited for
# what was being synced there); would catch an object or an index written in the repository, scratch left behind, and memory's directory filled
printf '#!/bin/sh\n' > "$K/karo-gate"; chmod +x "$K/karo-gate"
cat > "$K/scripts/gates/karo-gate.sh" <<EOF
#!/usr/bin/env bash
echo "\$TMPDIR" > "$T/where"; echo "written by the ask \$TMPDIR" | git hash-object -w --stdin > "$T/object"
git cat-file -e "\$(cat "$T/object")" && git cat-file -e HEAD && echo "read, locks \${GIT_OPTIONAL_LOCKS:-1}" >> "$T/where"
EOF
left() { git -C "$Q" cat-file -e "$(cat "$T/object")" 2>/dev/null || [ -e "$(head -n 1 "$T/where")" ]; }
asks "$T/linked" "$Q"
ok "the ask writes in memory, and leaves nothing" '[ "$RC" = 0 ] && [[ $(tr "\n" " " < "$T/where") = "/dev/shm/karo-meets."*" read, locks 0 " ]] && ! left'
mkdir -p "$T/full"; printf '#!/bin/sh\nprintf "Avail\\n  100\\n"\n' > "$T/full/df"; chmod +x "$T/full/df"
PATH="$T/full:$PATH" asks "$T/linked" "$Q"
ok "...and on the disk where memory has no room, leaving nothing there either" '[ "$RC" = 0 ] && [[ $(tr "\n" " " < "$T/where") = *"/karo-meets."*" read, locks 0 " && $(cat "$T/where") != /dev/shm/* ]] && ! left'
g -C "$Q" worktree remove --force "$T/linked"
rm -f "$T/meets"
}
case_number() {
  local T; scratch -p "$TOP" T
echo "case: a feature's number is asked of the one lookup (498 T05): found-list, found-close and use-feature in the new layout"
N="$T/number"; mkdir -p "$N/scripts/gates"; makefile_copy "$SRC" "$N"
cat > "$N/scripts/gates/karo-gate.sh" <<EOF
#!/usr/bin/env bash
case "\$1" in
  find) [ "\$2" = 140 ] || { echo "find: no feature \$2" >&2; exit 3; }; echo specs/open/features/140-x ;;
  record | check) echo "\$*" >> "$T/calls" ;;
esac
EOF
chmod +x "$N/scripts/gates/karo-gate.sh"; g init -q "$N"
rm -f "$T/calls"; run "$N" found-list F=140
ok "found-list reads the feature where it stands" '[ "$RC" = 0 ] && grep -qx "record found list --feature specs/open/features/140-x" "$T/calls"'
rm -f "$T/calls"; run "$N" found-close F=140 ROWS=3 TASK=T61
ok "found-close closes its rows there" '[ "$RC" = 0 ] && grep -qx "record found close --feature specs/open/features/140-x --rows 3 --task T61" "$T/calls"'
run "$N" use-feature F=140
ok "use-feature points at it, SPECIFY_FEATURE its bare name" '[ "$RC" = 0 ] && grep -qF "\"specs/open/features/140-x\"" "$N/.tooling/feature.json" && case $OUT in *"export SPECIFY_FEATURE=140-x") true ;; *) false ;; esac'
rm -f "$T/calls"; cp "$N/.tooling/feature.json" "$T/pointer"
for t in found-list "found-close ROWS=3 TASK=T61" use-feature; do
  run "$N" $t F=141
  ok "$t of a number no feature has: refused with the lookup's words" '[ "$RC" != 0 ] && [ ! -e "$T/calls" ] && case $OUT in *"find: no feature 141"*) true ;; *) false ;; esac'
done
ok "...the pointer left as it was" 'cmp -s "$N/.tooling/feature.json" "$T/pointer"'

}
CASES=(case_guard case_hand_in case_project case_own_task case_builds case_names case_process_idents case_quick case_feature_sets case_scans case_runner case_greens case_suites case_conflict case_number)
# seconds of each at a load of 25 (2027-01-01, KARO_SUITE_CASES). Declared always: under set -u parts.sh reading one not declared runs no case
declare -A WEIGHT=([case_scans]=30 [case_process_idents]=24 [case_quick]=22 [case_greens]=19 [case_conflict]=19 [case_feature_sets]=10 [case_runner]=8 [case_suites]=6 [case_project]=5 [case_hand_in]=4 [case_builds]=3 [case_own_task]=3 [case_names]=2 [case_number]=1 [case_guard]=1)
run_parts 8
echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
