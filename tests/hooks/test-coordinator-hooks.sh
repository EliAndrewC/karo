#!/usr/bin/env bash
# test-coordinator-hooks.sh - prove coordinator-hooks still bites (feature 461 T129): the MAIN session, in a clone with a builder
# pool, is refused COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes, a write of specs/open/features/<feature>/spec.md or plan.md, naming the spec-cycle dispatch, COORDINATOR_ONLY_ORCHESTRATES.code_writes, a write under rust/ or
# scripts/, naming make builder-brief, COORDINATOR_ONLY_ORCHESTRATES.carries, make carry in its clone without CARRY_HERE_OK, and (461 T255) an Edit or Write of any
# other file but tasks.md, request.md, the reviewer notes and the ledger, and a script over the lane's logs; a shell write is
# judged as an Edit is; (477 T273) a small Edit of a .md doc passes, told its make file-staged filing. Never refused: request.md, tasks.md, the reviewer notes, the review ledger, scratch, a pool tree's
# files, every call of a subagent, a clone with no pool. Each escape passes with a reason of two words, is refused bare, and is in the guard log.
# Red when the guard's refusals are removed: every `blocked` case then exits 0.
# Run: tests/hooks/test-coordinator-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/main-session.sh"  # what the session above exported, cleared (S2850)
HOOK="$(cd "$(dirname "$0")" && pwd)/coordinator-hooks.sh"
source "$(dirname "$HOOK")/seen.sh"  # guard_named
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch W; trap 'rm -rf "$W"' EXIT
W=$(cd "$W" && pwd -P)
export GUARD_LOG_DIR="$W/log" KARO_PERMIT_NOW=1000
C="$W/c"; T="$W/c-t1"
mkdir -p "$C/.git" "$C/specs/open/features/461-lane" "$C/specs/open/features/449-rust-codebase" "$C/rust/guard/src" "$C/scripts" "$C/.settings" "$C/.tooling/logs/review-ledger" "$T/rust/guard/src" "$W/scratch"
export COORDINATOR_ROOT="$C"
for f in specs/open/features/461-lane/spec.md specs/open/features/461-lane/plan.md specs/open/features/461-lane/request.md specs/open/features/461-lane/tasks.md rust/guard/src/lib.rs scripts/x.sh; do echo x > "$C/$f"; done
pool() { printf '{"trees": [{"tree": "%s", "feature": "461", "tasks": ["T1"], "since": ""}]}\n' "$T" > "$C/.git/builder-pool.json"; }
pool
ERR="$W/err"; PASS=0; FAIL=0

edit_ev() { jq -nc --arg t "${2:-Edit}" --arg f "$1" --arg c "$C" --arg a "${3:-}" '{tool_name: $t, cwd: $c, tool_input: {file_path: $f, old_string: "x", new_string: "y", content: "y"}} + (if $a == "" then {} else {agent_id: $a} end)'; }
bash_ev() { jq -nc --arg x "$1" --arg c "${2:-$C}" --arg a "${3:-}" '{tool_name: "Bash", cwd: $c, tool_input: {command: $x}} + (if $a == "" then {} else {agent_id: $a} end)'; }
check() { # label expected payload [words the refusal holds]
  local rc; printf '%s' "$3" | "$HOOK" pretool >/dev/null 2>"$ERR"; rc=$?
  if [ "$2" = ok ] && [ "$rc" -eq 0 ]; then echo "  ok      $1"; PASS=$((PASS+1))
  elif [ "$2" = blocked ] && [ "$rc" -ne 0 ] && grep -qF -- "${4:-BLOCKED}" "$ERR"; then echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2${4:+ naming '$4'}, rc=$rc): $(head -c 300 "$ERR")"; FAIL=$((FAIL+1)); fi
}

echo "1. COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes THE MAIN SESSION'S WRITE OF A SPEC OR A PLAN"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes.
check "Edit of spec.md"                  blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" 'make spec-cycle F=461 WHAT="'
check "Edit of plan.md"                  blocked "$(edit_ev "$C/specs/open/features/461-lane/plan.md")" 'BLOCKED: specs/open/features/461-lane/plan.md'
check "Write of a new feature's spec.md" blocked "$(edit_ev "$C/specs/open/features/463-new/spec.md" Write)" 'make spec-cycle F=463'
guard_named
check "sed -i on plan.md"                blocked "$(bash_ev "sed -i 's/a/b/' specs/open/features/461-lane/plan.md")" 'before the command'

echo
echo "2. COORDINATOR_ONLY_ORCHESTRATES.code_writes THE MAIN SESSION'S WRITE OF CODE"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.code_writes.
check "Edit under rust/"                 blocked "$(edit_ev "$C/rust/guard/src/lib.rs")" 'make builder-brief T=<task> F=<feature> KIND=fix'

echo
echo "3. COORDINATOR_ONLY_ORCHESTRATES.carries make carry IN THE CLONE"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.carries.
check "make carry"                       blocked "$(bash_ev 'make carry FROM=/x COMMIT=abc')" 'CARRY_HERE_OK="<why: 2+ words, 8+ characters>" make carry'

echo
echo "4. NEVER REFUSED"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.log_scripts.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
check "Edit of request.md"               ok "$(edit_ev "$C/specs/open/features/461-lane/request.md")"

echo
echo "4b. COORDINATOR_ONLY_ORCHESTRATES.other_writes ANY OTHER FILE OF THE CLONE, AND A SCRIPT OVER THE LOGS (461 T255)"
check "Write of a docs/process/audits entry"      blocked "$(edit_ev "$C/docs/process/audits/lane-end-carry-tries.md" Write)" 'make builder-brief T=<task> F=<feature> KIND=fix'
check "jq over the lane's log"           blocked "$(bash_ev "jq -s length .git/karo-lane/lane.jsonl")" 'BLOCKED: a script over the lane'"'"'s logs'
KARO_PERMIT_NOW=100 check "the escape passes the script (its permit long past by section 6)"     ok "$(bash_ev 'COORDINATOR_EDIT_OK="a figure checked twice" jq -s length .git/karo-lane/lane.jsonl')"

echo
echo "5. A SUBAGENT'S EVERY CALL PASSES"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.main_session_alone.
check "a builder's Edit under rust/"     ok "$(edit_ev "$C/rust/guard/src/lib.rs" Edit a5dd43c87068bca07)"

echo
echo "6. THE ESCAPES: a reason of two words passes and is recorded, a bare token is refused"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.edit_permit.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.escapes_separate.
check "CARRY_HERE_OK bare"               blocked "$(bash_ev 'CARRY_HERE_OK=1 make carry FROM=/x')" 'CARRY_HERE_OK with no reason given'
check "CARRY_HERE_OK with a reason"      ok "$(bash_ev 'CARRY_HERE_OK="the lane stopped on it" make carry FROM=/x')"
check "COORDINATOR_EDIT_OK bare"         blocked "$(bash_ev "COORDINATOR_EDIT_OK=x sed -i 's/a/b/' specs/open/features/461-lane/plan.md")" 'COORDINATOR_EDIT_OK with no reason given'
check "COORDINATOR_EDIT_OK in the command" ok "$(bash_ev "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' specs/open/features/461-lane/plan.md")"
check "the permit: an Edit within ten minutes" ok "$(edit_ev "$C/rust/guard/src/lib.rs")"
KARO_PERMIT_NOW=5000 check "the reason stated alone" ok "$(bash_ev 'COORDINATOR_EDIT_OK="a guard locked me out" true')"
logged() { cat "$GUARD_LOG_DIR"/*.json | jq -es --arg e "$1" --arg r "$2" --arg d "$3" 'any(.[]; .guard == "coordinator" and .event == $e and .rule == $r and (.detail | contains($d)))' >/dev/null; }
while IFS='|' read -r ev rule detail; do
  if logged "$ev" "$rule" "$detail"; then echo "  ok      the guard log holds $ev $rule ($detail)"; PASS=$((PASS+1))
  else echo "  FAIL    the guard log holds no $ev $rule ($detail)"; FAIL=$((FAIL+1)); fi
done <<'ROWS'
escaped|carry-here-ok|the lane stopped on it
escaped|coordinator-edit-ok|one typo fixed
passed|coordinator-edit-ok-unheld|a guard locked me out
escaped|coordinator-permit|rust/guard/src/lib.rs: one typo fixed
blocked|CARRY_HERE_OK-no-reason|make carry
blocked|COORDINATOR_EDIT_OK-no-reason|sed -i
blocked|spec|specs/open/features/461-lane/spec.md
blocked|code|rust/guard/src/lib.rs
blocked|other|docs/process/audits/lane-end-carry-tries.md
blocked|logs|jq -s length
blocked|carry|make carry FROM=/x
ROWS
# 483 T65: a reason no rule held the call for is no escape
if logged escaped coordinator-edit-ok "a guard locked me out"; then echo "  FAIL    a permit's opening is logged as an escape"; FAIL=$((FAIL+1)); else echo "  ok      a permit's opening is no escape in the guard log"; PASS=$((PASS+1)); fi

echo
echo "8. LIVE IN THE FULL CHAIN: every guard of the dispatcher on the same call (karo-guard PreToolUse, no --only)"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.code_writes.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.edit_permit.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes.
CHAIN=("$(dirname "$HOOK")/../../scripts/hooks/karo-guard.sh")
PERMIT="$C/.git/karo-coordinator-permit.json"
chain() { # label expected payload [words the refusal holds]
  local rc; printf '%s' "$3" | "${CHAIN[@]}" PreToolUse >/dev/null 2>"$ERR"; rc=$?
  if [ "$2" = ok ] && [ "$rc" -eq 0 ] && ! grep -qF BLOCKED "$ERR"; then echo "  ok      $1"; PASS=$((PASS+1))
  elif [ "$2" = blocked ] && [ "$rc" -eq 2 ] && grep -qF -- "$4" "$ERR"; then echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2${4:+ naming '$4'}, rc=$rc): $(head -c 300 "$ERR")"; FAIL=$((FAIL+1)); fi
}
: > "$PERMIT"
chain "COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes an Edit of spec.md"             blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" 'BLOCKED: specs/open/features/461-lane/spec.md - a spec or plan is drafted by an agent'
chain "COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes a heredoc append to plan.md"    blocked "$(bash_ev $'cat >> specs/open/features/461-lane/plan.md <<\'EOF\'\n### D99\nEOF')" 'BLOCKED: specs/open/features/461-lane/plan.md'
# two starts of the launcher, and the program it runs from here on (`guard_named` in seen.sh)
[ -z "${KARO_SHIM_PROGRAM:-}" ] || CHAIN=(env KARO_GUARD_TREE="$(cd "$(dirname "$HOOK")/../.." && pwd)" "$KARO_SHIM_PROGRAM")
chain "COORDINATOR_ONLY_ORCHESTRATES.code_writes an Edit under scripts/"         blocked "$(edit_ev "$C/scripts/x.sh")" "BLOCKED: scripts/x.sh - the coordinating session's own code changes go to a builder"
chain "COORDINATOR_ONLY_ORCHESTRATES.code_writes sed -i under scripts/"          blocked "$(bash_ev "sed -i 's/a/b/' scripts/x.sh")" 'BLOCKED: scripts/x.sh'
chain "COORDINATOR_ONLY_ORCHESTRATES.other_writes a Write of a docs/process/audits entry" blocked "$(edit_ev "$C/docs/process/audits/x.md" Write)" 'BLOCKED: docs/process/audits/x.md - a whole-file Write'
chain "COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits a small Edit of CLAUDE.md"      ok "$(edit_ev "$C/CLAUDE.md")"
chain "COORDINATOR_ONLY_ORCHESTRATES.log_scripts a script over the pool's log"   blocked "$(bash_ev "awk '{n++} END {print n}' .git/builder-pool.log")" 'BLOCKED: a script over the lane'"'"'s logs'
chain "COORDINATOR_ONLY_ORCHESTRATES.carries make carry"                     blocked "$(bash_ev 'make carry FROM=/x COMMIT=abc')" "BLOCKED: make carry in the coordinating session's clone"
chain "CARRY_HERE_OK with a reason"        ok "$(bash_ev 'CARRY_HERE_OK="the lane stopped on it" make carry FROM=/x')"
chain "CARRY_HERE_OK bare"                 blocked "$(bash_ev 'CARRY_HERE_OK=1 make carry FROM=/x')" 'CARRY_HERE_OK with no reason given'
chain "COORDINATOR_EDIT_OK in the command, a spec" ok "$(bash_ev "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' specs/open/features/461-lane/plan.md")"
chain "COORDINATOR_EDIT_OK in the command, code" ok "$(bash_ev "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' scripts/x.sh")"
chain "COORDINATOR_EDIT_OK bare"           blocked "$(bash_ev 'COORDINATOR_EDIT_OK=x true')" 'COORDINATOR_EDIT_OK with no reason given'
# a MENTION of the permit command opens no permit - a note quoting it, a search for it: the one escape that outlives its command
: > "$PERMIT"
chain "a request.md note quoting the permit command" ok "$(bash_ev $'cat >> specs/open/features/461-lane/request.md <<\'EOF\'\nrun COORDINATOR_EDIT_OK="two words here" true\nEOF')"
chain "a search for the permit command"    ok "$(bash_ev 'grep -rn "COORDINATOR_EDIT_OK=\"two words here\" true" specs')"
chain "an echo of it in quotes"            ok "$(bash_ev "echo 'COORDINATOR_EDIT_OK=\"two words here\" true'")"
if [ -s "$PERMIT" ]; then echo "  FAIL    a mention opened a permit"; FAIL=$((FAIL+1)); else echo "  ok      no mention opened a permit"; PASS=$((PASS+1)); fi
chain "so the Edit is still refused"       blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" 'COORDINATOR_EDIT_OK="<why: 2+ words, 8+ characters>" true'
# the permit command as the refusal prints it: through make-only, shell-check and the rest, and the permit open after it
KARO_PERMIT_NOW=9000 chain "the permit command"             ok "$(bash_ev 'COORDINATOR_EDIT_OK="a conflict to repair" true')"
KARO_PERMIT_NOW=9001 chain "the permit: an Edit of spec.md"  ok "$(edit_ev "$C/specs/open/features/461-lane/spec.md")"
KARO_PERMIT_NOW=9001 chain "the permit: an Edit under scripts/" ok "$(edit_ev "$C/scripts/x.sh")"
KARO_PERMIT_NOW=9001 chain "the permit is the Edit tool's: a shell write states its own reason" blocked "$(bash_ev "sed -i 's/a/b/' scripts/x.sh")" 'before the command'
KARO_PERMIT_NOW=9600 chain "the permit ended"               blocked "$(edit_ev "$C/scripts/x.sh")" 'BLOCKED: scripts/x.sh'
if logged escaped coordinator-permit "specs/open/features/461-lane/spec.md: a conflict to repair"; then echo "  ok      the chain's permit is in the guard log"; PASS=$((PASS+1)); else echo "  FAIL    the chain's permit is not in the guard log"; FAIL=$((FAIL+1)); fi

echo
echo "9. COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits A SUBAGENT DISPATCHED WITH NO BUILDER-BRIEF LINE (470 T13): its Edit or Write of the coordinator's tree"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits.
: > "$PERMIT"
AID=a5dd43c87068bca07
brief() { mkdir -p "$W/sess/subagents"; jq -nc --arg t "$1" '{type: "user", message: {role: "user", content: $t}}' > "$W/sess/subagents/agent-$AID.jsonl"; }
sub_ev() { edit_ev "$1" "${2:-Edit}" "$AID" | jq -c --arg s "$W/sess.jsonl" --arg k "${3:-general-purpose}" '. + {transcript_path: $s, agent_type: $k}'; }
brief $'Sweep the docs.\nBUILDER_BRIEF_OK: a docs sweep, no task'
check "a dispatch that escaped builder-brief" ok "$(sub_ev "$C/docs/x.md")"
if logged escaped builder-brief-ok "docs/x.md: a docs sweep, no task"; then echo "  ok      the escape is in the guard log"; PASS=$((PASS+1)); else echo "  FAIL    the escape is not in the guard log"; FAIL=$((FAIL+1)); fi

echo
echo "10. COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads THE MAIN SESSION'S READ OF A SCRATCHPAD FILE (470 T102): re-attached whole after every compaction"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads.
PAD=/tmp/claude-1000/-karo/c6fd72d1/scratchpad
read_ev() { jq -nc --arg f "$1" --arg c "$C" --arg a "${2:-}" '{tool_name: "Read", cwd: $c, tool_input: {file_path: $f}} + (if $a == "" then {} else {agent_id: $a} end)'; }
SPERMIT="$C/.git/karo-scratch-read-permit.json"; rm -f "$SPERMIT"
check "a Read of a scratchpad file"        blocked "$(read_ev "$PAD/handover-12-03.md")" "BLOCKED: a Read of $PAD/handover-12-03.md"
check "SCRATCH_READ_OK bare"               blocked "$(bash_ev 'SCRATCH_READ_OK=x true')" 'SCRATCH_READ_OK with no reason given'
KARO_PERMIT_NOW=20000 check "SCRATCH_READ_OK with a reason" ok "$(bash_ev 'SCRATCH_READ_OK="an image to view" true')"
KARO_PERMIT_NOW=20001 check "the permit: a Read"  ok "$(read_ev "$PAD/x.png")"
KARO_PERMIT_NOW=20700 chain "in the full chain"   blocked "$(read_ev "$PAD/x.md")" "cat $PAD/x.md"
KARO_PERMIT_NOW=21000 chain "the permit command in the full chain" ok "$(bash_ev 'SCRATCH_READ_OK="an image to view" true')"
KARO_PERMIT_NOW=21001 chain "its Read in the full chain" ok "$(read_ev "$PAD/x.png")"
for row in "passed|scratch-read-ok|an image to view" "escaped|scratch-permit|$PAD/x.png: an image to view" "blocked|scratch|$PAD/handover-12-03.md" "blocked|SCRATCH_READ_OK-no-reason|SCRATCH_READ_OK=x"; do
  IFS='|' read -r ev rule detail <<<"$row"
  if logged "$ev" "$rule" "$detail"; then echo "  ok      the guard log holds $ev $rule ($detail)"; PASS=$((PASS+1))
  else echo "  FAIL    the guard log holds no $ev $rule ($detail)"; FAIL=$((FAIL+1)); fi
done

echo
echo "passed $PASS, failed $FAIL"
[ "$FAIL" -eq 0 ]
