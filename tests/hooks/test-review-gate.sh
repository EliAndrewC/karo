#!/usr/bin/env bash
# Tests for review-gate.sh (docs/process/feature-work/part-1.md, and the settlement-review mandate).
# Run: tests/hooks/test-review-gate.sh   (exit 0 = all green)
#
# TWO DIRECTIONS (rust/guard/guide/04-writing-a-guard.md). Section 2 carries the cases that must NOT block, and they
# matter more here than anywhere else in the repo: a shipping gate that fires on correct work stops a
# push at the END of a feature, when the session most wants it over with, which is exactly when a
# bypass gets reached for without much thought.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GATE="$HERE/../../scripts/gates/review-gate.sh"
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T
trap 'rm -rf "$T"' EXIT
# GUARD_EDIT_OK: feature 169 - review-gate.sh records since 168, and this suite was the one that got
# missed, because it is not a `*-hooks.sh` file and the isolation was added to nine suites by hand.
# Measured cost: 24 of the live census's 113 entries were this file's `F900` fixtures, in the
# census that is the input to every future tuning decision. Hangs off $T so the trap above cleans it.
export GUARD_LOG_DIR="$T/guard-log"

# EVERY FIXTURE IN THE NEW SHAPE (476 T70): a checkout `$T/<name>` holding the git common directory, and its coordinator's tree
# `tree <name>` - a worktree under the checkout's `.worktrees/`, the pool's registry naming it - where the gate runs, as every
# push does; the checkout holds no branch, so its tree takes any. From the tree the common directory is `$G` (the checkout's `.git`,
# `$T/<name>/.git`): the verdicts, the started-task mark, the landing mark and the fixture's own files are there.
WT=.worktrees/coordinator
G=../../.git
tree() { case $1 in */*) printf '%s/%s' "$T" "$1" ;; *) printf '%s/%s/%s' "$T" "$1" "$WT" ;; esac; }  # a fixture's, or a path under $T
checkout() {  # name: the checkout, made and entered, its base still to commit
  rm -rf "$T/$1"; mkdir -p "$T/$1"; cd "$T/$1" || return 1
  git init -q .; git config user.email t@t; git config user.name t; echo .worktrees/ >> .git/info/exclude
}
treed() {  # name: the base committed as main, the coordinator's tree made on `work` and registered, and entered
  git add -A; git commit -qm base; git branch -q -M main; git checkout -q --detach
  git worktree add -q -b work "$WT" main
  printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$(tree "$1")" > .git/builder-pool.json
  cd "$(tree "$1")" || return 1
}

# A repo with a base on `main`, then a `work` branch to change on.
mkrepo() {
  checkout "$1"
  echo base > seed.txt
  # the gate reads the pushed tree's ENGINE KEY by this target (248)
  printf 'engine-key:\n\t@printf k\n' > Makefile
  treed "$1"; mkdir -p specs/open/features/900-x .tooling/logs  # (git carries no empty directory into the tree)
  git update-ref refs/remotes/origin/main main
}

# THE PROJECT'S SIDE IS A STAND-IN (main r777): which reviews a change owes, and whether a drawing is current, is answered by a project's own
# listed programs (`.settings/project/`), and this project lists none; the map project's are tested beside their code. The launcher reads the
# lists of its own tree, never of the tree it is asked about, so the gate runs here beside a launcher that hands those asks to one program
# where the fixture is `mapped`, and every other ask to the real one. The program answers each ask with the file of that name in the
# checkout's `.git/answers/`,
# which `answer` writes and `owed` fills with units; what is set aside or reviewed it writes to the deferred record as it was told.
STAND_IN="$T/project.sh"
cat > "$STAND_IN" <<'SH'
#!/bin/sh
at=../../.git/answers record=.tooling/logs/deferred-reviews.jsonl
say() { [ ! -s "$at/$1" ] || cat "$at/$1"; }
case " $* " in
  *" --landing-mark on "*) touch ../../.git/glyph-landing ;;
  *" --check-declared "*) say declared; [ ! -s "$at/declared" ] || exit 1 ;;
  *" --check-drawn "*) say drawn; [ ! -s "$at/drawn" ] || exit 1 ;;
  *" --undrawn "*) say undrawn ;;
  *" --verdicts "*) say owed ;;
  " deferred "*) [ ! -e "$at/record-fails" ] || { echo "the record is not writable" >&2; exit 1; }; mkdir -p .tooling/logs; echo "$*" >> "$record" ;;
  " cohort port "*) say port ;;
  " pool "*) say drawn-from ;;
  *) exit 2 ;;
esac
SH
LAUNCHER="$(cd "$HERE/../../scripts/gates" && pwd)/karo-gate.sh"
mkdir -p "$T/programs" "$T/project/scripts/gates" "$T/project/scripts/hooks"; cp "$GATE" "$HERE/../../scripts/gates/work-range.sh" "$T/project/scripts/gates/"
# (the library copied, not linked: its log writer asks the launcher two folders up, which by a link is the real one)
cp -r "$HERE/../../scripts/hooks/lib" "$T/project/scripts/hooks/lib"
# (and the names its settings give, for a tree that gives none)
mkdir -p "$T/project/.settings/project"; cp "$HERE/../../.settings/project/names.toml" "$T/project/.settings/project/"
cat > "$T/project/scripts/gates/karo-gate.sh" <<SH
#!/bin/sh
[ ! -d ../../.git/answers ] || case "\$1 \${2:-}" in
  "reviews owed" | "reviews deferred") shift; exec sh "$STAND_IN" "\$@" ;;
  "cohort port" | "pool drawn-from") exec sh "$STAND_IN" "\$@" ;;
esac
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# each word's first ask starts the real launcher; then the launcher is asked once which program answers that word, and it is asked itself (535 T10)
# (it answers some asks itself, so the real launcher's program is not named for the gate's later asks: 535 T18)
unset KARO_GATE_NAME_TO
at="$T/programs/\$1"
if [ ! -s "\$at" ]; then
  mkdir "\$at.first" 2>/dev/null && exec "$LAUNCHER" "\$@"
  KARO_GATE_PRINT_FRESH=1 "$LAUNCHER" "\$1" < /dev/null > "\$at.\$\$" 2>/dev/null && mv "\$at.\$\$" "\$at"
fi
read -r program 2>/dev/null < "\$at"; [ -x "\$program" ] || exec "$LAUNCHER" "\$@"
export KARO_GATE_TREE="${LAUNCHER%/scripts/gates/*}"; exec "\$program" "\$@"
SH
chmod +x "$T/project/scripts/gates/karo-gate.sh"
GATE="$T/project/scripts/gates/review-gate.sh"
mapped() {  # the project has reviews of its own work, in the tree one stands in
  mkdir -p "$G/answers"; answer port integrated; echo work >> seed.txt; git add -A; git commit -qm work
}
answer() { printf '%s' "${2:+$2$'\n'}" > "$G/answers/$1"; }  # <ask> <answer>; none clears it
owed() { printf '%s\t%s\t%s\t%s\t%s\t%s\tthe well is new to m\n' "$1" "${2:-hamlet}" "${3:-none}" "${4:--}" "${5:--}" "${6:-no}"; }  # <unit> <map's kind> <verdict> <its engine key> <the sheet's content> <carried>
UNIT=glyph-check--well--m

check() { # label repo expected
  local rc out; out=$( cd "$(tree "$2")" && "$GATE" main..HEAD 2>&1 ); rc=$?
  if { [ "$3" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$3" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $3, rc=$rc)"; tail -n 15 <<<"$out"; FAIL=$((FAIL+1)); fi
}

ruling() { printf '{"trigger": "round:spec-fidelity|900-x#1@6", "kind": "round", "ruling": "%s", "why": "w", "utc": "t", "spec_sha": "%s"}\n' "$1" "${2:-$SHA}" > specs/open/features/900-x/arbiter.jsonl; }
prerepo() {  # a repo whose main already holds specs/open/features/900-x/spec.md with the given body
  checkout "$1"; mkdir -p specs/open/features/900-x
  echo base > seed.txt; printf '%s' "$2" > specs/open/features/900-x/spec.md
  treed "$1"
}

said() { ( cd "$(tree "$1")" && "$GATE" main..HEAD 2>&1 ); }
has() {  # label, repo, condition (run in the repo; a here-string, never a pipe into `grep -q`, which pipefail fails on its SIGPIPE)
  if ( cd "$(tree "$2")" && eval "$3" ); then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; FAIL=$((FAIL+1)); fi
}
case_1() {
echo "1. IT FIRES on work that skipped a mandated review"
# Asserts SPEC_REVIEWED_BEFORE_BUILD.unreviewed_refused.
# GUARD_EDIT_OK: feature 165 - these three fixtures now ship the spec ALONGSIDE another file, which is
# what shipping a spec means. Before the GM ruling they committed the spec ALONE, and that shape is
# now the NUMBER CLAIM and is exempt - so as written they would have been testing the exemption while
# claiming to test the requirement. The property they exist for is unchanged and still proved: a spec
# that travels with any other change carries a verdict or the push stops.
mkrepo a; echo "# spec" > specs/open/features/900-x/spec.md; echo work >> seed.txt; git add -A; git commit -qm s
check "a spec with no fidelity verdict" a blocked

# Asserts SPEC_VERDICT_READ_ONCE.line_names_review.
# The two shapes the bare `grep FAITHFUL` used to let through (feature 156, 2026-08-29). The first is
# the dangerous one: a spec a reviewer REJECTED shipped as if it had passed.
mkrepo b2; printf '# spec\n\n## Review history\n- **Round 1 (2026-08-29): NOT FAITHFUL.** FR-003 carved out a case.\n' > specs/open/features/900-x/spec.md
echo work >> seed.txt; git add -A; git commit -qm s
check "a spec whose only verdict is NOT FAITHFUL" b2 blocked

mkrepo b3; printf '# spec\n\nThe word FAITHFUL must never be written here by the author.\n' > specs/open/features/900-x/spec.md
echo work >> seed.txt; git add -A; git commit -qm s
check "a spec that merely MENTIONS the word in prose" b3 blocked

# Asserts SPEC_VERDICT_READ_ONCE.ruling_stands.
# GUARD_EDIT_OK: feature 379 amendment 2 - the round arbiter's accept on the spec's review stands in for FAITHFUL
# the ruling carries the spec's hash (hm_arbiter.spec_body_sha): it stands only while the spec reads as it was ruled on
SHA=$(printf '# spec' | sha256sum | cut -d' ' -f1)   # the title and the sections; the header block is not hashed
mkrepo b4; printf '# spec\n\n**Status**: In progress\n\n## Review history\n- round 5: CHANGES REQUIRED\n' > specs/open/features/900-x/spec.md; ruling accept
echo work >> seed.txt; git add -A; git commit -qm s
check "a spec the round arbiter accepted past the cap ships" b4 ok
printf '# spec\n\n**Status**: Done 2026-10-10 - landed\n\n## Review history\n- round 5: CHANGES REQUIRED\n' > specs/open/features/900-x/spec.md; git add -A; git commit -qm done
check "...and still ships once its Status line says Done (a header line is no amendment)" b4 ok
printf '# spec\n\n**Status**: Done 2026-10-10 - landed: spec FAITHFUL, plan CLEAR, every task ticked; the gate green\n  and the report written\n\n## Review history\n- round 5: CHANGES REQUIRED\n' > specs/open/features/900-x/spec.md; git add -A; git commit -qm wrapped
check "...or a Status line wrapped onto two lines (plan review round 4)" b4 ok
mkrepo b5; printf '# spec\n\n## Review history\n- round 5: CHANGES REQUIRED\n' > specs/open/features/900-x/spec.md; ruling continue
echo work >> seed.txt; git add -A; git commit -qm s
check "...but a continue ruling is no verdict" b5 blocked
mkrepo b6; printf '# spec\n\n**Status**: In progress\n\n## Review history\n- round 5: CHANGES REQUIRED\n' > specs/open/features/900-x/spec.md; ruling process-fault
echo work >> seed.txt; git add -A; git commit -qm s
check "...a process-fault ruling stands in too" b6 ok
printf '# spec, amended\n\n## Review history\n- round 5: CHANGES REQUIRED\n- the ruling\n' > specs/open/features/900-x/spec.md; git add -A; git commit -qm amend
check "...but not for the spec once it is amended, whichever tree pushes it" b6 blocked

# feature 330: a FILED spec (status Filed, no tasks.md) is deferred work, not an implementation - it ships with other
# files and no verdict; the same spec given a tasks.md is being implemented and owes its verdict again
mkrepo f1; printf '# Feature Specification: x\n\n**Status**: Filed - from the backlog, 2026-10-08\n' > specs/open/features/900-x/spec.md
echo work >> seed.txt; git add -A; git commit -qm filed
check "a FILED spec with no tasks, alongside other work: no verdict owed" f1 ok
mkrepo f2; printf '# Feature Specification: x\n\n**Status**: Filed - from the backlog, 2026-10-08\n' > specs/open/features/900-x/spec.md
printf -- '- [ ] T01 build it\n' > specs/open/features/900-x/tasks.md && task_files specs/open/features/900-x; echo work >> seed.txt; git add -A; git commit -qm filed-with-tasks
check "...the same spec given tasks: the verdict is owed" f2 blocked
# the GM 2026-10-10: withdrawing a filed spec (no tasks.md) owes no verdict; a planned one withdrawn still does
mkrepo f3; printf '# Feature Specification: x\n\n**Status**: Withdrawn (the GM, 2026-10-10) - nothing to review. Was: Filed\n' > specs/open/features/900-x/spec.md
echo work >> seed.txt; git add -A; git commit -qm withdrawn
check "a WITHDRAWN spec with no tasks: no verdict owed" f3 ok
mkrepo f4; printf '# Feature Specification: x\n\n**Status**: Superseded by 901\n' > specs/open/features/900-x/spec.md
printf -- '- [ ] T01 build it\n' > specs/open/features/900-x/tasks.md && task_files specs/open/features/900-x; echo work >> seed.txt; git add -A; git commit -qm superseded-with-tasks
check "...a superseded spec that HAD tasks: the verdict is owed" f4 blocked

# the trial form was dropped (502 T20), its exemption with it: a brief that still says it runs owes the verdict as any spec does
mkrepo t1; printf '# Trial: x\n\n**Form**: trial\n\n**Status**: Running\n' > specs/open/features/900-x/spec.md; echo work >> seed.txt; git add -A; git commit -qm trial
check "a running brief of the dropped trial form, no verdict: owed" t1 blocked

echo
}

case_1b() {
echo "1b. THE NUMBER CLAIM passes, and only the number claim (feature 165, the GM ruling)"
# Asserts SPEC_REVIEWED_BEFORE_BUILD.number_claim_passes.
# Asserts SPEC_REVIEWED_BEFORE_BUILD.unreviewed_refused.
# CLAUDE.md requires the number to be claimed by pushing the new specs/open/features/NNN-slug/ the moment spec.md
# exists, because several sessions allocate numbers at once - and this gate refused exactly that push
# for lacking a verdict a one-minute-old spec cannot carry. Measured cost on 2026-08-30: one session
# lost 161 to a peer mid-review, renumbered to 162, then lost 163 the same way; the second renumber
# swept 67 files, 51 of them wrongly.
mkrepo n1; mkdir -p specs/open/features/901-new; printf '# a spec written one minute ago\n' > specs/open/features/901-new/spec.md
printf 'the GM said so\n' > specs/open/features/901-new/request.md; git add -A; git commit -qm claim
check "one new spec directory, no verdict: the claim passes" n1 ok

mkrepo n2; mkdir -p specs/open/features/901-new; printf '# spec\n' > specs/open/features/901-new/spec.md
echo work >> seed.txt; git add -A; git commit -qm claim-plus
check "...plus one file elsewhere: refused" n2 blocked

mkrepo n3; mkdir -p specs/open/features/901-new specs/open/features/902-other
printf '# spec\n' > specs/open/features/901-new/spec.md; printf '# spec\n' > specs/open/features/902-other/spec.md
git add -A; git commit -qm two-claims
check "...two new spec directories at once: refused" n3 blocked

# THE SPEC HAS TO PRE-EXIST IN MAIN for these two, and `mkrepo` cannot do that - it commits base
# before the spec is written, so a spec added on `work` is an ADDITION over main..HEAD, which IS the
# claim shape. The first draft of these two fixtures made exactly that mistake and passed for the
# wrong reason. Built by hand instead, with the spec in the BASE commit.
prerepo n4 '# spec

## Review history
Round 1 - FAITHFUL
'
printf '# spec\n\nthe verdict is gone\n' > specs/open/features/900-x/spec.md; git add -A; git commit -qm strip
check "...a MODIFIED existing spec losing its verdict: refused" n4 blocked

prerepo n5 '# a spec claimed earlier, still unreviewed
'
printf 'tasks\n' > specs/open/features/900-x/tasks.md && task_files specs/open/features/900-x; git add -A; git commit -qm implement
check "...and a LATER push into that directory still owes the verdict" n5 blocked

echo
# 498 T05: the features a push changes are asked of the one lookup, so one in specs/open/features/ is claimed and held as in specs/
mkrepo nl; mkdir -p specs/open/features/901-new; echo "# spec" > specs/open/features/901-new/spec.md; git add -A; git commit -qm claim
check "a new feature's directory in specs/open/features/ ALONE (the number claim)" nl ok
echo work >> seed.txt; git add -A; git commit -qm work
check "...with another file changed: its verdict is owed" nl blocked
has "...named where the spec stands" nl 'grep -qF "specs/open/features/901-new/spec.md" <<<"$(said nl)"'
# (the gate's script copied beside a stub launcher that fails: a named binary would be passed over for the tree's own)
mkdir -p "$T/nogate/scripts/gates"; cp "$GATE" "$T/nogate/scripts/gates/"; ln -s "$(cd "$HERE/../../scripts/hooks" && pwd)" "$T/nogate/scripts/hooks"
printf '#!/bin/sh\nexit 1\n' > "$T/nogate/scripts/gates/karo-gate.sh"; chmod +x "$T/nogate/scripts/gates/karo-gate.sh"
has "a gate that cannot name the changed features: refused, saying so" nl \
  'o=$("$T/nogate/scripts/gates/review-gate.sh" main..HEAD 2>&1); rc=$?; [ "$rc" != 0 ] && grep -q "the features this push changes are unknown" <<<"$o"'
}

case_2() {
echo "2. IT STAYS QUIET on work that did the reviews"
# Asserts SPEC_REVIEWED_BEFORE_BUILD.unreviewed_refused.
mkrepo c; printf '# spec\n\n## Review history\nRound 1 - FAITHFUL\n' > specs/open/features/900-x/spec.md
git add -A; git commit -qm s
check "a spec carrying a FAITHFUL verdict" c ok

# Asserts SPEC_VERDICT_READ_ONCE.line_names_review.
# The house's real shapes, taken verbatim from specs 127, 142 and 132 - a tightened check that fired
# on any of these would stop a push at the end of a feature, which section 2 exists to prevent.
mkrepo c2; printf '# spec\n\n**Status**: APPROVED by `spec-fidelity` (round 3, verdict FAITHFUL) - ready to implement\n' > specs/open/features/900-x/spec.md
git add -A; git commit -qm s
check "the Status-line form" c2 ok

mkrepo c3; printf '# spec\n\n- **2026-08-28, spec-fidelity round 2**: **FAITHFUL** - every clause carried.\n' > specs/open/features/900-x/spec.md
git add -A; git commit -qm s
check "the dated round-history form" c3 ok

# A spec that was rejected and then passed keeps both lines; the pass must still count.
mkrepo c4; printf '# spec\n\n- **Round 1: NOT FAITHFUL.** FR-010 was an enumeration.\n- **Round 3 (2026-08-25): FAITHFUL.** Nothing missing, nothing added.\n' > specs/open/features/900-x/spec.md
git add -A; git commit -qm s
check "a rejection followed by a pass" c4 ok

mkrepo e; echo hi > seed2.txt; git add -A; git commit -qm doc
check "a change touching neither" e ok

echo
}

case_3() {
echo "3. AN OWED REVIEW SHIPS ON ITS REVIEWER'S RECORD (feature 248)"
# Asserts GLYPH_CHECK_HOURLY.landing_due.
mkrepo r1; mapped
check "a project whose program owes nothing: ships" r1 ok
answer owed "$(owed $UNIT)"
check "a unit owed with no review recorded: refused" r1 blocked
has "...with its occasion" r1 'o=$(said r1); grep -q "$UNIT is owed and has no verdict record" <<<"$o" && grep -q "^Its occasion: the well is new to m" <<<"$o"'
has "...and the refusal offers the escape for another task's declared change, not for a mechanical sweep" r1 'o=$(said r1); grep -q "a drawing change another task declared" <<<"$o" && ! grep -q "mechanical sweep" <<<"$o"'
has "...and marks the work landing, so its glyph dispatch is due (375 amendment 9)" r1 '[ -f "$G/glyph-landing" ]'
answer owed "$(owed $UNIT hamlet NOT-REVIEWABLE k)"
check "a unit whose last verdict is NOT-REVIEWABLE: refused" r1 blocked
for v in PASS NEEDS-WORK; do answer owed "$(owed $UNIT hamlet $v k)"; check "a $v record at this engine key ships" r1 ok; done
answer owed "$(owed $UNIT hamlet PASS stale c1)"
check "a PASS record at ANOTHER key: refused" r1 blocked
has "...the review asked again" r1 'grep -q "dispatch it again" <<<"$(said r1)"'
answer owed "$(owed $UNIT hamlet PASS stale c1 yes)"
check "...and shipped where the verdict is carried to the sheet as it reads" r1 ok
# the round arbiter's ACCEPT on a unit stands for its verdict while the sheet reads as ruled (374 batch 5)
mkdir -p .tooling specs/open/features/902-a; echo '{"feature_directory":"specs/open/features/902-a"}' > .tooling/feature.json
echo "{\"trigger\":\"round:glyph-check|$UNIT@3\",\"unit\":\"$UNIT\",\"ruling\":\"accept\",\"why\":\"fixed\",\"content_key\":\"c2\"}" > specs/open/features/902-a/arbiter.jsonl
git add -A; git commit -qm ruled
answer owed "$(owed $UNIT hamlet NEEDS-WORK stale c2)"
check "a NEEDS-WORK record at another key ships on the arbiter's accept of the sheet as it reads" r1 ok
answer owed "$(owed $UNIT hamlet NEEDS-WORK stale c3)"
check "...and once the sheet changes after the ruling, it is refused" r1 blocked
# S1819 - the owed units are asked once, whatever their number, and no program is started for each: asked again for each unit, 39 asks
# took 65 s of a 169 s run
asks() { ( cd "$(tree "$1")" && env -u BASH_XTRACEFD PS4='+ ' bash -x "$GATE" main..HEAD 2>&1 ) | grep -cE "^\++ gate ($2)"; }
mkrepo r6; mapped; answer owed "$(owed $UNIT; owed glyph-check--pond--m)"
has "two units owed with no record: each refused, the list asked once for both" r6 '[ "$(grep -c "has no verdict record" <<<"$(said r6)")" = 2 ] && [ "$(asks r6 "reviews owed .*--verdicts")" = 1 ]'
answer owed "$(owed $UNIT hamlet PASS k; owed glyph-check--pond--m hamlet PASS k)"
has "...and with a record each, shipped, nothing asked for a unit alone" r6 'said r6 >/dev/null && [ "$(asks r6 "json-field|reviews prereq|pool find|arbiter unit")" = 0 ]'
# 294 D2, 449 T238: a change that declares no occasion, or names an element its map does not draw, is refused with the program's own words
answer declared "drawing or placement code moved (rust/phases/src/seat.rs)"
check "code moved with no occasion declared: refused" r6 blocked
has "...in the program's words" r6 'o=$(said r6); grep -q "does not declare its occasions" <<<"$o" && grep -q "moved (rust/phases/src/seat.rs)" <<<"$o"'
answer declared; answer drawn "names farmhous, which m's drawing does not hold"
check "a declared element the map's drawing does not hold: refused" r6 blocked
has "...in the program's words" r6 'o=$(said r6); grep -q "names an element its map does not draw" <<<"$o" && grep -q "names farmhous" <<<"$o"'
answer drawn
# Asserts REVIEW_OWED_ON_OCCASION.failed_ask_refused.
# S1819: AN ASK THAT FAILS REFUSES, each of them. The gate's script beside a launcher that fails the one ask named in ../../.git/fails, as a build
# of the tool that does not know the flag does, and hands every other to the real one
mkdir -p "$T/oldtool/scripts/gates"; cp "$GATE" "$T/oldtool/scripts/gates/"
# (the library copied, not linked: its log writer asks the launcher two folders up, which by a link is the real one, with no build for $T)
mkdir -p "$T/oldtool/scripts/hooks"; cp -r "$HERE/../../scripts/hooks/lib" "$T/oldtool/scripts/hooks/lib"
mkdir -p "$T/oldtool/.settings/project"; cp "$HERE/../../.settings/project/names.toml" "$T/oldtool/.settings/project/"
printf '#!/bin/sh\ncase " $* " in *" $(cat ../../.git/fails) "*) echo "unrecognized arguments: $(cat ../../.git/fails)" >&2; exit "$(cat ../../.git/fails-by 2>/dev/null || echo 2)" ;; esac\nexec "%s" "$@"\n' "$(dirname "$GATE")/karo-gate.sh" > "$T/oldtool/scripts/gates/karo-gate.sh"
chmod +x "$T/oldtool/scripts/gates/karo-gate.sh"
failing() { # repo, the ask that fails: refused, the ask named and its own words shown
  local o rc; o=$(cd "$(tree "$1")" && echo "$2" > "$G/fails" && "$T/oldtool/scripts/gates/review-gate.sh" main..HEAD 2>&1); rc=$?
  [ "$rc" != 0 ] && grep -q "reviews owed .*$2\` failed, so the reviews this push owes are unknown" <<<"$o" && grep -q "unrecognized arguments: $2" <<<"$o"
}
answer drawn-from rust/phases/src/seat.rs
for a in --verdicts --check-declared --check-drawn --undrawn; do has "a tool that fails the ask $a: refused, its own words shown" r6 "failing r6 $a"; done
answer drawn-from; printf 'map:\n\t@touch ../../.git/redrawn; : > ../../.git/answers/undrawn\n' >> Makefile; answer undrawn $'hamlet\tpool/hamlets/m'
has "...asked too where the tool cannot say whether a drawing is made from the change" r6 \
  'echo drawn-from > "$G/fails"; "$T/oldtool/scripts/gates/review-gate.sh" main..HEAD > /dev/null 2>&1; [ -f "$G/redrawn" ]'
# S1989: the arbiter's two yes-or-no asks too: a tool that fails is no missing verdict, and no missing ruling
mkrepo r6c; printf '# spec\n\n## Review history\nRound 1 - FAITHFUL\n' > specs/open/features/900-x/spec.md; echo work >> seed.txt; git add -A; git commit -qm s
gone() { ( cd "$(tree "$1")" && echo "$2" > "$G/fails" && "$T/oldtool/scripts/gates/review-gate.sh" main..HEAD 2>&1 ); }  # the gate's words where ask $2 fails
has "a reviewed spec, the tool failing: refused as unknown with the tool's words, not as unreviewed" r6c \
  'o=$(gone r6c spec-owes); rc=$?; [ "$rc" != 0 ] && grep -q "spec-owes. failed (exit 2)" <<<"$o" && grep -q "unrecognized arguments: spec-owes" <<<"$o" && ! grep -q "has no fidelity verdict" <<<"$o"'
has "...in the guard log by its own rule" r6c 'grep -rq "spec-unknown" "$GUARD_LOG_DIR"'
has "...and shipped once the tool answers" r6c 'gone r6c none'
has "...a tool that ends 1, as the launcher's own refusals do, has its words under the refusal" r6c \
  'echo 1 > "$G/fails-by"; o=$(gone r6c spec-owes); rc=$?; [ "$rc" != 0 ] && grep -q "The tool also said: unrecognized arguments: spec-owes" <<<"$o"'
answer_r6() { ( cd "$(tree r6)" && answer owed "$(owed $UNIT hamlet PASS old c1)" ); }; answer_r6
has "a stale verdict, the ask for the arbiter's ruling failing: refused, saying so" r6 \
  'o=$(gone r6 unit-ruled); rc=$?; [ "$rc" != 0 ] && grep -q "unit-ruled. failed (exit 2)" <<<"$o" && grep -q "unrecognized arguments: unit-ruled" <<<"$o"'
has "...and with the ask answered, the review is asked again" r6 'o=$(gone r6 none); [ $? != 0 ] && grep -q "dispatch it again" <<<"$o" && ! grep -q "unit-ruled. failed" <<<"$o"'

mkrepo g; echo "# spec" > specs/open/features/900-x/spec.md; git add -A; git commit -qm s
if ( cd "$(tree g)" && REVIEW_GATE_OK="superseded before implementation" "$GATE" main..HEAD >/dev/null 2>&1 ); then
  echo "  ok      the documented escape"; PASS=$((PASS+1))
else echo "  FAIL    the escape did not work"; FAIL=$((FAIL+1)); fi

# GUARD_EDIT_OK: 2026-09-26 - ANOTHER SESSION'S PUSH IS NOT THIS TREE'S CHANGE. The default range was two-dot, a tree
# diff, and the gate runs before the pull: a map another session pushed after this tree synced read as ours.
mkrepo mv; echo tool > tool.sh; git add -A; git commit -qm tooling
git checkout -q main; mkdir -p specs/open/features/900-x; echo "# spec" > specs/open/features/900-x/spec.md; git add -A; git commit -qm "another session's spec"; git update-ref refs/remotes/origin/main main; git checkout -q work
if ( cd "$(tree mv)" && "$GATE" >/dev/null 2>&1 ); then
  echo "  ok      main took a spec with no verdict after this tree synced: the default range does not charge it here"; PASS=$((PASS+1))
else echo "  FAIL    another session's spec was charged to this tree"; FAIL=$((FAIL+1)); fi
}

# undrawn <repo> <the `map` target's recipe>: a push that changes what a map is drawn from, the map not drawn since
undrawn() {
  mkrepo "$1"; printf 'map:\n\t@%s\n' "$2" >> Makefile; mapped
  answer drawn-from pool/hamlets/m/m.spec.json; answer undrawn $'hamlet\tpool/hamlets/m'
}
DRAWS='touch ../../.git/redrawn; : > ../../.git/answers/undrawn'
case_4() {
echo "4. A MAP NOT DRAWN AS IT STANDS IS REDRAWN BEFORE THE ASK (449 T231, T232)"
# Asserts REVIEW_OWED_ON_OCCASION.drawn_first.
undrawn u1 "$DRAWS"
check "a map edited and not redrawn, its redraw owing nothing: ships" u1 ok
has "...because the gate redrew it" u1 '[ -f "$G/redrawn" ]'
undrawn u2 'echo "the hamlet engine panicked: no seat for the well" >&2; exit 1'
check "a redraw that fails: refused" u2 blocked
has "...naming what the draw said and the fix" u2 'o="$(said u2)"; grep -q "the hamlet engine panicked" <<<"$o" && grep -q "make map MAP=pool/hamlets/m" <<<"$o"'
undrawn u3 'touch ../../.git/redrawn'
check "a redraw that leaves the drawing not current: refused" u3 blocked
has "...naming the map" u3 'grep -q "pool/hamlets/m is still not current" <<<"$(said u3)"'
# 462 T590: a change no drawing is drawn from asks for no redraw, whatever is not current
undrawn u4 "$DRAWS"; answer drawn-from
check "a push of nothing a drawing is drawn from ships" u4 ok
has "...nothing redrawn" u4 '[ ! -f "$G/redrawn" ]'
}

LOG=.tooling/logs/deferred-reviews.jsonl
case_5() {
echo "5. AT RUST-ONLY A HAMLET'S REVIEW IS SET ASIDE AND RECORDED (444 FR-023, 449 T232)"
# Asserts PORT_DEFERRED_REVIEWS_RECORDED.hamlet_waits.
# Asserts PORT_DEFERRED_REVIEWS_RECORDED.units_recorded.
# Asserts PORT_DEFERRED_REVIEWS_RECORDED.moved_hamlets_recorded.
mkrepo d1; mapped; answer port rust-only; answer owed "$(owed $UNIT)"
check "a hamlet's review owed at rust-only: set aside, ships" d1 ok
has "...its unit recorded with the hamlets moved, committed" d1 'grep -q -- "deferred set-aside .*--moved $UNIT" "$LOG" && [ -z "$(git status --porcelain -- "$LOG")" ]'
answer owed "$(owed glyph-check--gate--c compound)"
check "...a compound's is not: refused" d1 blocked
answer owed "$(owed $UNIT)"; touch "$G/answers/record-fails"
check "a review set aside that cannot be recorded: refused" d1 blocked
rm "$G/answers/record-fails"
# the escape skips the refusal, never the record
mkrepo d2; mapped; answer port rust-only; answer owed "$(owed $UNIT)"
echo "# spec" > specs/open/features/900-x/spec.md; git add -A; git commit -qm "a spec with no verdict"
has "an escaped push at rust-only ships, and records the unit it set aside, committed" d2 \
  'REVIEW_GATE_OK="superseded before implementation" "$GATE" main..HEAD >/dev/null 2>&1 && grep -q "$UNIT" "$LOG" && [ -z "$(git status --porcelain -- "$LOG")" ]'
# Asserts PORT_DEFERRED_REVIEWS_RECORDED.failed_draw_recorded.
undrawn d3 'echo "the hamlet engine panicked" >&2; exit 1'; answer port rust-only
check "a hamlet whose redraw fails at rust-only: ships" d3 ok
has "...recorded as not known" d3 'grep -q -- "--unknown pool/hamlets/m" "$LOG"'
undrawn d4 'touch ../../.git/redrawn'; answer port rust-only
check "a hamlet still not current after its redraw at rust-only: ships" d4 ok
has "...redrawn, and recorded as not known" d4 '[ -f "$G/redrawn" ] && grep -q -- "--unknown pool/hamlets/m" "$LOG"'
# Catches the gate holding to one project's kind, record and redraw where another's settings name their own (S3256).
# Asserts PORT_DEFERRED_REVIEWS_RECORDED.units_recorded.
undrawn d6 'exit 1'; answer port rust-only; answer owed "$(owed $UNIT sketch)"; answer undrawn $'sketch\tart/m'
printf 'sketch:\n\t@touch ../../.git/redrawn; exit 1\n' >> Makefile; mkdir -p .settings/project
printf '[review-gate]\nredraw = "sketch AT="\nwaits-kind = "sketch"\nwaits-log = ".tooling/logs/waits.jsonl"\n' > .settings/project/names.toml; git add -A; git commit -qm named
check "a project that names its own kind and redraw: its review waits, ships" d6 ok
has "...redrawn by the target it names" d6 '[ -f "$G/redrawn" ]'
answer owed "$(owed $UNIT hamlet)"; answer undrawn
check "...another kind does not wait there: refused" d6 blocked
# Asserts PORT_DEFERRED_REVIEWS_RECORDED.owed_until_reviewed.
mkrepo d5; mapped; echo "set aside before" > "$LOG"; echo "# spec" > specs/open/features/900-x/spec.md; git add -A; git commit -qm "a row open, and a spec with no verdict"
answer owed "$(owed $UNIT hamlet PASS k)"
check "a set-aside unit's review found on a push refused for another reason: refused" d5 blocked
has "...and its review not recorded, so it stays owed" d5 '! grep -q "deferred reviewed" "$LOG"'
git rm -q specs/open/features/900-x/spec.md; git commit -qm "the spec withdrawn"
check "...and ships once the reason is gone" d5 ok
has "...its review recorded, committed" d5 'grep -q "deferred reviewed .*$UNIT" "$LOG" && [ -z "$(git status --porcelain -- "$LOG")" ]'
}

case_6() {
echo "6. ONE LAUNCH FOR MANY ASKS (535 T18): the program the first ask's launcher names answers the rest, and where it names none each ask is a launch"
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
# Would catch an ask that loses its input, its exit or what the launcher tells a program, and one that runs a program that is gone or answers one area alone.
local A="$T/asks dir" L out; mkdir -p "$A/kept" "$A/area"; L="$A/launcher.sh"
printf '#!/bin/sh\necho "$KARO_GATE_TREE|$KARO_RECORD_PLACES_DIR|${KARO_GATE_KEPT:-}|$KARO_GATE_BUILD|$(cat)|$*"; exit 3\n' > "$A/kept/karo-gate"; chmod +x "$A/kept/karo-gate"
cp "$A/kept/karo-gate" "$A/area/karo-gate-land"; echo '{"commit": "c"}' > "$A/kept/karo-gate.build.json"
printf '#!/bin/sh\necho start >> "%s/starts"\n[ ! -s "%s/names" ] || printf "%%s\\n" "$(cat "%s/names")" "a tree" places "as kept" > "$KARO_GATE_NAME_TO"\n' "$A" "$A" "$A" > "$L"; chmod +x "$L"
starts() { [ ! -e "$A/starts" ] || grep -c . "$A/starts"; }
is() { if [ "$2" = "$3" ]; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1 (wanted [$2], got [$3])"; FAIL=$((FAIL+1)); fi; }
( . "$HERE/../../scripts/hooks/lib/gate-ask.sh"; gate_asks_open; trap gate_asks_close EXIT
  gate_ask "$L" a; gate_ask "$L" a; starts > "$A/none"
  echo "$A/area/karo-gate-land" > "$A/names"; gate_ask "$L" a; gate_ask "$L" a; starts > "$A/one-area"
  echo "$A/kept/karo-gate" > "$A/names"; gate_ask "$L" a; starts > "$A/named"
  cd "$A" && gate_ask ./launcher.sh b "c d" <<< in > "$A/said"; echo "$?" > "$A/rc"; starts > "$A/after"
  rm "$A/kept/karo-gate"; gate_ask "$L" a; starts > "$A/gone" ) < /dev/null
is "no program named: each ask is a launch" 2 "$(cat "$A/none")"
is "a program of one area: each ask is a launch" 4 "$(cat "$A/one-area")"
is "the whole program named, and the next ask starts no launcher" "5 5" "$(cat "$A/named" "$A/after" | paste -sd' ')"
is "...told what the launcher tells it, with its input and its words" 'a tree|places|as kept|{"commit": "c"}|in|b c d' "$(cat "$A/said")"
is "...and its exit is the ask's" 3 "$(cat "$A/rc")"
is "a program gone since: a launch again" 6 "$(cat "$A/gone")"
}

# GUARD_EDIT_OK: feature 383 amendment 4 (plan D28) - the sections as cases, run in parallel parts (tests/hooks/parts.sh)
CASES=(case_1 case_1b case_2 case_3 case_4 case_5 case_6)
declare -A WEIGHT=()
# shellcheck source=/dev/null
source "$HERE/parts.sh"
run_parts ${REVIEWGATE_PARTS:-4}

echo
echo "passed $PASS, failed $FAIL"
[ "$FAIL" -eq 0 ]
