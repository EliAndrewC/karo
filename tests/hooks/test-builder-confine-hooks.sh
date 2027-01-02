#!/usr/bin/env bash
# test-builder-confine-hooks.sh - prove builder-confine-hooks still bites (feature 470 T06): a pool builder's Edit, Write or shell
# write outside the tree the registry holds for its task is refused naming the tree; its tree, scratch, its handoff and report, the
# main session and an agent with no marker pass; and (472 T23) its Read, grep or sed of a plan file is refused naming make
# plan-section; (499 T20) its whole read of a file over the bar is refused naming the ranged read. Red when the guard is deleted: every expect_block then exits 0.
# GUARD_EDIT_OK: 535 T15 - where a write lands, the plan reads, the waits, the trials, the reads over the bar and a light tree are
# the guard's Rust tests (rust/guard/builders/src/guards/builder_confine_hooks/). This suite keeps what a run alone proves: the
# launcher, one rewrite read as JSON, the wait of a runner-started builder, which reads KARO_LANE_AGENT of its process, and the
# program's reading of its input.
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/builder-confine-hooks.sh"
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # guard_named
pass=0 fail=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch W; trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
mkdir -p "$W/h"
C="$W/c" T="$W/c-b1"
git init -q "$C" && git -C "$C" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m x
git -C "$C" worktree add -q --detach "$T"
C=$(cd "$C" && pwd -P) T=$(cd "$T" && pwd -P)
printf '{"trees": [{"tree": "%s", "feature": "470", "tasks": ["T06"], "since": ""}]}\n' "$T" > "$C/.git/builder-pool.json"
mkdir -p "$W/s/subagents"
jq -nc --arg b "BUILDER-BRIEF 470 T06 KIND=build-half JOBS=1 TREE=$T
STOP POINT (build half)" '{type:"user",message:{role:"user",content:$b}}' > "$W/s/subagents/agent-a1.jsonl"

run() {  # run <agent or ""> <tool> <tool_input json>
  OUT=$(jq -nc --arg a "$1" --arg t "$2" --argjson i "$3" --arg cwd "$C" --arg tp "$W/s.jsonl" \
    '{hook_event_name:"PreToolUse",tool_name:$t,tool_input:$i,cwd:$cwd,transcript_path:$tp} + (if $a == "" then {} else {agent_id:$a,agent_type:"general-purpose"} end)' \
    | "$HOOK" pretool 2>&1)
  RC=$?
}
expect_block() {  # <agent> <tool> <input> <words>
  run "$1" "$2" "$3"
  if [ "$RC" -eq 2 ] && grep -qF -- "$4" <<< "$OUT"; then { pass=$((pass+1)); echo "ok    expected BLOCK naming '$4' for: $2 $3"; }; else fail=$((fail+1)); echo "FAIL: expected BLOCK naming '$4', got rc=$RC for: $2 $3"; fi
}
expect_allow() {
  run "$1" "$2" "$3"
  if [ "$RC" -eq 0 ]; then { pass=$((pass+1)); echo "ok    expected ALLOW for: $2 $3"; }; else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $2 $3 ($OUT)"; fi
}
w() { jq -nc --arg f "$1" '{file_path:$f,content:"x"}'; }
b() { jq -nc --arg c "$1" '{command:$c}'; }

# --- blocked: the session's clone, by the Write tool and the shell (a builder's cwd is reset there), and the git dir's other state
expect_block a1 Write "$(w "$C/rust/x.rs")" "write $T/rust/x.rs"
expect_block a1 Bash "$(b 'echo x > notes.txt')" "cd $T && <command>"
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T24)
# Asserts WHO_MAY_WRITE_WHERE.builder_confined.
expect_allow a1 Write "$(w "$T/rust/x.rs")"

# --- 468 T263: a builder's long make in the background runs in the foreground
# Asserts CHECK_OUTLIVES_ITS_CALL.long_make_foreground.
run a1 Bash "$(jq -nc --arg c "cd $T && make crate-checks CRATE=rust/guard" '{command:$c,run_in_background:true}')"
if [ "$RC" -eq 0 ] && jq -e '.hookSpecificOutput.updatedInput.run_in_background == false' <<< "$OUT" >/dev/null 2>&1; then
  { pass=$((pass+1)); echo "ok    expected the foreground rewrite"; }; else fail=$((fail+1)); echo "FAIL: expected the foreground rewrite, got rc=$RC: $OUT"; fi

# --- S2771: a runner-started builder's wait is cut to what its message has left of its five-minute cache
# Asserts AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed.
cp "$W/s/subagents/agent-a1.jsonl" "$W/s.jsonl"
lane() {  # lane <command> <timeout>: the call of a runner-started builder, which has a session and no agent
  OUT=$(jq -nc --arg c "$1" --argjson t "$2" --arg cwd "$C" --arg tp "$W/s.jsonl" \
    '{hook_event_name:"PreToolUse",tool_name:"Bash",tool_input:{command:$c,timeout:$t},cwd:$cwd,transcript_path:$tp,session_id:"s2771",tool_use_id:"w1"}' \
    | KARO_LANE_AGENT=lane-9 "$HOOK" pretool 2>&1)
  RC=$?
}
lane "cd $T && timeout 170 make builder-checks CRATE=rust/guard" 590000
if [ "$RC" -eq 0 ] && grep -qF '"timeout":240000' <<< "$OUT" && grep -qF 'this wait is cut to 240 s' <<< "$OUT"; then
  { pass=$((pass+1)); echo ok line $LINENO; }; else fail=$((fail+1)); echo "FAIL: expected the wait cut to 240 s, got rc=$RC: $OUT"; fi
rm -f "$W/s.jsonl"

# --- 535 T40: a builder's estimate of a suite is refused with the command that only reads; who else passes is the guard's Rust tests'
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
expect_block a1 Bash "$(b "cd $T && make expected-suites SUITE=discard-hooks")" 'make expected-suites READ="discard-hooks"'

# --- S1070: a builder's terminal capture with no bound is refused with a bounded form; which bounds are read is the guard's Rust tests'
# Asserts BUILDER_MEMORY_WARNED.endless_capture_refused.
expect_block a1 Bash "$(b 'script -qfc "claude attach e2d96d1a" /dev/null < /dev/zero')" 'timeout 20 script -qfc'

printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && { pass=$((pass+1)); echo ok line $LINENO; } || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-builder-confine-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
