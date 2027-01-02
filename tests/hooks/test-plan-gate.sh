#!/usr/bin/env bash
# test-plan-gate.sh - the companion suite for plan-gate.sh (rust/guard/guide/04-writing-a-guard.md: a guard without one turns
# the gate red). It drives the push refusal against a fixture repository rather than grepping it: a grep
# proves a branch EXISTS, not that it fires. The module's own cases are rust/gate/crates/plan/src/plan/.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$HERE/makefile.sh"  # names_in_tests
GATE="$HERE/../../scripts/gates/plan-gate.sh"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch FIX
# ISOLATE THE CENSUS (feature 169): a recording guard's fixtures never land in the live guard log.
GUARD_LOG_DIR="$FIX/guard-log"; export GUARD_LOG_DIR
# the first run starts the gate's launcher, and the later ones ask the program it named, as a push's do (534 T40)
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
. "$HERE/../../scripts/hooks/lib/gate-ask.sh"; unset KARO_GATE_ASKS; gate_asks_open
trap 'rm -rf "$FIX"; gate_asks_close' EXIT

pass=0; fail=0
ok() { if [ "$1" = "$2" ]; then pass=$((pass+1)); echo "ok    $3"; else fail=$((fail+1)); printf '  FAIL %s: got %s want %s\n' "$3" "$1" "$2"; fi; }
g() { git -C "$FIX/repo" -c user.name=t -c user.email=t@example.com "$@"; }
run() { ( cd "$FIX/repo" && env -u PLAN_REVIEW_OK "$@" "$GATE" "$BASE..HEAD" >/dev/null 2>&1 ); echo $?; }
run_with() { ( cd "$FIX/repo" && PLAN_REVIEW_OK="$1" "$GATE" "$BASE..HEAD" >/dev/null 2>&1 ); echo $?; }

mkdir -p "$FIX/repo/.settings" && g init -q
names_in_tests "$HERE/../.." "$FIX/repo" || exit 1  # the project's names, read where the gate is started (S3316)
# for a tool built before 534 T02, which promotion runs the suites on: without it such a tool reads develop-to-main and asks no review (534 T05 takes it out)
printf '[review-tier]\nstate = "builder"\n' > "$FIX/repo/.settings/switches.toml"
echo base > "$FIX/repo/README"; g add -A; g commit -q -m base; BASE=$(g rev-parse HEAD)
D="$FIX/repo/specs/open/features/243-x"; mkdir -p "$D"
commit() { g add -A; g commit -q -m "$1"; }
# the record stands in the common directory, where the gate reads it (S1518)
review() { mkdir -p "$FIX/repo/.git/karo-plan-reviews"; printf '{"plan_sha256": "%s", "decisions": [], "verdict": "%s"}\n' "$(sha256sum "$D/plan.md" | cut -d' ' -f1)" "$1" > "$FIX/repo/.git/karo-plan-reviews/${D##*/}.json"; }

# 1. a delta that touches no feature is quiet
ok "$(run)" 0 "no feature touched"

# 2. a feature with no ticked task - a plan being drafted - passes (spec D3)
printf -- '- [ ] T01 plan review\n- [ ] T02 build\n' > "$D/tasks.md" && task_files "$D"; commit draft
ok "$(run)" 0 "no ticked task passes"

# 3. a ticked task with no plan.md refuses (D5) - and a HAND tick counts (D4)
printf -- '- [x] T01 plan review\n- [ ] T02 build\n' > "$D/tasks.md" && task_files "$D"; commit hand-tick
ok "$(run)" 1 "ticked with no plan refuses"

# 4. a plan with no review refuses, and the refusal is recorded under its rule
printf '# plan\n' > "$D/plan.md"; commit plan
ok "$(run)" 1 "ticked with no review refuses"
grep -lq '"rule": "plan-review-missing"' "$GUARD_LOG_DIR"/*.json 2>/dev/null; ok $? 0 "the refusal is recorded"

# 5. a current CLEAR review passes
review CLEAR; commit clear
ok "$(run)" 0 "a current CLEAR review passes"

# 5b. an escape carried where the gate owes nothing is not honored (feature 451 T262: a standing reason rode pushes that owed
# nothing in 7 of 12 replays, so 155 of 160 records named a cause the gate never had): one line, the push proceeds, no record
# the gate's own lines alone (S3130): karo-gate.sh adds a notice where develop's kept build is older than the tree; pipefail keeps the gate's status
said="$(cd "$FIX/repo" && PLAN_REVIEW_OK='unfilled template sections of tasks not started' "$GATE" "$BASE..HEAD" 2>&1 | grep '^plan-gate:')"; ok $? 0 "a clean gate with an escape passes"
ok "$said" "plan-gate: the plan gate owes nothing - drop PLAN_REVIEW_OK" "the escape is told to go"
ok "$(run_with x)" 0 "a bare token on a clean gate is told the same, not asked for a reason"
ok "$(find "$FIX/repo/.git/karo-records/bypass-log/" -name '*.json' 2>/dev/null | wc -l)" 0 "no bypass record on a clean gate"
ok "$(grep -l 'plan-review-ok\|PLAN_REVIEW_OK-no-reason' "$GUARD_LOG_DIR"/*.json 2>/dev/null | wc -l)" 0 "no escape in the guard log on a clean gate"

# 6. a plan edited after its review refuses (FR-004)
printf '# plan\n\n**P9 - a later narrowing.**\n' > "$D/plan.md"; commit edit
ok "$(run)" 1 "a stale review refuses"
# 6b. an honored escape's record carries what the gate held: the feature, its rule and the blocks' headings (feature 451 T262)
printf '# plan\n\n## The bath house\n\n**P9 - a later narrowing.**\n' > "$D/plan.md"; commit heading
ok "$(run_with 'the later narrowing is withdrawn next')" 0 "a stale review is escaped with a reason"
record="$(find "$FIX/repo/.git/karo-records/bypass-log/" -name '*.json' | head -1)"
grep -q '"feature": "specs/open/features/243-x"' "$record" && grep -q '"rule": "plan-review-stale"' "$record" && grep -q '"## The bath house"' "$record"; ok $? 0 "the record names the feature, the rule and the block held"


# 7. a current BLOCKED review refuses (FR-005)
review BLOCKED; commit blocked
ok "$(run)" 1 "a BLOCKED review refuses"

# 8. the escape must SAY WHY, and a reason discharges it and is recorded in the clone's bypass records
ok "$(run_with x)" 1 "a bare token is refused"
ok "$(run_with 'a superseded plan nobody will implement')" 0 "a reason discharges it"
[ -n "$(find "$FIX/repo/.git/karo-records/bypass-log/" -name '*.json' 2>/dev/null)" ]; ok $? 0 "the reason lands in the clone's run records (.git/karo-records/bypass-log/)"   # GUARD_EDIT_OK: 2026-10-02 - in its month folder now
grep -lq '"rule": "plan-review-ok"' "$GUARD_LOG_DIR"/*.json 2>/dev/null; ok $? 0 "the escape is recorded"

# 9. a gate that could not run is no clean gate: its kept build removed under it, `plan push` printed nothing and the push landed (r785)
# Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
mkdir -p "$FIX/lost/scripts/gates" "$FIX/lost/scripts/hooks/lib" && cp "$GATE" "$FIX/lost/scripts/gates/"
printf '. "%s/guardlog.sh"\n' "$(cd "$HERE/../../scripts/hooks/lib" && pwd)" > "$FIX/lost/scripts/hooks/lib/guardlog.sh"
cp "$HERE/../../scripts/hooks/lib/gate-ask.sh" "$FIX/lost/scripts/hooks/lib/"
printf '#!/usr/bin/env bash\n[ "$1" != plan ] || exit 127\nexec "%s" "$@"\n' "$(cd "$HERE/../../scripts/gates" && pwd)/karo-gate.sh" > "$FIX/lost/scripts/gates/karo-gate.sh"; chmod +x "$FIX/lost/scripts/gates/karo-gate.sh"
GATE="$FIX/lost/scripts/gates/plan-gate.sh"
said="$(cd "$FIX/repo" && env -u PLAN_REVIEW_OK "$GATE" "$BASE..HEAD" 2>&1)"; ok $? 1 "a gate that could not run refuses"
ok "$said" "plan-gate: karo-gate plan push failed (exit 127, above), so what this push owes is unknown - run it again" "the refusal says the gate failed"
grep -lq '"rule": "gate-unanswered"' "$GUARD_LOG_DIR"/*.json 2>/dev/null; ok $? 0 "that refusal is recorded"

printf 'test-plan-gate: %d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
