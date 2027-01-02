#!/usr/bin/env bash
# Tests for scripts/gates/static-run.sh (`make static`, feature 468 T17): every step runs and every red is reported together - a
# lint red no longer hides the coverage, dead-code, spec-lint and audit steps after it - the steps run side by side, and LINT_OWN
# reaches `rust lint --own`.
# Run: tests/hooks/test-static-run.sh   (exit 0 = all green)
#
# Each case runs static-run.sh, which a start of make took six times over (case 4 alone asks what make hands it: 534 T28), in a fixture git tree holding this tree's Makefile and static-run.sh, a stub gate launcher
# (scripts/gates/karo-gate.sh) that records its calls and fails the steps the case names, and a stub of karo-guard.sh.
set -uo pipefail
unset LINT_OWN  # `make land`'s gate exports it to every suite; a case that wants it sets it itself
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$HERE/../.."
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T; trap 'rm -rf "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
. "$HERE/seen.sh"
source "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # makefile_text, makefile_copy: the Makefile with its pieces (S1813)

# a fixture tree: $1 its directory
fixture() {
  local d=$1; mkdir -p "$d/scripts/gates" "$d/scripts/hooks"
  makefile_copy "$SRC" "$d"
  [ -e "$SRC/scripts/gates/static-run.sh" ] && cp "$SRC/scripts/gates/static-run.sh" "$d/scripts/gates/"
  git -C "$d" init -q
  # the stub gate: STUB_RED holds the words of each red step's call, one a line; STUB_WAIT_<k> makes a step wait for another's start
  cat > "$d/scripts/gates/karo-gate.sh" <<'EOF'
#!/usr/bin/env bash
d=${0%/*}; [ "$1" = log ] && { echo "$*" >> "$d/usage"; exit 0; }
[ "$1" = measure ] && { echo "$*" >> "$d/phases"; exit 0; }
# the main-tree guard's layout ask (463 T069; since 476 T96 make static's `| guard` asks `layout main-checkout` alone in every tree), not a step:
# unlogged, exit 2 as a binary built before T076 answers (red before r111: 18 calls where the 17 steps ran)
[ "$1" = layout ] && exit 2
# whether the project lists a step: STUB_UNLISTED holds the names it does not, STUB_LIST_CODE any other answer; a question, not a step
if [ "$1 $2" = "check listed" ]; then case " ${STUB_UNLISTED:-} " in *" $3/$4 "*) exit 1 ;; esac; exit "${STUB_LIST_CODE:-0}"; fi
echo "$*" >> "$d/calls"
case "$*" in "rust lint"*) touch "$d/lint.started" ;; "rust cover"*) touch "$d/cover.started" ;; esac
if [ -n "${STUB_PAIR:-}" ]; then
  case "$*" in
    "rust lint"*) for _ in $(seq 1 100); do [ -e "$d/cover.started" ] && break; sleep 0.05; done; [ -e "$d/cover.started" ] || { echo "lint ran alone"; exit 3; } ;;
    "rust cover"*) for _ in $(seq 1 100); do [ -e "$d/lint.started" ] && break; sleep 0.05; done; [ -e "$d/lint.started" ] || { echo "cover ran alone"; exit 3; } ;;
  esac
fi
# STUB_SEE_LINT: coverage runs until lint's own Phase line is written, so a line written only at the run's end is caught
if [ -n "${STUB_SEE_LINT:-}" ]; then
  case "$*" in
    "rust cover"*) for _ in $(seq 1 100); do grep -q ':rust lint:' "$d/phases" 2>/dev/null && break; sleep 0.05; done
      grep -q ':rust lint:' "$d/phases" 2>/dev/null || { echo "rust-checks: cover saw no lint line while it ran"; exit 3; } ;;
  esac
fi
[ -z "${STUB_HOLD:-}" ] || sleep "$STUB_HOLD"
while IFS= read -r w; do
  [ -n "$w" ] || continue
  case "$*" in "$w"*) echo "rust-checks: $w FAILED on rust/stub"; exit 1 ;; esac
done <<< "${STUB_RED:-}"
echo "ran $*"
EOF
  printf '#!/usr/bin/env bash\necho "guard $*" >> "${0%%/*}/../gates/calls"\n' > "$d/scripts/hooks/karo-guard.sh"
  chmod +x "$d/scripts/gates/"*.sh "$d/scripts/hooks/karo-guard.sh"
}

echo "== 1. lint and coverage both red: both reported, every step after them run =="
# Asserts COVERAGE_FLOOR_FULL.whole_gate_full.
fixture "$T/a"
out=$(cd "$T/a" && STUB_RED=$'rust lint\nrust cover' bash scripts/gates/static-run.sh 2>&1); rc=$?
[ "$rc" != 0 ] && ok "the run is red (exit $rc)" || no "the run is red" "(exit $rc)"
seen out -q 'lint FAILED on rust/stub' && ok "lint's red is shown" || no "lint's red is shown" "$out"
seen out -q 'cover FAILED on rust/stub' && ok "coverage's red is shown" || no "coverage's red is shown" "$out"
seen out -q 'static FAILED: 2 of 21 steps red - rust lint, rust cover' \
  && ok "the last line names both reds" || no "the last line names both reds" "$(tail -3 <<< "$out")"
for w in "rust dead" "check spec-lint --delta" "check comment-form --tree" "check audit-register --delta" "check guard-deps" "check coverage-marks" "check tree-scans" "guard deps --check" "make-docs . --check"; do
  grep -q "^$w" "$T/a/scripts/gates/calls" 2>/dev/null && ok "the step after the reds ran: $w" || no "the step after the reds ran: $w"
done
n=$(wc -l < "$T/a/scripts/gates/calls" 2>/dev/null || echo 0)
[ "$n" = 21 ] && ok "all 21 steps ran" || no "all 21 steps ran" "($n)"
grep -qx 'log usage --tool static-run --kind check --outcome refused' "$T/a/scripts/gates/usage" 2>/dev/null \
  && ok "the red run is recorded refused" || no "the red run is recorded refused" "$(cat "$T/a/scripts/gates/usage" 2>/dev/null)"

echo "== 2. all green: exit 0, each step's output under its header =="
fixture "$T/b"
out=$(cd "$T/b" && bash scripts/gates/static-run.sh 2>&1); rc=$?
[ "$rc" = 0 ] && ok "the run is green" || no "the run is green" "(exit $rc) $out"
seen out -q 'static: all 21 steps green' && ok "the green line" || no "the green line" "$(tail -2 <<< "$out")"
seen out -q '== static: rust dead ==.* green [0-9.]* s' && ok "a step's header" || no "a step's header"
seen out -q '^ran rust dead$' && ok "a step's output shown" || no "a step's output shown"
# Asserts RUST_FORMATTED_ON_COMMIT.once_at_commit: the word by which a builder's tree asks no format
grep -qx 'rust format --check --by-hand' "$T/b/scripts/gates/calls" && ok "the format check is marked by hand" \
  || no "the format check is marked by hand" "$(grep format "$T/b/scripts/gates/calls")"
grep -qx 'log usage --tool static-run --kind check --outcome passed' "$T/b/scripts/gates/usage" 2>/dev/null \
  && ok "the green run is recorded passed" || no "the green run is recorded passed" "$(cat "$T/b/scripts/gates/usage" 2>/dev/null)"

echo "== 3. the steps run side by side: lint and coverage each wait to see the other start =="
fixture "$T/c"
out=$(cd "$T/c" && STUB_PAIR=1 bash scripts/gates/static-run.sh 2>&1); rc=$?
[ "$rc" = 0 ] && ok "lint and cover ran at once" || no "lint and cover ran at once" "$(grep -E 'alone|FAILED' <<< "$out")"

echo "== 4. LINT_OWN reaches rust lint --own, in one wide slot (468 T225); a red outside the Rust steps is named =="
fixture "$T/d"
out=$(cd "$T/d" && STUB_RED='check conflict --tracked' make --no-print-directory static LINT_OWN=origin/main 2>&1); rc=$?
grep -qx 'rust lint --own origin/main --wide' "$T/d/scripts/gates/calls" && ok "lint --own origin/main" || no "lint --own origin/main" "$(grep lint "$T/d/scripts/gates/calls")"
seen out -q 'static FAILED: 1 of 21 steps red - check conflict --tracked' && ok "a non-Rust red named" || no "a non-Rust red named" "$(tail -2 <<< "$out")"

echo "== 5. each step writes its own Phase line the moment it ends: a red's kept log and first findings, while coverage still runs =="
fixture "$T/e"
out=$(cd "$T/e" && STUB_SEE_LINT=1 STUB_RED='rust lint' bash scripts/gates/static-run.sh 2>&1); rc=$?
seen out -q 'cover saw no lint line' && no "lint's line written while coverage ran" "$(grep -E 'saw no' <<< "$out")" \
  || ok "lint's line written while coverage ran"
seen out -q 'static FAILED: 1 of 21 steps red - rust lint' && ok "only lint red" || no "only lint red" "$(tail -2 <<< "$out")"
P="$T/e/scripts/gates/phases"
n=$(grep -c 'event-log phase' "$P" 2>/dev/null || echo 0)
[ "$n" = 21 ] && ok "one Phase line a step" || no "one Phase line a step" "($n)"
line=$(grep ':rust lint:' "$P" 2>/dev/null)
grep -Eq -- "--root $T/e --src static .*static:[0-9.]+:[0-9.]+:1:rust lint:karo-static-failed/[^ ]+-5-p[0-9]+\.log$" <<< "$line" \
  && ok "the red line: step, span, code, name, kept log" || no "the red line: step, span, code, name, kept log" "$line"
grep -q -- '--finding rust-checks: rust lint FAILED on rust/stub' <<< "$line" && ok "the red line's first finding" || no "the red line's first finding" "$line"
kept=$(sed -n 's/.*:rust lint:\(karo-static-failed\/[^ ]*\)$/\1/p' <<< "$line")
[ -n "$kept" ] && grep -q 'rust lint FAILED on rust/stub' "$T/e/.git/$kept" 2>/dev/null \
  && ok "the kept log holds the step's output, in the common git directory" || no "the kept log holds the step's output" "$kept"
green=$(grep ':rust dead:' "$P" 2>/dev/null)
grep -Eq ':0:rust dead:$' <<< "$green" && ! grep -q -- '--finding' <<< "$green" && ok "a green line: code 0, no log, no findings" \
  || no "a green line: code 0, no log, no findings" "$green"

echo "== 6. a wait -n that names no step ends the run red with one line, not a loop =="
fixture "$T/f"
# BASH_ENV stands a failing wait in front of the script's own
printf 'wait() { [ "${1:-}" != -n ] || return 127; builtin wait "$@"; }\n' > "$T/f/env.sh"
out=$(cd "$T/f" && BASH_ENV="$T/f/env.sh" STATIC_ROOT="$T/f" timeout 20 bash scripts/gates/static-run.sh 2>&1); rc=$?
[ "$rc" = 1 ] && ok "the run ends red" || no "the run ends red" "(exit $rc)"
[ "$out" = 'static FAILED: wait -n named no finished step, 21 of 21 still listed' ] && ok "one line says why" || no "one line says why" "$(head -5 <<< "$out")"

echo "== 7. a TERM ends the run without a bare wait, which bash can loop in =="
fixture "$T/g"
# a bare wait here never returns, as bash's does on a step it has reaped and still lists
printf 'wait() { [ $# != 0 ] || while :; do sleep 0.1; done; builtin wait "$@"; }\n' > "$T/g/env.sh"
( cd "$T/g" && BASH_ENV="$T/g/env.sh" STATIC_ROOT="$T/g" STUB_HOLD=3 exec bash scripts/gates/static-run.sh > "$T/g/out" 2>&1 ) & pid=$!
for _ in $(seq 1 100); do [ -e "$T/g/scripts/gates/calls" ] && break; sleep 0.05; done
kill -TERM "$pid"
for _ in $(seq 1 100); do kill -0 "$pid" 2>/dev/null || break; sleep 0.05; done
kill -KILL "$pid" 2>/dev/null; wait "$pid"; rc=$?
[ "$rc" = 143 ] && ok "the stopped run ends" || no "the stopped run ends" "(exit $rc) $(head -5 "$T/g/out")"

echo "== 8. a step the project does not list is left out; one whose list cannot be read stays in =="
fixture "$T/h"
out=$(cd "$T/h" && STUB_UNLISTED="checks/question-size commands/claims" bash scripts/gates/static-run.sh 2>&1); rc=$?
[ "$rc" = 0 ] && seen out -q 'static: all 19 steps green' && ok "the two unlisted are left out" || no "the two unlisted are left out" "$(tail -2 <<< "$out")"
grep -qE '^(check question-size|claims )' "$T/h/scripts/gates/calls" && no "neither is asked" || ok "neither is asked"
fixture "$T/i"
out=$(cd "$T/i" && STUB_LIST_CODE=2 STUB_RED='check question-size' bash scripts/gates/static-run.sh 2>&1); rc=$?
seen out -q 'static FAILED: 1 of 21 steps red - check question-size --all' && ok "an unreadable list hides no step" || no "an unreadable list hides no step" "$(tail -2 <<< "$out")"

echo "== 9. quick's document checks: a step the project does not list ends green unasked, one it lists or cannot tell is asked =="
# only the project's own steps are asked about here, each line run as make lists it
fixture "$T/j"
LINES=$(cd "$T/j" && make -n --no-print-directory _doc-checks | grep 'check listed')
C="$T/j/scripts/gates/calls"
own='check question-size|record check glossary|check partial-citations'
each() { ( cd "$T/j" && : > "$C" && while IFS= read -r l; do sh -c "$l" >/dev/null 2>&1 || echo "red: $l"; done <<< "$LINES" ); }
red=$(STUB_UNLISTED="checks/question-size commands/record checks/partial-citations" each)
[ -z "$red" ] && [ ! -s "$C" ] && ok "none asked, all green" || no "none asked, all green" "$red $(cat "$C")"
red=$(each)
[ -z "$red" ] && [ "$(grep -cE "^($own)" "$C")" = 3 ] && ok "all three asked where listed" || no "all three asked where listed" "$red $(cat "$C")"
red=$(STUB_LIST_CODE=2 STUB_RED='record check glossary' each)
[ "$(grep -c '^red: ' <<< "$red")" = 1 ] && [ "$(grep -cE "^($own)" "$C")" = 3 ] && ok "an unreadable list hides no refusal" || no "an unreadable list hides no refusal" "$red"

echo "== 10. quick's engine line runs only where the project has the building-programs target =="
fixture "$T/k"
programs() { ( cd "$T/k" && : > scripts/gates/calls && sh -c "$(make -n --no-print-directory _quick | grep 'switches map-skip')" >/dev/null 2>&1; cat scripts/gates/calls ); }
sed -i '/^building-programs[ ]*:/,/^$/d' "$T/k/Makefile" "$T/k"/scripts/make/*.mk
out=$(programs); [ -z "$out" ] && ok "no target, not asked" || no "no target, not asked" "$out"
printf '\nbuilding-programs:\n\t@true\n' >> "$T/k/Makefile"
out=$(programs); grep -q '^switches map-skip' <<< "$out" && ok "asked where the target is" || no "asked where the target is" "$out"

echo "== 11. a project with no launcher of its own is checked by those beside the script; one that has them, by its own =="
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
fixture "$T/l"
mkdir "$T/m" && git -C "$T/m" init -q
out=$(cd "$T/m" && bash "$T/l/scripts/gates/static-run.sh" 2>&1); rc=$?
[ "$rc" = 0 ] && [ "$(wc -l < "$T/l/scripts/gates/calls")" = 21 ] && ok "all 21 steps by the script's build" || no "all 21 steps by the script's build" "(exit $rc) $(tail -2 <<< "$out")"
fixture "$T/n"; : > "$T/l/scripts/gates/calls"
out=$(cd "$T/n" && bash "$T/l/scripts/gates/static-run.sh" 2>&1); rc=$?
[ "$rc" = 0 ] && [ ! -s "$T/l/scripts/gates/calls" ] && [ "$(wc -l < "$T/n/scripts/gates/calls")" = 21 ] && ok "its own where it has them" || no "its own where it has them" "(exit $rc) $(tail -2 <<< "$out")"

echo
echo "static-run: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
