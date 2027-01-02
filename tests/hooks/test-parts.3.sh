#!/usr/bin/env bash
# test-parts.3.sh - the third shard of parts.sh's suite (feature 451 T281): THE RENDERED GUARD MESSAGES, A TREE AT A TIME. The real
# `make hooks-test` and `make guard-messages` recipes run in a fixture repository of stub guards with a second worktree beside its
# main one, as two builders' trees sit beside each other under the checkout's `.worktrees/` (where they stand is no matter here: each
# tree's store is its own git directory's). The store of rendered messages lay in the git COMMON directory,
# so (a) one tree's run replaced another's renderings - `make guard-messages` then said nothing was owed for the wording that tree's
# own red hooks-test had just named - and (b) a tree's check went red on the wordings of a guard only the other tree holds (both seen
# 2026-11-26, both reproduced here on the code before the fix). The suites' stamps STAY shared (a fresh worktree reran 5 suites of 46
# where it had rerun all: 83 s against 151 s, 2026-10-12), so two more cases hold the fix to them: a fresh tree still skips every suite
# and ends with its store filled, and a tree skipping on another tree's stamp reads the rendering at THAT key, never its own stale one.
set -u
unset KARO_SUITE_CASES   # the runner's, for a suite's own parts: those that the cases here run are none (S3366)
# run always as under a lane fix-up's attempt that keeps hooks, its red attempt the same (470 T117): the fixture's recipes must not see it
export KARO_LANE_ATTEMPT=lane-1-1 KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks"
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(cd "$HERE/../.." && pwd)"
. "$HERE/seen.sh"; . "$HERE/makefile.sh"; . "$HERE/hooks-pick.sh"
PASS=0 FAIL=0
check() { if eval "$2"; then PASS=$((PASS + 1)); echo "ok    $1"; else FAIL=$((FAIL + 1)); echo "FAIL: $1"; fi; }
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch SUITE
trap 'rm -rf "$SUITE"' EXIT
. "$HERE/parts.sh"  # the cases side by side, each in a world of its own (534 T38)
# a case of a message rule that develop's kept guard does not hold yet: promotion's check tree compiles none, so where the guard that answered is
# of other code than the tree's, a miss is left to the crate's own tests (rust/guard/src/suite_tools/messages/tests.rs), and said (as S3071's)
check_new() { if eval "$2" > "$D/new-said"; then PASS=$((PASS + 1)); echo "ok    $1"; elif [ -e "$SUITE/other-guard" ]; then echo "left: $1: the kept guard, of other code than this tree's, answered"; else FAIL=$((FAIL + 1)); cat "$D/new-said"; echo "FAIL: $1"; fi; }
# the guard the cases ask, named once for them all
BIN=$(KARO_SUITE_OTHER="$SUITE/other-guard" KARO_GUARD_PRINT_FRESH=1 "$ROOT/scripts/hooks/karo-guard.sh" < /dev/null 2> "$SUITE/guard-fresh")
# no fresh binary, no fixture (451 T449): a wrapper exec'ing an empty path failed 14 cases for a cause none named
[ -n "$BIN" ] || { echo "hooks-test: the guard does not build - $(head -1 "$SUITE/guard-fresh")" >&2; exit 1; }
stub() { printf '#!/bin/sh\nexit 0\n' > "$1"; chmod +x "$1"; }
# a stub guard's suite: it counts its run and renders one refusal, the wording its own. The check names a wording past its
# budget alone (534 T03), so each is padded past it by LONG and what is named shows which renderings were judged; PAD= renders a short one
LONG=" $(printf 'word %.0s' $(seq 400))"
suite() { # <tree> <guard, as its messages name it> <wording>
  cat > "$1/tests/hooks/test-$2.sh" <<EOF
#!/bin/sh
r=\$(cd "\$(dirname "\$0")/../.." && pwd); echo "ran \${KARO_GATE_FRESH:-}" >> "$D/ran/\${r##*/}-$2"
mkdir -p "\$KARO_MESSAGE_CORPUS"
printf '{"guard":"$2","event":"PreToolUse","kind":"refuse","text":"$3${PAD-$LONG}"}\n' >> "\$KARO_MESSAGE_CORPUS/messages.jsonl"
EOF
  chmod +x "$1/tests/hooks/test-$2.sh"
}
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# world: the fixture repository A for the one case that asks, no suite of it run yet, ended by `gone_world`
world() {
scratch -p "$SUITE" D; A="$D/a"; B="$D/b"
# The roster's every name costs a run some dozen processes and its suite's own run, so it holds the fewest that the cases need (535 T05: eight,
# where fifteen stood): a gate the settings name, one the recipe names, the gate it calls, two scripts, a guard and the two the recipe always asks for
GATES="review-gate entry-gate karo-gate"
OTHERS="land-tooling state-sync"
N=9   # their suites and the user-level self-test
mkdir -p "$A/scripts/hooks" "$A/scripts/gates" "$A/tests/hooks" "$A/.settings" "$A/.tooling/logs"
git -C "$A" init -q -b main
for g in $GATES; do stub "$A/scripts/gates/$g.sh"; done
for g in $OTHERS; do stub "$A/scripts/$g.sh"; done
# the gate's launcher answers `stamp` as the real one does, its key every script's content, and does nothing else but write down what it is asked; it stands outside the tree, for a launcher that
# names the suites' folder counts as a reader of them all, and its own suite then runs at each edit of one
printf '#!/bin/sh\necho "$*" >> "$(dirname "$0")/stamp-calls"; cd "$(git rev-parse --show-toplevel)" || exit 1\nk=$(cat scripts/*.sh scripts/*/*.sh tests/hooks/*.sh | sha256sum | cut -c1-16)\ncase "$1 $2" in "stamp --key") echo "$k" ;; "stamp --write") [ "$#" -lt 4 ] || [ "$4" = "$k" ] || exit 1; [ ! -d .git ] || echo "$k" > .git/area-stamp ;; esac\nexit 0\n' > "$D/gate"; chmod +x "$D/gate"
printf '#!/bin/sh\nexec "%s/gate" "$@"\n' "$D" > "$A/scripts/gates/karo-gate.sh"
stub "$A/tests/hooks/parts.sh"; stub "$A/scripts/hooks/fx-hooks.sh"
# the project's gates are on the roster by its settings' names: the tree's own reader, so that the names read are its own settings'
mkdir -p "$A/scripts/hooks/lib" && printf '. "%s/scripts/hooks/lib/engines.sh"\n' "$ROOT" > "$A/scripts/hooks/lib/engines.sh"
# the guard's binary is the real one, asked in the FIXTURE's tree (a suite's key is its own files' there); the gate's launcher does nothing
# asked for the fresh binary, the real launcher answers the first run alone: its answer is the same each time, and the launcher's own suite tests it
printf '#!/bin/sh\n[ -z "$KARO_GUARD_PRINT_FRESH" ] || { [ ! -e "'"$D"'/asked" ] || { echo "'"$BIN"'"; exit; }; : > "'"$D"'/asked"; exec env -u KARO_SUITE_OTHER "%s/scripts/hooks/karo-guard.sh" "$@"; }\nKARO_GUARD_TREE=$(cd "$(dirname "$0")/../.." && pwd) exec "%s" "$@"\n' "$ROOT" "$BIN" > "$A/scripts/hooks/karo-guard.sh"
chmod +x "$A/scripts/hooks/karo-guard.sh"
# (KARO_SUITE_OTHER unset there: a kept guard older than the real tree would leave the stamps this file is about unwritten)
cp "$HERE/hookrun.sh" "$HERE/hooks-pick.sh" "$A/tests/hooks/"
# A SUITE CANNOT WRITE IN ITS REPOSITORY (S3724), the fixture's either: each counts its runs in $D/ran, by its tree's name, and what another process does
# to the tree while a suite runs is done by one: the suite leaves its line in $D/hand, and the loop here, outside the suite's namespace, runs it
mkdir "$D/ran"
( while [ -d "$D/ran" ]; do [ ! -e "$D/hand" ] || { sh "$D/hand"; rm -f "$D/hand"; }; sleep 0.05; done ) > /dev/null 2>&1 &
HAND=$!
by_hand='by_hand() { echo "$1" > "'"$D"'/hand.new"; mv "'"$D"'/hand.new" "'"$D"'/hand"; n=0; while [ -e "'"$D"'/hand" ] && [ "$n" -lt 400 ]; do sleep 0.05; n=$((n + 1)); done; }
r=$(cd "$(dirname "$0")/../.." && pwd)'
for g in $GATES $OTHERS karo-guard parts; do suite "$A" "$g" "the wording of $g"; done
suite "$A" fx-hooks "the old wording of fx"
printf 'key\tverdict\tchars\tguard\tkind\tby\tover\thead\n' > "$A/.tooling/logs/guard-messages.tsv"
# the user-level self-test is a stub in the fixture's own home, stamped as run, at the key the recipe computes: a part of `run_parts` has an empty home, and
# a run of one part the user's, so the count of suites held turned on how many parts ran (r843)
export HOME="$D/home"; mkdir -p "$HOME/.claude/hooks"; stub "$HOME/.claude/hooks/test-missing-program-hook.sh"; stub "$HOME/.claude/hooks/missing-program-hook.sh"
uk=$(cat "$HOME/.claude/hooks/test-missing-program-hook.sh" "$HOME/.claude/hooks/missing-program-hook.sh" 2>/dev/null | sha256sum | cut -c1-16)
mkdir -p "$A/.git/hooks-test" && printf '%s' "$uk" > "$A/.git/hooks-test/missing-program-hook"
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# THE MAKEFILE'S OWN PARSE STARTS THE GATE'S LAUNCHER BESIDE IT, to note the goal: a third of a run with every suite unchanged, and no case here asks
# for it (535 T23). So the first run reads the real Makefile, and the rest a copy of it, piece by piece, beside a launcher that does nothing
MK="$D/mk"; mkdir -p "$MK/scripts/gates"; makefile_copy "$ROOT" "$MK" || exit 1; stub "$MK/scripts/gates/karo-gate.sh"
MF="$ROOT/Makefile"
}
gone_world() { kill "$HAND" 2> /dev/null; wait "$HAND" 2> /dev/null; rm -rf "$D"; }
# the recipes, as a session's shell runs them: none of the outer run's make state, never every suite forced, and never the outer run's
# HOOKS_OWN - a `make hooks-test HOOKS_OWN=<rev>` exports it to every recipe, and the fixture has no such rev (464 T116: 8 passed, 16 failed) -
# nor the lane's attempt (470 T117): a fix-up's `make land` that keeps hooks exports KARO_LANE_ATTEMPT and KARO_KEPT_ACROSS to every
# suite, the fixture's first runs marked its suites green at that attempt and its later runs held them there unrun, so the changed
# wordings were never rendered (lane-168's fix-up r218, 2026-12-05 02:16Z: 10 failed, green alone). This suite runs under both (above).
# Nor the outer run's SUITE (484 T12): a `make hooks-test SUITE=<name>` leaves `SUITE=parts.3` in this shard's environment, and the
# fixture's `make guard-messages` then asked for that suite in a tree that has none (2 of 49 failed, green run alone).
mk() { ( cd "$1" && env -u MAKEFLAGS -u MAKELEVEL -u MFLAGS -u SUITE -u HOOKS_ALL -u HOOKS_OWN -u HOOKS_NAMED -u KARO_LANE_ATTEMPT -u KARO_KEPT_ACROSS make --no-print-directory -f "$MF" "${@:2}" 2>&1 ); }
runs() { if [ -f "$D/ran/${1##*/}-$2" ]; then wc -l < "$D/ran/${1##*/}-$2"; else echo 0; fi; }
# needed <key>: a wording of A recorded as needing its length, as `make guard-messages KEY=` has the guard record it (that form is run below)
needed() { ( cd "$A" && scripts/hooks/karo-guard.sh messages verdict "$A/.git/hooks-test/messages" "$A/.tooling/logs/guard-messages.tsv" "$1" PASS fixture "a fixture" ) > /dev/null; }
# WHAT THE RECIPE DECIDES IS ASKED OF ITS OWN FUNCTIONS (hooks-pick.sh, 535 T35), with no make and no suite run; a real run of each kind stays below.
# picks <tree> "<guard>.sh ..." [<variable>=<value>...]: what becomes of each, ` <guard>.sh=<way>` each into `ways`, and what the pick says into `out`.
# KARO_LANE_ATTEMPT and KARO_KEPT_ACROSS are set only where given; the tools are older ones than $O's code while $D/older stands
reached='' moved="a hook path changed"
picks() {
  local s b roster=$2 traced keys; local -x KARO_LANE_ATTEMPT='' KARO_KEPT_ACROSS=''
  root=$1 tools=$1 gitdir="$A/.git" all='' own='' named='' ways=''
  for s in "${@:3}"; do printf -v "${s%%=*}" %s "${s#*=}"; done
  scratch -p "$D" work; mkdir "$work/rendered"; [ "$1" != "${O:-}" ] || [ ! -e "$D/older" ] || : > "$work/other-build"
  tier_pick "$D/kept" > "$work/said" 2>&1 || { ways=" tier_pick failed"; cat "$work/said"; return 1; }
  out=$(cat "$work/said"); traced=$("$root/scripts/hooks/karo-guard.sh" trace fresh "$gitdir" "$root" $roster 2> /dev/null); keys=$("$root/scripts/hooks/karo-guard.sh" deps --keys $roster)
  for s in $roster; do b=$s; suite_way "$b" "test-$b" "test-$b"; ways="$ways $s=$way"; done
}
way_is() { [ "$ways" = " $1" ] || { echo "ways:$ways"; echo "$out"; false; }; }
# stamped <tree> <guard>.sh: a green of the suite at the tree's content, as hookrun.sh leaves it: its key on the stamp, its rendering beside
stamped() {
  local key; key=$("$1/scripts/hooks/karo-guard.sh" deps --keys "$2" | awk '{ print $2 }')
  cp "$A/.git/hooks-test/messages/$2.jsonl" "$A/.git/hooks-test/rendered/$2@$key.jsonl"; { echo "$key"; cat "$A/.git/hooks-test/$2"; } > "$D/stamp"; mv "$D/stamp" "$A/.git/hooks-test/$2"
}
# stamp_of [<variable>=<value>...]: for whom a run of such suites writes the hooks stamp, and the words said of it
stamp_of() {
  local s messages=0 unpicked=0 across=0 own=''; local -x KARO_LANE_ATTEMPT=''; scratch -p "$D" work
  for s in "$@"; do case $s in */*) : > "$work/${s#*/}" ;; *) printf -v "${s%%=*}" %s "${s#*=}" ;; esac; done
  messages_green() { return "$messages"; }; stamp_for; stamp_said; echo "$stamp: $said"
}
stamps() { grep '^stamp --write' "$D/stamp-calls"; : > "$D/stamp-calls"; }
stamps_are() { [ "$(stamps | sed -E 's/ [0-9a-f]{16}( |$)/ KEY\1/')" = "$1" ]; }
owed() { printf '%s\n' "$1" | grep -c "OVER BUDGET: $2 "; }

# recorded <what a first run said>: each wording of it recorded as needing its length, and the fixture committed
recorded() {
  local k
  for k in $(printf '%s\n' "$1" | sed -n 's/^GUARD MESSAGE .*, key \([0-9a-f]\{16\}\),.*/\1/p'); do needed "$k"; done
  git -C "$A" add -A; git -C "$A" -c user.name=t -c user.email=t@t commit -qm base
  : > "$D/stamp-calls"
}
# green_world: a world whose suites have all run green, its wordings recorded, for a case that asks what comes after. That first run is `case_trees`'s to
# ask, so here it reads the copy of the Makefile, with the guard's launcher, which the first asks for the fresh binary, already answered
green_world() { world; : > "$D/asked"; MF="$MK/Makefile"; recorded "$(mk "$A" hooks-test)"; }

case_trees() {
world
# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused
# S3718: A GUARD OWES NO SHELL SUITE ONLY WITH BOTH a Rust case table and a real start in the firing-log suite. Catches either half being dropped:
# ta has both, tb the table alone, tc the start alone.
R="$D/rc"; mkdir -p "$R/rust/guard/src/guards" "$R/tests/hooks"
echo 'const T: &[&str] = &["ta-hooks", "tb-hooks"];' > "$R/rust/guard/src/guards/case_tables.rs"
printf 'fires ta-hooks x\nfires tc-hooks x\n' > "$R/tests/hooks/test-guard-log.sh"
check "a guard goes without a suite only with both a case table and a real start" '[ "$(root=$R; for g in ta tb tc; do rust_cases $g-hooks.sh && printf "%s " $g; done)" = "ta " ]'

# the main tree's first run renders every suite; each wording is then recorded as needing its length
out=$(mk "$A" hooks-test)
MF="$MK/Makefile"
check "the fixture's first run is red on its over-long wordings alone" 'case $out in *"hooks-test FAILED: guard-messages"*) true ;; *) false ;; esac'
recorded "$out"
out=$(mk "$A" hooks-test HOOKS_JOBS=2 LAST_RUN_OK="a reason" KARO_LANE_ATTEMPT=lane-1-1)
check "recorded so, the main tree's run is green and skips every suite, a variable it reads and an escape taken" 'case $out in *"0 guard suites green, $N unchanged"*) true ;; *) echo "$out"; false ;; esac'
check "a run whose files held still stamps the area, and one at an attempt that keeps no suite stamps it for every reader" '[ -s "$A/.git/area-stamp" ] && stamps_are "stamp --write hooks KEY" && case $out in *"(hooks area stamped)"*) true ;; *) echo "$out"; false ;; esac'
# a variable the recipe does not read, meant to pick a suite, runs none (HOOKS_ONLY= ran all 96)
# Asserts HOOK_SUITES_RUN_BY_CHANGE.unread_variable_refused.
for v in HOOKS_ONLY=fx-hooks GUARD=fx-hooks; do
  rc=0; out=$(mk "$A" hooks-test "$v") || rc=$?
  check "hooks-test refuses ${v%%=*}=, no suite run" '[ "$rc" != 0 ] && case $out in *"it does not read ${v%%=*}=,"*"SUITE=<guard>"*) case $out in *"guard suites green"*) false ;; esac ;; *) echo "$out"; false ;; esac'
done
printf 'over:\n\t@$(MAKE) --no-print-directory -f "$(REAL)" hooks-test\n' > "$D/over.mk"
over() { ( cd "$A" && env -u MAKEFLAGS -u MAKELEVEL -u MFLAGS -u SUITE -u HOOKS_ALL -u HOOKS_OWN -u HOOKS_NAMED -u KARO_LANE_ATTEMPT -u KARO_KEPT_ACROSS make --no-print-directory -f "$D/over.mk" over REAL="$MF" "$@" 2>&1 ); }
out=$(over -n CRATE=x)   # (the recipe printed and not run: what it refuses, make itself settles)
check "... and under another make, that make's own variables" 'case $out in *"it does not read"*) echo "$out"; false ;; *"guard suites green"*) true ;; *) echo "$out"; false ;; esac'
rc=0; out=$(over HOOKS_ONLY=x) || rc=$?
check "... but no HOOKS_ name it does not read" '[ "$rc" != 0 ] && case $out in *"it does not read HOOKS_ONLY=,"*) true ;; *) echo "$out"; false ;; esac'
count=$(mk "$A" guard-messages | sed -n 's/^guard-messages: \([0-9]*\) wordings, each within.*/\1/p')
check_new "its store holds every wording" '[ "${count:-0}" -ge "$((N - 1))" ]'

# A FRESH TREE STILL SKIPS EVERY SUITE (the shared stamps, commit d7456c4c8d); that its store is filled all the same is asked of its first run, below
git -C "$A" worktree add -q --detach "$B" HEAD
ALL="entry-gate.sh fx-hooks.sh karo-gate.sh karo-guard.sh land-tooling.sh parts.sh review-gate.sh state-sync.sh"
picks "$B" "$ALL"
check "a fresh worktree of the same content runs no suite" 'way_is "$(echo "$ALL" | sed "s/ /=held /g")=held"'
# Asserts HOOK_SUITES_RUN_BY_CHANGE.affected_alone.
picks "$B" state-sync.sh all=1
check "... but one told to run every suite, which stands on no stamp" 'way_is state-sync.sh=run'
traced='' keys=''; root=$B all='' own='' named='' picked='' again=''; KARO_KEPT_ACROSS='' suite_way state-sync.sh test-state-sync.sh test-state-sync.sh
check "a suite with no key runs, at a key no later run has" '[ "$way" = run ] && case $at in unkeyed-*-[0-9]*) true ;; *) false ;; esac'

# feature 526 T03: BESIDE A SUITE KEPT ACROSS A FIX-UP THE RUN STAMPS FOR ITS OWN ATTEMPT ALONE. The suites are green at attempt lane-1-1
# (above); a third tree's fix-up moves one suite's key; attempt lane-1-2 keeps that suite unrun, and its stamp is that attempt's, so a run
# told of no attempt runs the suite and stamps for every reader.
C="$D/c"; git -C "$A" worktree add -q --detach "$C" HEAD
printf '# the fix-up\n' >> "$C/tests/hooks/test-state-sync.sh"
out=$(mk "$C" hooks-test KARO_LANE_ATTEMPT=lane-1-2 KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks")
check "a suite kept across the fix-up is not run, and the area is stamped for that attempt alone" '[ "$(runs "$C" state-sync)" = 0 ] && stamps_are "stamp --write hooks KEY --this-attempt" && case $out in *"stamped for attempt lane-1-2 alone, 1 kept across a fix-up"*) true ;; *) echo "$out"; false ;; esac'
picks "$C" "fx-hooks.sh state-sync.sh" KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks"
check "... nor is it run by any run told to keep it" 'way_is "fx-hooks.sh=held state-sync.sh=across"'
picks "$C" state-sync.sh KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks" all=1
check "... but one told to run every suite" 'way_is state-sync.sh=run'
picks "$C" state-sync.sh
check "the next gate runs the kept suite" 'way_is state-sync.sh=run'
stamp_is() { local got; got=$(stamp_of "${@:2}"); case $got in "$1"*) true ;; *) echo "$got"; false ;; esac; }
check "... and stamps for every reader" 'stamp_is "all: hooks area stamped" KARO_LANE_ATTEMPT=lane-1-3'
check "with no attempt named nothing is stamped, and the run says so" 'stamp_is "none: no hooks stamp written: 1 kept across a fix-up" across=1'
# PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
# Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
check "a tier run stamps where every suite is green or unchanged and the messages are in budget" 'stamp_is "all: hooks area stamped: every suite green here" own=develop'
check "... not with a changed suite left unrun" 'stamp_is "none: no hooks stamp written: 2 suite(s) whose key moved" own=develop unpicked=2'
check "... nor one kept across a fix-up, whatever its attempt" 'stamp_is "none: no hooks stamp written: 1 suite(s) kept across a fix-up" own=develop across=1 KARO_LANE_ATTEMPT=lane-1-2'
check "... nor on a wording past its budget" 'stamp_is "none: no hooks stamp written: the guard-messages check is red" own=develop messages=1'
check "no run stamps on older tools than the tree's code, nor over a file changed meanwhile" 'stamp_is "none: no hooks stamp written: run on develop" work/other-build && stamp_is "none: no hooks stamp written: a hook path changed" work/moved && stamp_is "none: no hooks stamp written: a hook path changed" own=develop work/moved'

# standalone S9: SO DOES `make done`, whose stamps and green record vouch for the crate checks a fix-up kept unrun. The real recipe runs
# with every sub-make a no-op and the launcher above, which answers `state verified-done` and `state kept-for` as `verified` says.
# F532.T67: THE PORT IS ANSWERED BY THE PROJECT'S OWN PROGRAM. One that gives no answer is said, and never read as rust-only: the reference step
# was then skipped with a word that the switch stood there. The seed roll, which only an answer of integrated leaves out, runs too. The phase is
# named here: karo has no `seeds` target, and a project with none runs no such phase (S2936). One run serves a case of each kind (535 T35).
# The run takes its tools first (534 T28): a stand-in writes the file each step reads, naming none, so the launcher here answers
# (the real one: test-karo-gate.26.sh).
printf '#!/bin/sh\n: > "$2"\n' > "$C/scripts/gates/gate-tools.sh"; chmod +x "$C/scripts/gates/gate-tools.sh"
gate() { # <the port switch's answer, in sh> <make's words>...
  printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "%s/stamp-calls"\ncase "$1 $2 $3" in "switches state port") %s ;; "state verified-done "*) [ -e "%s/verified" ] ;; "state kept-for "*) cat "%s/verified" ;; esac\n' "$D" "$1" "$D" "$D" > "$C/scripts/gates/karo-gate.sh"
  : > "$D/stamp-calls"; out=$(mk "$C" done MAKE=true IDLE_CTX=0 "${@:2}")
  got=$(grep -E '^(stamp --write|state write)' "$D/stamp-calls" | tr '\n' ';')
}
gate 'echo rust-only' SEEDS_PHASE=seeds KARO_LANE_ATTEMPT=lane-1-1
check "a make done told to keep nothing is green for every reader" '[ "$got" = "stamp --write karo;stamp --write page;state write green-local done;" ] || { echo "$got $out"; false; }'
check "a make done rolls the seeds and skips its reference step at rust-only" 'case $out in *"reference step SKIPPED"*"== seeds =="*) true ;; *) echo "$out"; false ;; esac'
gate 'echo integrated' SEEDS_PHASE=seeds KARO_LANE_ATTEMPT=lane-1-2 KARO_KEPT_ACROSS="abc1234 lane-1-1 test"
check "a make done told to keep crate checks across a fix-up is green for its own attempt alone" '[ "$got" = "stamp --write karo --this-attempt;stamp --write page --this-attempt;state write green-local done --this-attempt;" ] || { echo "$got $out"; false; }'
check "... and at integrated the seeds are not rolled and the reference step is not skipped" 'case $out in *"reference step SKIPPED"*|*"== seeds =="*) echo "$out"; false ;; *) true ;; esac'
gate 'exit 2' SEEDS_PHASE=seeds
check "a make done whose port switch gives no answer says so and skips nothing" 'case $out in *"reference step SKIPPED"*) echo "$out"; false ;; *"the port switch gave no answer"*"== seeds =="*) true ;; *) echo "$out"; false ;; esac'
gate 'echo rust-only'
check "a project with no seeds target rolls none" 'case $out in *"== seeds =="*) echo "$out"; false ;; *"reference step SKIPPED"*) true ;; *) echo "$out"; false ;; esac'
echo --this-attempt > "$D/verified"
gate 'echo rust-only' KARO_LANE_ATTEMPT=lane-1-2
check "a make done standing on an attempt's green renews it for that attempt alone" '[ "$got" = "stamp --write karo --this-attempt;state write green-local done reused;" ] || { echo "$got $out"; false; }'
: > "$D/verified"
gate 'echo rust-only' KARO_LANE_ATTEMPT=lane-1-2 KARO_KEPT_ACROSS="abc1234 lane-1-1 test"
check "... and one standing on a whole green renews it for every reader" '[ "$got" = "stamp --write karo;state write green-local done reused;" ] || { echo "$got $out"; false; }'
rm "$D/verified"
git -C "$A" worktree remove --force "$C"

# EFFECT (a): B changes a wording and gains a guard A does not hold, and its run, its first, names both; A then runs, and both are still owed in B.
# EFFECT (b): A's check never reads B's guard. In ONE run of A: a rendering left in A's store by
# a guard A does not hold (the main tree's store is where every tree's lay before T281) goes, and A, brought to B's wording, SKIPS
# the suite on B's stamp and reads the rendering at that stamp's key - its own last rendering is the old wording's.
suite "$B" fx-hooks "a NEW wording of fx, written in the linked tree"
stub "$B/scripts/hooks/only-b-hooks.sh"; suite "$B" only-b-hooks "the wording of a guard only the linked tree holds"
lines() { cat "$("$1/scripts/hooks/karo-guard.sh" messages store "$1")"/*.jsonl | wc -l; }
out=$(mk "$B" hooks-test)
check "a fresh tree with one suite changed and one added runs those two alone" '[ "$(ls "$D/ran" | grep "^b-" | tr "\n" " ")" = "b-fx-hooks b-only-b-hooks " ] || { ls "$D/ran"; echo "$out"; false; }'
check "... and its own store holds every wording" '[ "$(lines "$B")" = $(($(lines "$A") + 1)) ] && [ "$(lines "$A")" -ge "$((N - 1))" ]'
check "the changed wording fails its tree's run" '[ "$(owed "$out" fx-hooks)" = 1 ]'
check "the tree holding the new guard is told of its wording" '[ "$(owed "$out" only-b-hooks)" = 1 ]'
picks "$A" fx-hooks.sh
check "the other tree, at the old wording, skips the suite at its own kept key (451 T304; it reran on B's stamp before)" 'way_is fx-hooks.sh=held'
out=$(mk "$A" guard-messages)
check "(b) a tree is not judged on a guard only another tree holds" '[ "$(owed "$out" only-b-hooks)" = 0 ]'
cp "$B/tests/hooks/test-fx-hooks.sh" "$A/tests/hooks/test-fx-hooks.sh"
mkdir -p "$A/.git/hooks-test/messages"
printf '{"guard":"gone-hooks","event":"PreToolUse","kind":"refuse","text":"the wording of a guard this tree does not hold"}\n' > "$A/.git/hooks-test/messages/gone-hooks.sh.jsonl"
before=$(runs "$A" fx-hooks)
out=$(mk "$A" hooks-test)
check "a suite another tree stamped at this tree's content is skipped" '[ "$(runs "$A" fx-hooks)" = "$before" ]'
check "... and its rendering at that stamp's key is the one judged, not the tree's stale one" '[ "$(owed "$out" fx-hooks)" = 1 ]'
check "(b) the run is not judged on another tree's guard" '[ "$(owed "$out" only-b-hooks)" = 0 ]'
check "a rendering of a guard the tree does not hold is not judged, and goes" '[ "$(owed "$out" gone-hooks)" = 0 ] && [ ! -e "$A/.git/hooks-test/messages/gone-hooks.sh.jsonl" ]'

out=$(mk "$B" guard-messages)
check "(a) another tree's run leaves this tree's over-long wordings named" '[ "$(owed "$out" fx-hooks)" = 1 ] && [ "$(owed "$out" only-b-hooks)" = 1 ]'

# Asserts HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content.
# feature 451 T304: TWO TREES OF DIFFERENT CONTENT KEEP EACH OTHER'S STAMPS. A suite's stamp held ONE key, so a tree's green run at its
# content replaced the key another tree's content had gone green at, and the trees, run in turn, reran each other's suites (60 of 63
# stamps rewritten within an hour with three builders live, 2026-11-26). B's state-sync suite now differs from A's by a comment alone:
# B reruns it once, then neither tree reruns it (that a green adds its key beside the others: test-parts.2.sh).
printf '# a comment only the linked tree holds\n' >> "$B/tests/hooks/test-state-sync.sh"
picks "$B" state-sync.sh
check "the tree whose suite changed reruns it" 'way_is state-sync.sh=run'
stamped "$B" state-sync.sh; picks "$B" state-sync.sh
check "... once" 'way_is state-sync.sh=held'
picks "$A" state-sync.sh
check "the other tree, unchanged, does not rerun it for that tree's stamp" 'way_is state-sync.sh=held'
rm "$A/.git/hooks-test/rendered/"state-sync.sh@*; cp "$A/.git/hooks-test/messages/state-sync.sh.jsonl" "$D/ss-was"; picks "$A" state-sync.sh
check "... nor stands on a stamp whose rendering is gone" 'way_is state-sync.sh=run'
stamped "$A" state-sync.sh; stamped "$B" state-sync.sh

# feature 451 T414: A RED SUITE'S LOG OUTLIVES THE RUN, in the COMMON git directory (a linked tree's failure under the main tree's .git),
# named by the run's FAIL line and handed to the event line's writer; the run's green suites keep none. The gate's launcher here records
# what it is asked, so the Phase call's spans are read as they left the recipe.
printf '#!/bin/sh\n[ -z "$KARO_GATE_PRINT_FRESH" ] || echo "${KARO_GATE_FRESH:-none}" >> "%s/handed"\nprintf "%%s\\n" "$*" >> "%s/gate-calls"\nexit 0\n' "$D" "$D" > "$B/scripts/gates/karo-gate.sh"
printf '#!/bin/sh\necho "case 7: the state-sync case FAILED"\nexit 1\n' > "$B/tests/hooks/test-fx-hooks.sh"
out=$(unset KARO_GATE_FRESH_ALL; export KARO_GATE_FRESH="$D/the-runners-build"; mk "$B" hooks-test)
# would catch the suites run on the build the lane's runner was started with, older than today's (r833: it had no `sync-plan`)
check "the run asks which gate is fresh, and takes none its caller was started with" '[ "$(cat "$D/handed")" = none ] || { cat "$D/handed"; false; }'
kept=$(printf '%s\n' "$out" | sed 's/\x1b\[[0-9;]*m//g' | sed -n 's/^HOOK TESTS FAILED: fx-hooks\.sh (whole log kept: \(.*\))$/\1/p')
check "the FAIL line names the kept log, in the common git directory" 'case $kept in "$A/.git/karo-hooks-failed/"*-fx-hooks.sh-p*.log) true ;; *) echo "$out"; false ;; esac'
check "the kept log holds the suite's whole log" '[ -f "$kept" ] && grep -q "case 7: the state-sync case FAILED" "$kept"'
check "only the red suite's log is kept" '[ "$(ls "$A/.git/karo-hooks-failed" | wc -l)" -eq 1 ]'
check "the event line's span carries the kept log" 'grep -qx "suite:[0-9.]*:[0-9.]*:1:fx-hooks.sh:karo-hooks-failed/${kept##*/}" <<<"$(grep "event-log phase" "$D/gate-calls" | tr " " "\n")"'

# feature 451 T449: NO FRESH GUARD BINARY, NO FIXTURE RUN - the recipe stops on the build's reason, the line print-fresh writes, and
# runs no suite (on 2026-11-27 they ran, and failed for a cause none named)
printf '#!/bin/sh\n[ -z "$KARO_GUARD_PRINT_FRESH" ] || { echo "error: linking with \\`cc\\` failed: exit status: 1" >&2; exit 1; }\nexec "%s" "$@"\n' "$BIN" > "$B/scripts/hooks/karo-guard.sh"
s0=$(runs "$B" state-sync)
out=$(mk "$B" hooks-test)
check "no fresh guard: the run stops on the build's first error" 'case $out in *"hooks-test: the guard does not build - error: linking with \`cc\` failed: exit status: 1"*) true ;; *) echo "$out"; false ;; esac'
check "... and runs no suite" '[ "$(runs "$B" state-sync)" = "$s0" ]'

gone_world
}

case_one_suite() {
green_world
# feature 470 T09: ONE GUARD'S SUITE, ITS WORDINGS JUDGED ALONE - the first tier's message check. Only `make hooks-test` filled the
# store, a run the first tier forbids, so a builder's changed wording met its review at the landing tier (467 T21, T22, T32, T51 on
# 2026-12-01). `make guard-messages SUITE=<guard>` runs that suite through hookrun.sh into the tree's store and judges its wordings
# alone: a stale or another guard's rendering in the store is not this builder's. A wording no review has read is no red and asks for
# none, here or in the full run, where one past its budget is red in both (534 T03). A (the main tree; B's launcher was broken above).
# Asserts GUARD_MESSAGE_TERSE.review_owed.
# (a short one is asked of the check itself, as the recipe asks it)
mkdir "$D/short"; printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"refuse","text":"a short wording no review has read"}\n' > "$D/short/fx-hooks.sh.jsonl"
out=$("$A/scripts/hooks/karo-guard.sh" messages check "$D/short" "$A/.tooling/logs/guard-messages.tsv" --only=fx-hooks 2>&1); rc=$?
check_new "a wording no review has read is no red, and no review is asked" '[ "$rc" = 0 ] && case $out in *"message-check"*|*"GUARD MESSAGE"*) echo "$out"; false ;; *"1 wordings, each within"*) true ;; *) echo "$out"; false ;; esac'
suite "$A" fx-hooks "a wording only the one suite run renders"
printf '{"guard":"state-sync","event":"PreToolUse","kind":"refuse","text":"an over-long wording another guard left in the store%s"}\n' "$LONG" > "$A/.git/hooks-test/messages/state-sync.sh.jsonl"
f0=$(runs "$A" fx-hooks); s0=$(runs "$A" state-sync)
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "SUITE= runs that guard's suite once, and no other" '[ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ] && [ "$(runs "$A" state-sync)" = "$s0" ]'
# Asserts GUARD_MESSAGE_TERSE.budget_by_kind.
check "... its over-long wording is named, and is a red of the run" '[ "$(owed "$out" fx-hooks)" = 1 ] && [ "$rc" != 0 ] && case $out in *"| a wording only the one suite run renders"*) true ;; *) false ;; esac'
check_new "... with no review asked" 'case $out in *"message-check"*) echo "$out"; false ;; esac'
check "... in the tree's store, where a verdict is recorded from" 'grep -q "a wording only the one suite run renders" "$A/.git/hooks-test/messages/fx-hooks.sh.jsonl"'
check "... judged alone: another guard's stored wording is not its" '[ "$(owed "$out" state-sync)" = 0 ]'
k=$(printf '%s\n' "$out" | sed -n 's/^GUARD MESSAGE .*, key \([0-9a-f]\{16\}\),.*/\1/p' | head -1)
# (a FAIL leaves it red, and the full run asks no review either: suite_tools/messages/tests.rs, past_its_budget_a_wording_passes_only_where_every_word_is_recorded_as_needed
# and a_wording_no_review_has_read_or_one_failed_passes_the_check_and_is_bundled, 535 T05)
mk "$A" guard-messages KEY="$k" VERDICT=PASS BY=fixture OVER="a fixture" > /dev/null
# a run in the background holds a stdin that never ends: no step of the target reads it (527 T36), shown by a launcher that would
cp "$A/scripts/hooks/karo-guard.sh" "$D/launcher"; mkfifo "$D/open"; exec 9<> "$D/open"
sed '1a cat > /dev/null' "$D/launcher" > "$A/scripts/hooks/karo-guard.sh"
( export MF; export -f mk; timeout 60 bash -c 'mk "$1" guard-messages' mk "$A" <&9 > /dev/null 2>&1 ); rc=$?
check "guard-messages ends under a stdin held open" '[ "$rc" != 124 ]'
exec 9>&-; cp "$D/launcher" "$A/scripts/hooks/karo-guard.sh"
# a split suite: every shard runs, each shard's wording judged
stub "$A/scripts/hooks/sx-hooks.sh"; suite "$A" sx-hooks.1 "the wording of the first shard"; suite "$A" sx-hooks.2 "the wording of the second shard"
out=$(mk "$A" guard-messages SUITE=sx-hooks.sh)
check "a split suite's every shard runs and is judged" '[ "$(runs "$A" sx-hooks.1)" = 1 ] && [ "$(runs "$A" sx-hooks.2)" = 1 ] && [ "$(printf "%s\n" "$out" | grep -c "OVER BUDGET: sx-hooks\.[12] ")" = 2 ]'
for k in $(printf '%s\n' "$out" | sed -n 's/^GUARD MESSAGE .*, key \([0-9a-f]\{16\}\),.*/\1/p'); do needed "$k"; done
check "... and it is stamped at its key with its shards, that key asked again as it went green (524 T92)" 'grep -q "^[0-9a-f]* test-sx-hooks.1.sh test-sx-hooks.2.sh$" "$A/.git/hooks-test/sx-hooks.sh"'
# S3300: would catch shards run one after another (each waits for the other's start, 20 s at most), and a red shard with no way named
# to run it alone. Asserts HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel.
cp "$A/tests/hooks/test-sx-hooks.1.sh" "$D/sx1"; cp "$A/tests/hooks/test-sx-hooks.2.sh" "$D/sx2"
for k in 1 2; do
  printf '#!/bin/sh\n: > "%s/met.%s"\nn=0; until [ -e "%s/met.%s" ]; do n=$((n+1)); [ $n -lt 200 ] || exit 1; sleep 0.1; done\n' "$D" "$k" "$D" $((3 - k)) > "$A/tests/hooks/test-sx-hooks.$k.sh"
done
out=$(mk "$A" hooks-test SUITE=sx-hooks HOOKS_JOBS=2); rc=$?
check "a split suite asked by name runs its shards side by side" '[ "$rc" = 0 ] || { echo "$out"; false; }'
printf '#!/bin/sh\nexit 1\n' > "$A/tests/hooks/test-sx-hooks.2.sh"; printf '#!/bin/sh\nexit 0\n' > "$A/tests/hooks/test-sx-hooks.1.sh"
out=$(mk "$A" hooks-test SUITE=sx-hooks); rc=$?
check "... and a red shard is named with the run of it alone" '[ "$rc" != 0 ] && case $out in *"this shard alone: make hooks-test SUITE=sx-hooks.2"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/sx1" "$A/tests/hooks/test-sx-hooks.1.sh"; cp "$D/sx2" "$A/tests/hooks/test-sx-hooks.2.sh"
printf 'echo "$PARTS_MAX" > "%s/parts-given"\n' "$D" >> "$A/tests/hooks/test-sx-hooks.1.sh"
out=$(unset PARTS_MAX; mk "$A" hooks-test SUITE=sx-hooks.1)
check "... and a shard asked for by itself is green, no file said to have changed under it" 'case $out in *"changed while it ran"*) echo "$out"; false ;; *"test-sx-hooks.1.sh green"*) true ;; *) echo "$out"; false ;; esac'
# S3748: would catch a suite run by itself held to two parts, its time then judged by a bar worked out for all of its own
want=$(nproc); [ "$want" -lt 8 ] || want=8
check "... and is given the parts the cores allow, eight at most" '[ "$(cat "$D/parts-given")" = "$want" ] || { cat "$D/parts-given"; false; }'
cp "$D/sx1" "$A/tests/hooks/test-sx-hooks.1.sh"
stub "$A/scripts/hooks/nr-hooks.sh"; PAD= suite "$A" nr-hooks "a wording never run here"
out=$(mk "$A" guard-messages SUITE=nr-hooks BUNDLE=1); rc=$?
check "a bundle of a suite not yet run here is refused with the run to make first" '[ "$rc" != 0 ] && [ "$(runs "$A" nr-hooks)" = 0 ] && case $out in *"fix: make guard-messages SUITE=nr-hooks (BUNDLE=1 after it)"*) true ;; *) echo "$out"; false ;; esac'
out=$(mk "$A" guard-messages SUITE=no-such-hooks); rc=$?
check "a guard with no suite is refused with its fix" '[ "$rc" != 0 ] && case $out in *"no tests/hooks/test-no-such-hooks.sh"*"fix:"*) true ;; *) echo "$out"; false ;; esac'
# feature 477 T128: A GUARD'S WORDINGS AS EVERY SUITE RENDERS THEM. SUITE=<guard> read <guard>.sh.jsonl alone, but another suite renders a
# guard's wordings too (test-checks-hooks.sh renders check-bundle-hooks' and record-edit-hooks' refusals): 7 such wordings owed a review
# only the whole-store check named, and PRUNE=1 could drop a row only another suite renders. Now every other suite's renderings OF THAT
# GUARD are judged beside its own - the tree store's file, or, for a suite the store lacks, its newest keyed rendering - never another
# guard's. Here zz-hooks, no suite of the tree's store, renders fx-hooks' first wording, recorded PASS.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# WHICH renderings are taken is hookrun.sh's decision, so most cases ask it as the recipe does and read what it copied (535 T06): by
# `make` stand the first PRUNE=1, the first run at a key not this tree's (the recipe makes its exit 3 no red) and BUNDLE=1. That a row
# nothing renders is dropped: rust/guard/src/suite_tools/messages/tests.rs, a_recorded_wording_no_suite_renders_is_named_and_pruned.
stored() { # [<kept dir>]: fx-hooks' renderings into $D/taken, their text into $took, its words into $out, its exit into $rc
  rm -rf "$D/taken" "$D/kept"; out=$(cd "$A" && tests/hooks/hookrun.sh --stored "$M" fx-hooks "$D/taken" "$R" "$@" 2>&1); rc=$?
  took=$(cat "$D/taken"/*.jsonl)
}
R="$A/.git/hooks-test/rendered"; M="$A/.git/hooks-test/messages"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"refuse","text":"an older keyed wording of fx, superseded"}\n' > "$R/zz-hooks.sh@0000000000000001.jsonl"
touch -d '1 hour ago' "$R/zz-hooks.sh@0000000000000001.jsonl"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"refuse","text":"the old wording of fx%s"}\n{"guard":"state-sync","event":"PreToolUse","kind":"refuse","text":"a state-sync wording zz renders"}\n' "$LONG" >"$R/zz-hooks.sh@0000000000000002.jsonl"
out=$(mk "$A" guard-messages SUITE=fx-hooks PRUNE=1); rc=$?
check "PRUNE=1 keeps a guard's recorded wording another suite renders (its newest keyed rendering)" '[ "$rc" = 0 ] && grep -q "	fx-hooks	refuse	fixture	a fixture	the old wording of fx" "$A/.tooling/logs/guard-messages.tsv" || { echo "$out"; false; }'
stored
check "... and outside PRUNE=1 neither rendering of a suite this tree lacks is taken (477 T137: no key of it here)" '[ "$rc" = 0 ] && [ ! -e "$D/taken/also-zz-hooks.sh.jsonl" ] && [ -n "$took" ] || { echo "$out"; false; }'
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"notice","text":"a wording of fx only another suite renders%s"}\n{"guard":"state-sync","event":"PreToolUse","kind":"refuse","text":"an over-long state-sync wording in that suite%s"}\n' "$LONG" "$LONG" > "$M/yy-hooks.sh.jsonl"
stored
check "a guard's wording another suite in the tree's store renders is taken" '[ "$rc" = 0 ] && seen took -q "a wording of fx only another suite renders" || { echo "$out"; false; }'
check "... never that suite's renderings of another guard" '! seen took -q "an over-long state-sync wording"'
rm -f "$M/yy-hooks.sh.jsonl"
# feature 477 T137: ONLY A RENDERING AT THIS TREE'S KEY IS JUDGED. T128 judged a suite the store lacks on its NEWEST keyed rendering,
# its key not computed, so another tree's content stood for this one's: ba4d3d828f's builder was judged on checks-hooks' and
# workflow-hooks' old wordings until it ran those suites here. Now that suite's key at this tree's content picks its rendering; with
# none at it, the suite is named with its run here and nothing of it is owed or cleared. Here state-sync, out of the store, renders
# fx-hooks' wordings: a rendering at another tree's key alone, then a newer one there beside one at this tree's key.
ssk=$(cd "$A" && scripts/hooks/karo-guard.sh deps --keys state-sync.sh | awk '{ print $2 }')
mv "$M/state-sync.sh.jsonl" "$D/ss-store"; mv "$R/state-sync.sh@$ssk.jsonl" "$D/ss-keyed"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"refuse","text":"a wording of fx at another tree'"'"'s content%s"}\n' "$LONG" > "$R/state-sync.sh@ffffffffffffffff.jsonl"
# (one run, whose suite is in line for a compiler place first, has this case and those of a run that waits)
# what the run waits on is said while it waits, not at its end (S123): the suite here is in line for a compiler place, then runs
cp "$A/tests/hooks/test-fx-hooks.sh" "$D/fx-suite"
sed '2a w=$KARO_SUITE_WAITS/$$-1; echo "1 b9 (pid 1): cargo test fx_cases" > "$w"; till "cargo test fx_cases"; echo 2 >> "$w"; echo "a case of fx"; till "last line: a case of fx"' "$D/fx-suite" \
  | sed "2a till() { n=0; until grep -q \"\$1\" '$D/said' || [ \$n -ge 300 ]; do sleep 0.1; n=\$((n + 1)); done; }" > "$A/tests/hooks/test-fx-hooks.sh"
(export HOOKS_PROGRESS_S=0.1; mk "$A" guard-messages SUITE=test-fx-hooks.sh) > "$D/said"; rc=$?; out=$(cat "$D/said")
picks "$A" fx-hooks.sh
check "a green run of one suite is stamped at its real key: the full run skips it" 'way_is fx-hooks.sh=held'
out=$(cat "$D/said")
check_new "recorded as needed, its run is green (its file name taken as well as its guard's)" '[ "$rc" = 0 ] && case $out in *"1 wordings, each within"*) true ;; *) echo "$out"; false ;; esac'
check "a run says at once what it is about to do" 'case $out in "guard-messages: the guard is made ready, then the suite of test-fx-hooks.sh runs"*) true ;; *) echo "$out"; false ;; esac'
check "... that its suite waits for a compiler place, and for which build" 'case $out in *"guard-messages: test-fx-hooks.sh, "*" s so far: waiting for a compiler place behind other builds, for b9 (pid 1): cargo test fx_cases"*) true ;; *) echo "$out"; false ;; esac'
check "... and then the last line of its log" 'case $out in *" s so far: running, its last line: a case of fx"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/fx-suite" "$A/tests/hooks/test-fx-hooks.sh"
check "SUITE= owes nothing on another suite's rendering at a key not this tree's" '[ "$(owed "$out" fx-hooks)" = 0 ] || { echo "$out"; false; }'
check "... and is no red for it, nor asks that suite's run (S2277)" '[ "$rc" = 0 ] && case $out in *"SUITE=state-sync"*) echo "$out"; false ;; *) true ;; esac'
bundled=$(mk "$A" guard-messages SUITE=fx-hooks BUNDLE=1); rc=$?
check "... but a bundle names that suite with its run here, and fails" '[ "$rc" != 0 ] && case $bundled in *"fix: make guard-messages SUITE=state-sync"*) true ;; *) echo "$bundled"; false ;; esac'
check "... and judges nothing of it" 'case $out in *"at another tree"*) echo "$out"; false ;; *) true ;; esac'
stored "$D/kept"
check "under PRUNE=1 it is kept apart to keep rows alone, never to be judged" '[ "$rc" = 0 ] && ! seen took -q "at another tree" && grep -q "at another tree" "$D/kept"/*.jsonl || { echo "$out"; false; }'
cp "$D/ss-keyed" "$R/state-sync.sh@$ssk.jsonl"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"notice","text":"a wording of fx at this tree'"'"'s content%s"}\n' "$LONG" >> "$R/state-sync.sh@$ssk.jsonl"
touch "$R/state-sync.sh@ffffffffffffffff.jsonl"
stored
check "its rendering at this tree's key is taken, the newer one at another tree's not" '[ "$rc" = 0 ] && seen took -q "a wording of fx at this tree" && ! seen took -q "at another tree" || { echo "$out"; false; }'
mv "$D/ss-store" "$M/state-sync.sh.jsonl"; mv "$D/ss-keyed" "$R/state-sync.sh@$ssk.jsonl"; rm -f "$R/state-sync.sh@ffffffffffffffff.jsonl"
gone_world
}

case_tier() {
green_world; PAD= suite "$A" fx-hooks "a changed wording"; stamped "$A" fx-hooks.sh
# Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
# 477 T84: A GREEN STAMPED OUTSIDE THE CORRECTNESS TIER IS NOT GREEN INSIDE IT. From check-1595 (2026-12-07 10:54Z) the tier held
# test-karo-guard.sh "unchanged since it last went green" on a key a pool tree's run had stamped, while the tier's own runs of that key
# had been red since check-1591 (477 T73), so a red seen only in the tier stayed hidden. A tier run (HOOKS_OWN) skips a suite only at
# a key a tier run stamped green; a tier stamp still counts for every other run. fx-hooks, changed since HEAD, is green-stamped above
# by guard-messages SUITE= and the full run alone.
# (a tier stamp of another key stands there: a stamp file that is there is not yet one that holds this key, 535 T23)
echo "0000000000000000 test-fx-hooks.sh" > "$A/.git/hooks-test/fx-hooks.sh.tier"
picks "$A" "fx-hooks.sh state-sync.sh" own=HEAD
check "the tier runs a changed suite whose only green stamp is from outside the tier, and holds on that stamp one whose hook did not change, which it never runs (464 T65's hooks stamp)" 'way_is "fx-hooks.sh=run state-sync.sh=held"'
printf '# moved\n' >> "$A/tests/hooks/test-state-sync.sh"; git -C "$A" -c user.name=t -c user.email=t@t commit -qm moved tests/hooks/test-state-sync.sh
picks "$A" "fx-hooks.sh state-sync.sh" own=HEAD
check "... and leaves one whose key moved and whose hook did not" 'way_is "fx-hooks.sh=run state-sync.sh=left"'
stamped "$A" state-sync.sh
# 499 T04: A SUITE THE TIER NAMES RUNS THOUGH ITS HOOK DID NOT CHANGE. check-3378 (2026-12-20) was red in sync-with-main.sh's suite
# over a stale list an earlier close-out wrote, and its bisection's prefixes ran that suite only where 496 T20 changed the script, so
# T20 was ejected; the tier's prefix runs now name the red suites (HOOKS_NAMED, comma-separated), each run where its hook is unchanged.
f0=$(runs "$A" fx-hooks); s0=$(runs "$A" state-sync)
out=$(mk "$A" hooks-test HOOKS_OWN=HEAD HOOKS_NAMED=state-sync.sh,no-such-guard.sh)
check "a suite HOOKS_NAMED names runs in a tier run though its hook did not change, beside the changed suite" '[ "$(runs "$A" state-sync)" = $((s0 + 1)) ] && [ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ] || { echo "$out"; false; }'
s0=$(runs "$A" state-sync)
picks "$A" "fx-hooks.sh state-sync.sh" own=HEAD
check "... and the tier holds the changed one on its own green at that key" 'way_is "fx-hooks.sh=held state-sync.sh=held"'
# 501 T60: named again at the key it was just stamped green at, it runs again: a stamp says nothing of the host state a suite may read
picks "$A" "fx-hooks.sh state-sync.sh" own=HEAD named=state-sync.sh
check "... the one named again runs again, its own green stamp at that key standing for nothing" 'way_is "fx-hooks.sh=held state-sync.sh=run"'
picks "$A" "fx-hooks.sh state-sync.sh"
check "... and every other run counts the tier's green too" 'way_is "fx-hooks.sh=held state-sync.sh=held"'
# Asserts HOOK_SUITES_RUN_BY_CHANGE.affected_alone.
# 477 T182: `make hooks-test SUITE=<guard>` RUNS THAT ONE SUITE. hooks-test took no SUITE=, so 484 T28's builder, briefed to run it,
# got "0 guard suites green, 15 unchanged" and nothing run; now it runs that guard's suite (every shard) even at a stamped key, and no other.
# (under the read recorder of a run over another tree, as the tier runs this file: r816, 10 later cases red there and green alone)
shim=$(KARO_GUARD_TREE="$ROOT" "$BIN" trace shim "$D/shim")
out=$(HOOKS_SHIM=$shim HOOKS_ROOT=$ROOT mk "$A" hooks-test SUITE=fx-hooks)
check "hooks-test SUITE= runs that suite, green at its stamped key or not" '[ "$(runs "$A" fx-hooks)" = $((f0 + 2)) ] && case $out in *"hooks-test: test-fx-hooks.sh green"*) true ;; *) echo "$out"; false ;; esac'
check "... and keeps no trace of the files of a tree around it" '[ -n "$shim" ] && ! ls "$A/.git/hooks-test/traces/"fx-hooks.sh@* > /dev/null 2>&1'
check "... and no other" '[ "$(runs "$A" state-sync)" = "$s0" ]'
out=$(mk "$A" hooks-test SUITE=no-such-hooks); rc=$?
check "... and refuses a guard with no suite, naming the form" '[ "$rc" != 0 ] && case $out in *"hooks-test: no tests/hooks/test-no-such-hooks.sh"*"fix: SUITE=<a guard"*) true ;; *) echo "$out"; false ;; esac'
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
# 535 T37: would catch two names run as one suite, the second's link of a guard green with no case run, and that green kept. The link is laid here.
printf '#!/bin/sh\nexit 0\n' > "$A/tests/hooks/state-sync.sh"; chmod +x "$A/tests/hooks/state-sync.sh"
f0=$(runs "$A" fx-hooks); out=$(mk "$A" hooks-test SUITE="fx-hooks state-sync"); rc=$?
check "... and refuses two names, naming the form" '[ "$rc" != 0 ] && case $out in *"hooks-test: SUITE= takes one guard, not \"fx-hooks state-sync\""*"fix: one run for each: make hooks-test SUITE=<guard>"*) true ;; *) echo "$out"; false ;; esac'
check "... with no suite run and nothing kept of them" '[ "$(runs "$A" fx-hooks)" = "$f0" ] && ! ls "$A/.git/hooks-test/"*" "* > /dev/null 2>&1'
out=$(cd "$A" && tests/hooks/hookrun.sh --stored "$D/none" "fx-hooks state-sync" "$D/two" 2>&1); rc=$?
check "... as guard-messages does where it runs none (BUNDLE=1)" '[ "$rc" = 1 ] && [ ! -e "$D/two" ] && case $out in "guard-messages: SUITE= takes one guard"*) true ;; *) echo "$out"; false ;; esac'
rm "$A/tests/hooks/state-sync.sh"

gone_world
}

case_older_tools() {
green_world
# Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
# S2882: A SUITE THAT PASSED ON OLDER TOOLS IS RUN AGAIN ONCE THE TOOLS HOLD ITS GUARD'S CHANGE. Promotion compiles no tool, so S3099's
# change of foreground-hooks passed on the guard of before it (check-5029, 2026-12-30) and was red hours later in another's batch. The
# guard's launcher here answers from `kept`, a build of the commit its `commit` names, of other code than the tree's while `older` stands.
O="$D/o"; git -C "$A" worktree add -q --detach "$O" HEAD; mkdir -p "$D/kept" "$O/rust/guard/session/src/guards"
{ printf '#!/bin/sh\n[ -z "$KARO_GUARD_PRINT_FRESH" ] || { [ ! -e "%s" ] || : > "$KARO_SUITE_OTHER"; echo "%s"; exit; }\n' "$D/older" "$D/kept/karo-guard"
  tail -n 1 "$A/scripts/hooks/karo-guard.sh"; } > "$O/scripts/hooks/karo-guard.sh"
save() { git -C "$O" add -A; git -C "$O" -c user.name=t -c user.email=t@t commit -qm "$1"; git -C "$O" rev-parse HEAD; }
# tier <own> [named=<guard>]: a tier run's picks, then what it leaves owed once the suites it picked end with the verdict `v`: no make, no suite. `ran`: 1 where fx-hooks ran
v=ok ran=0
tier() {
  picks "$O" fx-hooks.sh own="$1" "${@:2}"; ran=0
  [ "$ways" != " fx-hooks.sh=run" ] || { ran=1; echo "fx-hooks.sh test-fx-hooks.sh $at" > "$work/todo"; echo "$v" > "$work/fx-hooks.sh.rc"; }
  "$O/tests/hooks/hookrun.sh" --judged "$work" "$gitdir" "$O"
}
again() { case $out in *"run again, the tools now holding the change these passed without: fx-hooks.sh "*) true ;; *) false ;; esac; }
owes() { ls "$A/.git/hooks-test/older" 2>/dev/null | tr '\n' ' '; }
c0=$(save "the launcher"); echo "$c0" > "$D/kept/commit"; : > "$D/older"
printf '// one\n' > "$O/rust/guard/session/src/guards/fx_hooks.rs"; c1=$(save "a change of the guard in Rust")
out=$(mk "$O" hooks-test HOOKS_OWN="$c0")
off() { case $out in *"put off until the tools hold their guard's change in Rust: fx-hooks.sh "*) true ;; *) false ;; esac; }
check_new "a suite picked for its guard's Rust alone is put off on older tools, and owed" 'off && [ "$(runs "$O" fx-hooks)" = 0 ] && [ "$(owes)" = "fx-hooks.sh@$c1 " ] || { echo "$out"; owes; false; }'
rm -f "$A/.git/hooks-test/older/"*; tier "$c0" named=fx-hooks.sh
check "... one named runs all the same, and is owed a second run" '! off && [ "$ran" = 1 ] && [ "$(owes)" = "fx-hooks.sh@$c1 " ] || { echo "$out"; owes; false; }'
printf 'x\n' > "$O/other"; c2=$(save "another's change")
tier "$c1"
check "... not while the tools still lack the change" '[ "$ran" = 0 ] && ! again || { echo "$out"; false; }'
echo "$c1" > "$D/kept/commit"
tier "$c1" named=state-sync.sh
check "... nor in a run told which suites to run, which leaves it owed" '[ "$ran" = 0 ] && [ "$(owes)" = "fx-hooks.sh@$c1 " ] || { echo "$out"; false; }'
# (red in a file of its own, so that the suite's hook does not change: the suite reads `red-fx` as it runs)
printf 'red-fx\n' > "$O/.gitignore"; printf '[ ! -e "$(dirname "$0")/../../red-fx" ]\n' >> "$O/tests/hooks/test-fx-hooks.sh"; c2=$(save "a suite that can be red"); : > "$O/red-fx"
out=$(mk "$O" hooks-test HOOKS_OWN="$c2")
check "... but once they hold it, in a batch that did not touch the guard, and a red leaves it owed" 'again && [ "$(runs "$O" fx-hooks)" = 1 ] && [ "$(owes)" = "fx-hooks.sh@$c1 " ] && case $out in *"HOOK TESTS FAILED: fx-hooks.sh"*) true ;; *) false ;; esac || { echo "$out"; false; }'
rm "$O/red-fx"; v=red; tier "$c2"
check "... as any red does" 'again && [ "$ran" = 1 ] && [ "$(owes)" = "fx-hooks.sh@$c1 " ] || { echo "$out"; owes; false; }'
v=ok; tier "$c2"
check "... a green ends it" 'again && [ "$ran" = 1 ] && [ -z "$(owes)" ] || { echo "$out"; false; }'
tier "$c2"
check "... for good" '! again && [ "$ran" = 0 ] || { echo "$out"; false; }'
printf '# shell\n' >> "$O/scripts/hooks/fx-hooks.sh"; c3=$(save "a change of the guard's shell alone")
tier "$c2"
check "a change the tools are not built from was judged as it stands: nothing is owed" '[ "$ran" = 1 ] && [ -z "$(owes)" ] || { echo "$out"; false; }'
# r805: A SUITE CHANGED WITH ITS GUARD'S RUST ASKS FOR WHAT OLDER TOOLS DO NOT DO. Catches the red of check-5120 (2026-12-31): S3339 had changed
# both, develop held them, and the tools were still those of before it
# Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
printf '// new wording\n' > "$O/rust/guard/session/src/guards/fx_hooks.rs"; printf '# asks for it\n' >> "$O/tests/hooks/test-fx-hooks.sh"; c4=$(save "a guard and its suite")
tier "$c3"
check "a suite changed with its guard's Rust is put off on older tools, and owed" 'off && [ "$ran" = 0 ] && [ "$(owes)" = "fx-hooks.sh@$c4 " ] || { echo "$out"; owes; false; }'
rm -f "$A/.git/hooks-test/older/"*; printf '# more shell\n' >> "$O/scripts/hooks/fx-hooks.sh"; c5=$(save "its script, once develop holds both")
tier "$c4"
check "... and where develop holds both and the tools lag it" 'off && [ "$ran" = 0 ] && [ "$(owes)" = "fx-hooks.sh@$c5 " ] || { echo "$out"; owes; false; }'
echo "$c5" > "$D/kept/commit"; tier "$c5"
check "... to run once they hold it" 'again && ! off && [ "$ran" = 1 ] && [ -z "$(owes)" ] || { echo "$out"; owes; false; }'
c3=$c5
rm "$D/older"; printf '// two\n' > "$O/rust/guard/session/src/guards/fx_hooks.rs"; save "Rust again" > /dev/null
tier "$c3"
check "... nor where the tools are this tree's own code" '[ "$ran" = 1 ] && [ -z "$(owes)" ] || { echo "$out"; false; }'

gone_world
}

case_edited_meanwhile() {
green_world
# Asserts HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content.
# Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
# 524 T92: A FILE EDITED WHILE THE SUITES RUN IS STAMPED GREEN BY NEITHER STAMP. The suites were keyed as the run started and the hook
# paths hashed as it ended, so an edit in between was stamped with no suite run on it. fx-hooks' suite here appends to the file that
# `edit-fx` names as it runs. The long wordings of the two shards are recorded where they were rendered, so no run is made for that alone.
suite "$A" fx-hooks "the old wording of fx"
printf '%s\n[ ! -f "$r/edit-fx" ] || by_hand "echo \047# edited\047 >> $r/$(cat "$r/edit-fx")"\n' "$by_hand" >> "$A/tests/hooks/test-fx-hooks.sh"
cp "$A/scripts/hooks/fx-hooks.sh" "$D/fx-kept"; cp "$A/scripts/state-sync.sh" "$D/sync-kept"; rm -f "$A/.git/area-stamp"
echo scripts/state-sync.sh > "$A/edit-fx"
out=$(mk "$A" hooks-test)
check "a hook edited after its suite was decided leaves the hooks area unstamped, and says so" '[ ! -e "$A/.git/area-stamp" ] && case $out in *"no hooks stamp written: a hook path changed while the suites ran"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/sync-kept" "$A/scripts/state-sync.sh"; echo scripts/hooks/fx-hooks.sh > "$A/edit-fx"
echo "# this run's own content" >> "$A/scripts/hooks/fx-hooks.sh"; cp "$A/scripts/hooks/fx-hooks.sh" "$D/fx-kept"
out=$(mk "$A" hooks-test)
check "a hook edited while its own suite runs leaves the area unstamped too" '[ ! -e "$A/.git/area-stamp" ] && case $out in *"no hooks stamp written"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/fx-kept" "$A/scripts/hooks/fx-hooks.sh"; rm "$A/edit-fx"
picks "$A" fx-hooks.sh
check "... and its suite runs again once the edit is put back, never skipped as green" 'way_is fx-hooks.sh=run'
echo scripts/hooks/fx-hooks.sh > "$A/edit-fx"
out=$(export KARO_GATE_FRESH="$D/the-runners-build"; mk "$A" hooks-test SUITE=fx-hooks)
check "a run of the one suite hands it no gate that its caller was started by" '[ "$(tail -n 1 "$D/ran/a-fx-hooks")" = "ran " ]'
check "a run of the one suite stamps nothing either, and says so" 'case $out in *"changed while it ran, so nothing is stamped"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/fx-kept" "$A/scripts/hooks/fx-hooks.sh"; rm "$A/edit-fx"

# repair r599 (batch lane-567): A SKIPPED SUITE'S RENDERING IS TAKEN WHEN THE SKIP IS DECIDED. The run checked a skipped suite's keyed
# rendering was there, then read it only after the fan-out, minutes on; another tree's green run in between wrote its own rendering of
# that suite and removed the oldest past the bound (hookrun.sh, stamp_keep), and gather failed "no rendering at its stamp's key is
# left" (shell-check-hooks and source-block-hooks, lane-567-2, 2026-12-17). Here land-tooling's suite, its wording the same, changes
# so it runs, and its run removes state-sync's keyed renderings as that other tree's run did; state-sync is skipped at its stamp.
s0=$(runs "$A" state-sync)
PAD='' suite "$A" land-tooling "the wording of land-tooling"
printf '%s\nby_hand "rm -f $r/.git/hooks-test/rendered/state-sync.sh@*"\n' "$by_hand" >> "$A/tests/hooks/test-land-tooling.sh"
# (the same run has the two suites of the case below)
suite "$A" makefile-layout "the wording of a suite whose name is no file"; suite "$A" stray "the wording of a suite no name runs"
out=$(mk "$A" hooks-test)
check "a rendering removed by another run during the fan-out does not fail the skipped suite's gather" '[ "$(runs "$A" state-sync)" = "$s0" ] && [ "$(runs "$A" land-tooling)" -ge 2 ] && case $out in *"no rendering at its stamp"*|*"guard-messages-store"*) echo "$out"; false ;; *) true ;; esac'
check "... and the skipped suite's wording is still in the tree's store" 'grep -q "the wording of state-sync" "$A/.git/hooks-test/messages/state-sync.sh.jsonl"'

# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
# 496 T31: A ROSTER NAME THAT IS NO FILE RUNS ITS SUITE. The loop passed over every roster path the tree lacks (475 T03), and so each name
# that stands for a suite alone: test-verify-wait-layout.sh (then test-queue-and-wait-layout.sh) last ran on 2026-12-02, test-makefile-layout.sh never. And a suite no name
# runs is refused by the run itself, its other suites run all the same.
check "a roster name that is no file runs its suite" '[ "$(runs "$A" makefile-layout)" = 1 ]'
check "a suite on no roster fails the run, named" '[ "$(runs "$A" stray)" = 0 ] && case $out in *"SUITE ON NO ROSTER: test-stray.sh"*"hooks-test FAILED:"*"suite-on-no-roster"*) true ;; *) echo "$out"; false ;; esac'
rm "$A/tests/hooks/test-stray.sh"

# A LIGHT TREE RUNS ITS SUITE AS A BUILDER TREE DOES (500 T18, the GM 2026-12-21): 500 T09 had skipped it there, its messages left to
# the landing tier; the suite now runs on develop's kept guard (test-karo-gate.11.sh holds the shim to it, no cargo run)
git -C "$A" worktree add -q --detach "$D/light9" HEAD
out=$(mk "$D/light9" guard-messages SUITE=fx-hooks)
check "a light tree's SUITE= runs its suite once, nothing skipped" '[ "$(runs "$D/light9" fx-hooks)" = 1 ] && case $out in *"a light tree"*) echo "$out"; false ;; *"fx-hooks"*"green"*) true ;; *) echo "$out"; false ;; esac'

gone_world
}

case_red_runs() {
green_world
printf '#!/bin/sh\necho "case 3: FAILED"\nexit 1\n' > "$A/tests/hooks/test-fx-hooks.sh"
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "a red suite fails the run with its log, nothing judged" '[ "$rc" != 0 ] && case $out in *"case 3: FAILED"*) true ;; *) echo "$out"; false ;; esac'
out=$(mk "$A" hooks-test SUITE=fx-hooks); rc=$?
check "hooks-test SUITE= fails on that suite red, with its log" '[ "$rc" != 0 ] && case $out in *"case 3: FAILED"*"hooks-test: test-fx-hooks.sh is red"*) true ;; *) echo "$out"; false ;; esac'

# 501 T77: THE RECIPE'S SHELL ENDED MID-RUN STILL PRINTS ITS SUMMARY - lane-648's (2026-12-22) was ended by another session's pkill, and
# make said only Terminated with five suites red. One suite here ends the fixture's own recipe shell (the parent of the nearest xargs
# above it) and is red; another ends its own runner, so it has no verdict. Each finds
# its process by the fixture's own path in the command line, never one of the run this suite is itself part of (a suite's user namespace
# cannot read another process's cwd).
above() { printf '#!/bin/sh\np=$$\nwhile [ "$p" -gt 1 ]; do case $(tr "\\0" " " < "/proc/$p/cmdline") in %s) break ;; esac; p=$(sed "s/.*) //" "/proc/$p/stat" | cut -d" " -f2); done\n[ "$p" -gt 1 ] || exit 3\n' "$1"; }
fxrun="$(cd "$A" && pwd -P)/tests/hooks/hookrun.sh --swept"
{ above "\"xargs \"*\"$fxrun\"*"; printf 'q=$(sed "s/.*) //" "/proc/$p/stat" | cut -d" " -f2)\n[ "$q" -gt 1 ] && kill -TERM "$q"\necho "case 9: red as the run is ended"\nexit 1\n'; } > "$A/tests/hooks/test-fx-hooks.sh"
{ above "*\"$fxrun\"*"; printf 'kill -TERM "$p"\nsleep 5\n'; } > "$A/tests/hooks/test-state-sync.sh"
out=$(mk "$A" hooks-test | sed 's/\x1b\[[0-9;]*m//g'; exit "${PIPESTATUS[0]}"); rc=$?
check "a signal to the recipe leaves the run red with its red suite named by its log" '[ "$rc" != 0 ] && case $out in *"HOOK TESTS FAILED: fx-hooks.sh (whole log kept: "*"case 9: red as the run is ended"*) true ;; *) echo "$out"; false ;; esac'
check "... and says so, naming the suite with no verdict" 'case $out in *"hooks-test was ended by a signal: every red suite so far is above; with no verdict: state-sync.sh"*"hooks-test FAILED: fx-hooks.sh ended-by-signal"*) true ;; *) echo "$out"; false ;; esac'
gone_world
}

# seconds of each, by `make suite-lines` (2027-01-02, load 20 to 57): the longest is dealt first
declare -A WEIGHT=([case_one_suite]=13 [case_trees]=13 [case_edited_meanwhile]=12 [case_older_tools]=8 [case_red_runs]=6 [case_tier]=6)
CASES=(case_trees case_one_suite case_tier case_older_tools case_edited_meanwhile case_red_runs)
run_parts 4

echo "parts.3: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
