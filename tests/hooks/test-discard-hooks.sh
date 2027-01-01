#!/usr/bin/env bash
# test-discard-hooks.sh - prove discard-hooks.sh blocks a checkout/restore that would discard
# uncommitted work, and lets every harmless spelling through. Runs in a throwaway git repo so it
# can make a file genuinely dirty.
set -u
source "$(dirname "${BASH_SOURCE[0]}")/main-session.sh"  # what the session above exported, cleared (S2850)
HOOK="$(cd "$(dirname "$0")" && pwd)/discard-hooks.sh"
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # guard_named
pass=0 fail=0
# GUARD_EDIT_OK: feature 168 - this guard records its firings now, so the suite writes its fixtures to
# a throwaway log. A census polluted by its own tests answers nothing, and that has happened once (24
# entries, feature 162 T16).
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch GUARD_LOG_ROOT; export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
trap 'rm -rf "$GUARD_LOG_ROOT"' EXIT

scratch TMP
# one trap for both: a second `trap ... EXIT` replaces the first, which left the guard log behind (feature 449 T101)
trap 'rm -rf "$GUARD_LOG_ROOT" "$TMP"' EXIT
git -C "$TMP" init -q
git -C "$TMP" -c user.email=t@t -c user.name=t commit -q --allow-empty -m init
printf 'a\n' > "$TMP/dirty.py"; printf 'b\n' > "$TMP/clean.py"; mkdir -p "$TMP/sub"; printf 'c\n' > "$TMP/sub/deep.py"
git -C "$TMP" add . && git -C "$TMP" -c user.email=t@t -c user.name=t commit -q -m files
printf 'changed\n' >> "$TMP/dirty.py"; printf 'changed\n' >> "$TMP/sub/deep.py"

# GUARD_EDIT_OK: 535 T15 - every spelling that discards, what loses nothing, a worktree's removal and the desk helper's deletions
# are the guard's Rust tests (rust/guard/tree_rules/src/guards/discard_hooks/). This suite keeps what a run alone proves.
run() {  # run <command-string> -> sets RC; the hook sees $TMP as its cwd
  printf '{"tool_input":{"command":%s}}' "$(jq -nc '$ARGS.positional[0]' --args -- "$1")" \
    | (cd "$TMP" && "$HOOK" pretool >/dev/null 2>&1)
  RC=$?
}
expect_block() { run "$1"; if [ "$RC" -eq 2 ]; then { pass=$((pass+1)); echo "ok    expected BLOCK for: $1"; }; else fail=$((fail+1)); echo "FAIL: expected BLOCK, got rc=$RC for: $1"; fi; }
expect_allow() { run "$1"; if [ "$RC" -eq 0 ]; then { pass=$((pass+1)); echo "ok    expected ALLOW for: $1"; }; else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $1"; fi; }

# GUARD_EDIT_OK: feature 165 - A MERGE OWN CONFLICT-RESOLUTION VERB IS NOT A DISCARD (the GM ruling,
# 2026-08-30, on measured evidence: one of this guard five recorded firings was a `git checkout
# --ours` mid-merge). These vectors build a REAL conflict in a second throwaway repo, because the
# whole rule turns on `MERGE_HEAD` existing, and a fixture that fakes that proves nothing.
scratch MRG
git -C "$MRG" init -q -b main
git -C "$MRG" config user.email t@t; git -C "$MRG" config user.name t
printf 'base\n' > "$MRG/f.txt"; printf 'base\n' > "$MRG/mine.txt"
git -C "$MRG" add -A; git -C "$MRG" commit -qm base
git -C "$MRG" checkout -q -b side; printf 'theirs\n' > "$MRG/f.txt"; git -C "$MRG" commit -qam side
git -C "$MRG" checkout -q main; printf 'ours\n' > "$MRG/f.txt"; git -C "$MRG" commit -qam main
printf 'my own uncommitted edit\n' >> "$MRG/mine.txt"

mrun() {  # the same shape as run(), against the merge fixture
  printf '{"tool_input":{"command":%s}}' "$(jq -nc '$ARGS.positional[0]' --args -- "$1")" \
    | (cd "$MRG" && "$HOOK" pretool >/dev/null 2>&1)
  RC=$?
}
mblock() { mrun "$1"; if [ "$RC" -eq 2 ]; then { pass=$((pass+1)); echo "ok    expected BLOCK for: $1"; }; else fail=$((fail+1)); echo "FAIL: expected BLOCK, got rc=$RC for: $1"; fi; }
mallow() { mrun "$1"; if [ "$RC" -eq 0 ]; then { pass=$((pass+1)); echo "ok    expected ALLOW for: $1"; }; else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $1"; fi; }

# --- a merge's own sides
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes.
# OUTSIDE a merge the flags mean something else and are refused exactly as before
mblock 'git checkout --ours -- mine.txt'
git -C "$MRG" merge side >/dev/null 2>&1 || true
[ -f "$MRG/.git/MERGE_HEAD" ] || { echo "FAIL: the merge fixture did not conflict"; fail=$((fail+1)); }
# ...and INSIDE one, picking a side is resolution, not a discard
mallow 'git checkout --ours -- f.txt'
mallow 'git checkout --theirs -- f.txt'
guard_named  # the cases above started the launcher; those below ask the guard alone (535 T24)
rm -rf "$MRG"

# one refused and one passed of each kind, by the guard itself
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
expect_block 'git checkout -- dirty.py'
expect_allow 'git checkout -- clean.py'

# --- a helper of the coordinating session's desk: one refusal, which reads KARO_LANE_AGENT of its own process
# Asserts COORDINATOR_KEPT_AWAKE.desk_deletes_nothing.
export KARO_LANE_AGENT=session-desk
expect_block 'rm -r /karo/.git/karo-tmp-kept/top   # DISCARD_OK it frees the disk'
unset KARO_LANE_AGENT

# --- allowed: wrong mode, or no command at all
printf '{"tool_input":{"command":"git checkout -- dirty.py"}}' | (cd "$TMP" && "$HOOK" posttool >/dev/null 2>&1)
[ $? -eq 0 ] && { pass=$((pass+1)); echo ok line $LINENO; } || { fail=$((fail+1)); echo "FAIL: posttool mode should be a no-op"; }
printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && { pass=$((pass+1)); echo ok line $LINENO; } || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-discard-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
