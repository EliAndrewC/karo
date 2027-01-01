#!/usr/bin/env bash
# Tests for the review-round guard (rust/guard, replayed through its link) - a spec-fidelity round after the first reads the diff (feature 249).
# Run: tests/hooks/test-review-round-hooks.sh   (exit 0 = all green)
# GUARD_EDIT_OK: feature 249 - a NEW guard's companion suite.
#
# Every case drives the REAL hook with a REAL payload against a fixture clone, because a grep proves a
# call site exists and not that it fires.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
source "$(dirname "${BASH_SOURCE[0]}")/under-make.sh"  # under_make: an operation that asks for make, run under one (S2159)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$HERE/makefile.sh"  # names_in_tests
HOOK="$HERE/review-round-hooks.sh"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch GUARD_LOG_ROOT; export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
PASS=0; FAIL=0

scratch T; trap 'rm -rf "$GUARD_LOG_ROOT" "$T"' EXIT
FIX="$T/clone"; mkdir -p "$FIX/specs/open/features/301-fixture" "$FIX/specs/open/features/302-history"
git -C "$FIX" init -q 2>/dev/null
names_in_tests "$HERE/../.." "$FIX" "$T/plan-clone" "$T/section-clone" || exit 1  # the project's names, read where the guard is started (S3316)
cat > "$FIX/specs/open/features/301-fixture/spec.md" <<'EOF'
# Feature 301 - fixture

## Functional requirements

**FR-001 - the first requirement.** It stands.

## Review history

(none yet)
EOF
cp "$FIX/specs/open/features/301-fixture/spec.md" "$FIX/specs/open/features/302-history/spec.md"
cat >> "$FIX/specs/open/features/302-history/spec.md" <<'EOF'
- **Round 1 (2026-09-14), `spec-fidelity`: CHANGES REQUIRED**, one item, applied: FR-001 restated.
EOF
# the session transcript path the payload carries; its subagents dir holds two spec-fidelity transcripts
TP="$T/sess.jsonl"; SUB="$T/sess/subagents"; mkdir -p "$SUB"
transcript() { # transcript <file> <prompt> <final text>
  jq -nc --arg prompt "$2" --arg final "$3" '{"type": "user", "message": {"role": "user", "content": $prompt}}, {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "tool_use", "name": "Read"}]}}, {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": $final}]}}' > "$1"
}
transcript "$SUB/agent-1.jsonl" "MODE 2 review of specs/open/features/301-fixture" "## review\n\n1. FR-001 is vague and was ruled FAITHFUL nowhere.\n\n**CHANGES REQUIRED**"
touch -d '2026-01-01' "$SUB/agent-1.jsonl"

ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

agent() { # agent <subagent_type> <prompt> [transcript_path] -> the hook's stdout; rc via rc(), stderr in $T/err
  # GUARD_EDIT_OK: feature 249 - the rc goes through a file because callers capture stdout in a subshell
  jq -nc '{"session_id":"t-review-round","cwd":$ARGS.positional[2],"transcript_path":$ARGS.positional[3],"tool_name":"Agent","tool_input":{"subagent_type":$ARGS.positional[0],"prompt":$ARGS.positional[1],"description":"x"}}' --args -- "$1" "$2" "$FIX" "${3:-$TP}" \
    | ( cd "$FIX" && "$HOOK" pretool 2>"$T/err" ); echo $? > "$T/rc"
}
rc() { cat "$T/rc"; }
logged() { grep -rlq "\"rule\": *\"$1\"" "$GUARD_LOG_ROOT" 2>/dev/null || grep -rlq "$1" "$GUARD_LOG_ROOT" 2>/dev/null; }
state() { "$HOOK" state "$FIX" "$1"; }
prompt_of() { jq -r '.["hookSpecificOutput"]["updatedInput"]["prompt"]'; }

echo "1. what passes untouched"
# Asserts LATER_ROUND_READS_DIFF.mode_told_apart.
out=$(printf '{"session_id":"t-review-round","tool_name":"Bash","tool_input":{"command":"make done"}}' | ( cd "$FIX" && "$HOOK" pretool 2>/dev/null )); rc=$?
[ "$rc" -eq 0 ] && [ -z "$out" ] && ok "a Bash call is ignored" || no "a Bash call was not ignored" "(rc=$rc out=${out:0:40})"
out=$(agent settlement-review "review Inashiro, see specs/open/features/301-fixture")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "another agent type is ignored" || no "settlement-review was touched"
out=$(agent spec-fidelity "MODE 4: PLAN REVIEW of specs/open/features/301-fixture - read the whole plan.md")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "a MODE 4 plan review passes untouched" || no "MODE 4 was touched" "(out=${out:0:60})"
logged other-mode && ok "...recorded permitted/other-mode" || no "other-mode not recorded"
[ "$(state 301-fixture)" = "round=0 snapshot=no" ] && ok "...and took no snapshot" || no "MODE 4 took a snapshot" "($(state 301-fixture))"
out=$(agent spec-fidelity "MODE 1: EXCEPTION CHECK on specs/open/features/301-fixture - am I carving out a case?")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && [ "$(state 301-fixture)" = "round=0 snapshot=no" ] && ok "a MODE 1 exception check passes untouched, no snapshot" || no "MODE 1 was touched or snapshotted"
out=$(agent spec-fidelity-verify "MODE 4: PLAN REVIEW of specs/open/features/301-fixture - read the whole plan.md")
[ "$(rc)" -eq 0 ] && [[ $out == *"gives no verdict on a plan review"* ]] && [ "$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.subagent_type // ""')" = spec-fidelity ] && ok "a plan review sent to the twin goes to spec-fidelity, and says so" || no "a plan review started the twin" "(${out:0:200})"
out=$(agent spec-fidelity-verify "MODE 1: EXCEPTION CHECK on specs/open/features/301-fixture - am I carving out a case?")
[ "$(rc)" -eq 0 ] && [[ $out == *"gives no verdict on an exception check"* ]] && [ "$(state 301-fixture)" = "round=0 snapshot=no" ] && ok "...as does an exception check, no snapshot taken" || no "an exception check started the twin" "(${out:0:200})"
out=$(agent spec-fidelity "MODE 2 review of specs/open/features/999-nowhere")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "a feature the clone does not hold passes untouched" || no "a missing feature was touched"
logged no-feature && ok "...recorded permitted/no-feature" || no "no-feature not recorded"

echo "2. the first dispatch takes the snapshot silently"
# Asserts LATER_ROUND_READS_DIFF.snapshot_base.
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture against request.md")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "the first spec review is silent" || no "the first spec review emitted something" "(out=${out:0:60})"
[ "$(state 301-fixture)" = "round=1 snapshot=yes" ] && ok "...and left a snapshot at round 1" || no "no snapshot after the first dispatch" "($(state 301-fixture))"
logged first-round && ok "...recorded permitted/first-round" || no "first-round not recorded"
[ -d "$FIX/.git/review-round/301-fixture/snapshot" ] && ok "...under the clone's .git" || no "the state is not under .git"
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T24)

echo "3. the second dispatch is REWRITTEN into MODE 3 with the verdict and the diff"
# Asserts LATER_ROUND_READS_DIFF.later_round_rewritten.
printf '\n**FR-002 - the second requirement.** Added after round 1.\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
ORIG="MODE 3 round 2 of specs/open/features/301-fixture. Confirm the item; note the plan review question and any exception in plan.md; check every FR has an SC."
out=$(agent spec-fidelity "$ORIG")
[ "$(rc)" -eq 0 ] && ok "the dispatch is allowed" || no "the dispatch was refused" "(rc=$(rc))"
printf '%s' "$out" | jq empty 2>/dev/null && ok "...with valid JSON on stdout" || no "stdout is not valid JSON" "(${out:0:80})"
P=$(printf '%s' "$out" | prompt_of 2>/dev/null)
case "$P" in "MODE 3 (VERIFY) - round 2 of feature 301-fixture"*) ok "...the prompt opens with the MODE 3 preamble naming round 2";; *) no "the preamble is missing or names the wrong round" "(${P:0:80})";; esac
seen P -q '^+\*\*FR-002' && ok "...carrying the diff of the change" || no "the diff does not show FR-002 added"
seen P -q 'FR-001 is vague' && ok "...and the previous verdict verbatim from the transcript" || no "the previous verdict is not in the preamble"
seen P -q 'SIBLING-VERDICT' && no "a sibling feature's review was taken as this feature's verdict" || ok "...never a newer review of another feature that only mentions it"
seen P -q 'VERBATIM from the reviewer' && ok "...marked as the reviewer's own words" || no "the verdict is not marked verbatim"
tail_ok=$(case "$P" in *"=== The session's prompt follows ==="$'\n'"$ORIG") echo yes ;; *) echo no ;; esac)
[ "$tail_ok" = yes ] && ok "...and ends with the session's prompt unchanged" || no "the session's prompt was altered or lost"
seen out -q '"additionalContext"' && ok "...with a context line saying so" || no "no additionalContext on the rewrite"
logged mode-3-preamble && ok "...recorded rewrote/mode-3-preamble" || no "mode-3-preamble not recorded"
[ "$(state 301-fixture)" = "round=2 snapshot=yes" ] && ok "...state advanced to round 2" || no "state did not advance" "($(state 301-fixture))"
seen P -q 'plan review' && ok "the MODE 3 prompt that mentions plan review, exception and plan.md was still rewritten (round 2's own shape)" || no "the mention-words case did not carry through"


# GUARD_EDIT_OK: 535 T15 - the later rounds, the verdict, the history, the escape, the routing, the mode line, a plan review's
# rounds and the arbiter's rulings are the guard's Rust tests (rust/guard/session/src/guards/review_round_hooks/). This suite
# keeps what a run alone proves: the first dispatches, one whole rewrite, one refusal through the gate's launcher, one owed
# trigger on disk, and the plan tool's recorder with the guard.

# GUARD_EDIT_OK: feature 253 - new cases for the operation the guard gained (the old value is looked for before
# a later round is spent); no existing case changes.
echo "10. a criterion left behind its rewritten requirement: the round is refused before it is spent; a dropped word alone is told"
# Asserts LATER_ROUND_READS_DIFF.spent_when_sent.
# Asserts STALE_TERMS_SEARCHED.searched_before_sent.
# Asserts STALE_TERMS_SEARCHED.reason_passes.
# GUARD_EDIT_OK: feature 253 - the fixture spec ends in its Review history, which the search rightly skips, so
# the new lines open a section of their own.
printf '\n## More requirements\n\n| `gizmo` | sonnet | high |\n\n**FR-009** `gizmo` runs on Sonnet at high effort.\n\n**SC-009** (FR-009) a run at high effort is seen.\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
# A builder's tree asks develop's kept gate, which may be older than the guard here, so a stand-in gives the search's answers: the number
# of candidates and of criteria, then the list. The search's own tests hold that it prints them so (stale_terms/tests.rs).
answers() { mkdir -p "$T/$1/tool"; printf '#!/bin/bash\nprintf "%%s\\n" "%s" "%s"\n' "$2" "$3" | tee "$T/$1/tool/karo-gate" > "$T/$1/tool/karo-gate-rest"; chmod +x "$T/$1/tool/"*; }
answers held "1 1" "spec.md:11 SC-009 cites FR-009"
out=$(agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")  # the lines added are in the snapshot now
sed -i 's/runs on Sonnet at high effort/runs on Opus at low effort/' "$FIX/specs/open/features/301-fixture/spec.md"
before=$(state 301-fixture)
out=$(KARO_GATE_TARGET="$T/held" KARO_GATE_CARGO=/bin/false agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
[ "$(rc)" -eq 2 ] && [ -z "$out" ] && ok "FR-009 is rewritten and SC-009 still says high effort: the dispatch is REFUSED" || no "a criterion left behind was dispatched to a reviewer" "(rc=$(rc))"
grep -q 'spec.md:[0-9]' "$T/err" && grep -q 'SC-009' "$T/err" && grep -q 'FR-009' "$T/err" && ok "...naming the line, the criterion and the requirement" || no "the refusal does not name the candidate"
grep -q 'STALE_TERMS_OK' "$T/err" && grep -q 'then dispatch again' "$T/err" && ok "...and both ways on" || no "the refusal does not say what to do"
[ "$(state 301-fixture)" = "$before" ] && grep -q 'Sonnet at high' "$FIX/.git/review-round/301-fixture/snapshot/spec.md" && ok "...with no round counted and the snapshot unmoved" || no "a refused dispatch moved the state"
logged stale-terms && ok "...recorded blocked/stale-terms" || no "stale-terms not recorded"
sed -i 's/runs on Opus at low effort/runs on Sonnet at high effort/' "$FIX/specs/open/features/301-fixture/spec.md"  # put back, so the search finds nothing below

# GUARD_EDIT_OK: feature 379 amendment 2 (the GM 2026-10-10) - past five rounds a spec review goes to the round arbiter, not the GM
echo "10. a spec review's sixth round waits for the round arbiter (feature 379, FR-007)"
# Asserts LATER_ROUND_READS_DIFF.pass_restarted.
mkdir -p "$FIX/.tooling"; printf '{"feature_directory": "specs/open/features/301-fixture"}' > "$FIX/.tooling/feature.json"
SR="$FIX/.git/review-round/301-fixture/round"
transcript "$SUB/agent-10.jsonl" "MODE 3 of specs/open/features/301-fixture" "## round\n\n1. still vague.\n\n**CHANGES REQUIRED**"
touch -d '2030-01-01' "$SUB/agent-10.jsonl"
echo 5 > "$SR"; echo 1 > "$FIX/.git/review-round/301-fixture/pass"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture, the next round")
[ "$(rc)" -eq 2 ] && grep -q "make arbiter-bundle" "$T/err" && grep -q "round 6" "$T/err" && ok "round 6 is refused, naming the arbiter bundle" || no "round 6 was not held" "(rc=$(rc)) $(head -c 200 "$T/err")"
[ "$(cat "$SR")" = 5 ] && ok "...spending nothing (the round stays 5)" || no "the held round was counted" "($(cat "$SR"))"
grep -q 'round:spec-fidelity|301-fixture#1@6' "$FIX/.git/arbiter-owed.json" && ok "...and the trigger is owed" || no "no owed trigger"

# 451 T240: 449 T432's sequence through the REAL recorder - `make decide`'s section review records by TASK=, which wrote no
# block_reviews row for a BLOCKED verdict, so two BLOCKED rounds counted none and the third dispatch went unheld
echo "12. a section review's two BLOCKED verdicts, recorded by the plan tool, hold its third dispatch"
GATE="$HERE/../../scripts/gates/karo-gate.sh"
SC="$T/section-clone"; mkdir -p "$SC/specs/open/features/386-y" "$SC/specs/open/features/387-z" "$SC/.tooling"; git -C "$SC" init -q 2>/dev/null
printf '# plan\n\n## T14 the toe\n\n- the wet toe on the fan (GUESS)\n\n## T15 the wells\n\n- a well\n' > "$SC/specs/open/features/386-y/plan.md"
printf -- '- [ ] T14 the toe\n- [ ] T15 the wells\n' > "$SC/specs/open/features/386-y/tasks.md" && task_files "$SC/specs/open/features/386-y"
printf '\n### T14 the toe\n\n- the wet toe on the fan (GUESS)\n' >> "$SC/specs/open/features/386-y/tasks/F386.T14.md" # a task's section stands in its own file
printf -- '- [ ] T01 elsewhere\n' > "$SC/specs/open/features/387-z/tasks.md" && task_files "$SC/specs/open/features/387-z"
printf '{"feature_directory": "specs/open/features/386-y"}' > "$SC/.tooling/feature.json"
printf '{"feature": "386-y", "task": "T14"}' > "$SC/.git/active-task"
SECTION="MODE 4: PLAN REVIEW of one task's section - feature 386-y, task T14 (a decision preflight, feature 375 FR-003a), on its bundle: read $T/plan-386-y-T14/MANIFEST.md and the files beside it, and nothing in the repository."
sagent() { jq -nc '{"session_id":"t-rr-section","cwd":$ARGS.positional[1],"tool_name":"Agent","tool_input":{"subagent_type":"spec-fidelity","prompt":$ARGS.positional[0]}}' --args -- "$1" "$SC" | ( cd "$SC" && "$HOOK" pretool 2>"$T/err" ); echo $? > "$T/rc"; }
blocked_verdict() { # what the reviewer records: the section's digest, a NOT LEGITIMATE narrowing ($1 its id)
  sha=$( cd "$SC" && "$GATE" plan section-sha 386-y T14 | tr -d '[:space:]' )
  jq -nc --arg sha "$sha" --arg id "$1" '{"section_sha256": $sha, "decisions": [{"id": $id, "summary": "the toe left unmeasured", "class": "narrowing", "ruling": "NOT LEGITIMATE", "asks_more": true, "why": "w"}]}' > "$T/verdict.json"
  ( cd "$SC" && under_make "$GATE" plan record-task 386-y T14 "$T/verdict.json" --as spec-fidelity ) >/dev/null 2>"$T/rec-err" || no "the plan tool refused the verdict" "$(head -c 200 "$T/rec-err")"
}
# Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
sagent "$SECTION"; [ "$(rc)" -eq 0 ] && ok "round 1 is dispatched" || no "round 1 was held" "(rc=$(rc))"
blocked_verdict D1
sagent "$SECTION"; [ "$(rc)" -eq 0 ] && ok "round 2 is dispatched (round 1 BLOCKED)" || no "round 2 was held" "(rc=$(rc))"
# ...a NOT-REVIEWABLE return records nothing, and is no round (ask:449-T432-plan-round3)
sagent "$SECTION"; [ "$(rc)" -eq 0 ] && ok "a dispatch after a return that recorded nothing is still round 2" || no "an unrecorded return was counted" "(rc=$(rc))"
blocked_verdict D2
sagent "$SECTION"
[ "$(rc)" -eq 2 ] && grep -q "BLOCKED: round 3 of T14's plan review" "$T/err" && grep -q 'make arbiter-bundle TRIGGER="round:spec-fidelity|plan:386-y#T14@3' "$T/err" && grep -q 'round:spec-fidelity|plan:386-y#T14@3' "$SC/.git/arbiter-owed.json" && ok "the third dispatch is refused, naming make arbiter-bundle and its trigger" || no "the third section round was not held" "(rc=$(rc)) $(head -3 "$T/err")"
echo
echo "test-review-round-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
