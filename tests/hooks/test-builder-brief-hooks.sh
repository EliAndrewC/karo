#!/usr/bin/env bash
# test-builder-brief-hooks.sh - prove builder-brief-hooks still bites (feature 451 T334): a builder's dispatch - an ad-hoc agent
# whose prompt names a pool tree - is refused without the BUILDER-BRIEF line `make builder-brief` prints, with a marker whose tree the
# pool does not hold for its task, of an unknown kind or past three jobs, or a measurement that orders a source edit; each refusal
# prints the command. A check agent, the claims round, a mention and a reasoned escape pass. Red when the guard's branch is removed:
# every expect_block then exits 0.
# GUARD_EDIT_OK: 535 T15 - which brief is refused or passed, by its words and the pool, is the guard's Rust tests
# (rust/guard/session/src/guards/builder_brief_hooks/). This suite keeps what a run alone proves: the launcher, a live process,
# make's own expansion and the program's reading of its input.
# The world is built in the new shape (476 T68): a checkout, the coordinator's tree under its `.worktrees/`, the one registry in its
# common directory naming the coordinator and the pool's trees; the hook runs from the coordinator's tree, the main checkout the
# layout resolver's answer (no CLONE_MAIN).
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/builder-brief-hooks.sh"
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # guard_named
pass=0 fail=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch W; trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
unset CLONE_MAIN
mkdir -p "$W/h"
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }
N="$W/n"; D="$N/.worktrees"; K="$D/coordinator"
g init -q "$N" && echo .worktrees/ > "$N/.gitignore" && g -C "$N" add -A && g -C "$N" commit -qm base && g -C "$N" worktree add -q --detach "$K"
T="$D/b1"
# the checkout's pool: the coordinator's tree, one tree held by 451 T334, one free, one held by a bundle (451 T299 and T282, one builder)
B="$D/b3"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}, {"tree": "%s", "feature": "451", "tasks": ["T334"], "since": ""}, {"tree": "%s", "feature": "", "tasks": [], "since": ""}, {"tree": "%s", "feature": "451", "tasks": ["T299", "T282"], "since": ""}]}\n' "$K" "$T" "$D/b2" "$B" > "$N/.git/builder-pool.json"

run() {  # run <subagent_type> <prompt> -> sets RC and OUT
  OUT=$(jq -nc '{cwd: $ARGS.positional[0], tool_name: "Agent", tool_input: {subagent_type: $ARGS.positional[1], prompt: $ARGS.positional[2]}}' --args -- "$K" "$1" "$2" \
    | "$HOOK" pretool 2>&1)
  RC=$?
}
expect_block() {  # <type> <prompt> <words the refusal holds>
  run "$1" "$2"
  if [ "$RC" -eq 2 ] && grep -qF -- "$3" <<< "$OUT"; then { pass=$((pass+1)); echo "ok    expected BLOCK naming '$3' for: $2"; }; else fail=$((fail+1)); echo "FAIL: expected BLOCK naming '$3', got rc=$RC for: $2"; fi
}
expect_allow() {
  run "$1" "$2"
  if [ "$RC" -eq 0 ]; then { pass=$((pass+1)); echo "ok    expected ALLOW for: $2"; }; else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $2"; fi
}
M="BUILDER-BRIEF 451 T334"

# --- blocked: a builder with no marker (2026-11-26's form), under each ad-hoc type that can build
# Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
BRIEF="Build feature 451 task T334 in the pool worktree $T (work ONLY there). Another builder is in $D/b2."
expect_block '' "$BRIEF" 'make builder-brief T=T334 F=451 KIND=fix|measurement|build-half|closing-half'
expect_block general-purpose "$BRIEF" 'has no BUILDER-BRIEF line'
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T24)
# --- allowed: the block's marker, borne out by the pool, on the builder agent
# Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
expect_allow builder "$M KIND=fix JOBS=1 TREE=$T"$'\n'"Blocks: none"$'\n'"Work in $T only. Job 1: measure the seven crates."

# --- blocked (477 T611): a marker borne out by the pool, its tree one the lane's runner launched a builder into that still lives
# (485 T126, 2026-12-16); the builder this suite's own child, killed after. GUARD_EDIT_OK: 477 T611 - the runner-works-tree case
# Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
KARO_LANE_AGENT=run-451-T334 sleep 300 & SP=$!
mkdir -p "$N/.git/karo-lane/agents"
printf '{"utc": "2026-12-16T08:44:47Z", "tree": "%s", "pid": %s, "marker": "run-451-T334", "agent_log": "/l/run-451-T334.log"}\n' "$T" "$SP" > "$N/.git/karo-lane/agents/launched.jsonl"
expect_block builder "$M KIND=fix JOBS=1 TREE=$T"$'\n'"Work in $T only." "builder run-451-T334 (pid $SP, launched 2026-12-16T08:44:47Z) works in $T"
kill "$SP"; wait "$SP" 2>/dev/null
expect_allow builder "$M KIND=fix JOBS=1 TREE=$T"$'\n'"Work in $T only."

# --- the rule the refusal states, in the recipe (489 T69): make builder-checks runs no coverage, whatever the setting taken out asks (S3422), and
# each expansion is whole shell (a comma in $(if)'s first branch once let the other branch's words through)
# Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
R="$(cd "$(dirname "$0")/../.." && pwd)"
for c in "" BUILDER_COVER=0 BUILDER_COVER=1; do
  said=$(env -u MAKEFLAGS -u MAKELEVEL -u BUILDER_COVER make -s -n -C "$R" builder-checks CRATE=rust/guard $c 2>&1)
  if [ "$(grep -c 'rust cover' <<< "$said")" = 0 ] && bash -n <<< "$said" 2>/dev/null; then { pass=$((pass+1)); echo "ok    builder-checks $c: expected no coverage step, whole shell"; }; else fail=$((fail+1)); echo "FAIL: builder-checks $c: expected no coverage step, whole shell"; fi
done

printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && { pass=$((pass+1)); echo ok line $LINENO; } || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-builder-brief-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
