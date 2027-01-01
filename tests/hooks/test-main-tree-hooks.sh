#!/usr/bin/env bash
# test-main-tree-hooks.sh - prove main-tree-hooks.sh MOVES a write that would land in the mirror to the
# session's tree, REFUSES one that names the mirror, and leaves everything else alone.
# (GUARD_EDIT_OK: feature 204 - the verdict changed shape; the 2026-08-30 incidents are rewrites now, and
# the 173-command corpus the rework was measured on is replayed in Rust, by main_tree_hooks/tests.rs, since 535 T12.)
#
# THREE DIRECTIONS. (1) The rewrites: every shape feature 169/170 refused because the write would have
# landed in main THROUGH THE SHELL - both real incidents, a write while standing in main, a cd deeper
# into main - is rewritten into the tree and the rewritten command is itself clean. (2) The refusals
# that remain: a write that NAMES main, an unresolvable or missing tree, a shape that cannot be
# rebuilt. (3) The correct work the old guard refused, a shape or two of each kind.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# feature 449 T010: the guard is Rust - the link `main-tree-hooks.sh` beside this suite runs `karo-guard --only main-tree-hooks`
HOOK="$HERE/main-tree-hooks.sh"
source "$HERE/makefile.sh"  # names_in_tests
source "$HERE/seen.sh"  # guard_named
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T
trap 'rm -rf "$T"' EXIT
export GUARD_LOG_DIR="$T/guard-log"
# The resolver's sessions-json fallback reads $HOME; the suite must never resolve a REAL session.
export HOME="$T/home"; mkdir -p "$HOME"

# A fake mirror in the new shape (476 T62): the main checkout, the coordinator's tree under its .worktrees/, the pool's registry
# naming it - so the guard's own derivation (the layout resolver's main checkout, 463 T011) is exercised rather than stubbed, and
# every session's tree is the registry's coordinator, which the session's resolver (`karo_os::session`, D3) reads first. A session
# with no id is the one whose tree cannot be resolved.
MAIN=$T/karo
git init -q "$MAIN"; git -C "$MAIN" config user.email t@t; git -C "$MAIN" config user.name t
echo a > "$MAIN/f"; mkdir -p "$MAIN/specs"; git -C "$MAIN" add f; git -C "$MAIN" commit -qm a
names_in_tests "$HERE/../.." "$MAIN" || exit 1  # the folder of the page sessions, read where the guard is started: the tree takes its checkout's
printf '.worktrees/\n' >> "$MAIN/.git/info/exclude"
WORKER=$MAIN/.worktrees/coordinator
git -C "$MAIN" worktree add -q --detach "$WORKER"
registry() { printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$1" > "$MAIN/.git/builder-pool.json"; }
registry "$WORKER"

SID=t
run() { # run <cwd> <command> -> RC, and OUT (stdout+stderr: the hook JSON on a rewrite, the refusal on a block)
  OUT=$(cd "$1" && printf '{"session_id":"%s","cwd":"%s","tool_name":"Bash","transcript_path":"%s/none.jsonl","tool_input":{"command":%s}}' \
        "$SID" "$1" "$T" "$(jq -nc '$ARGS.positional[0]' --args -- "$2")" | "$HOOK" pretool 2>&1); RC=$?
}
check() { if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"; FAIL=$((FAIL+1)); fi; }
rewritten() { # rewritten <label> <substring the rewritten command must carry>
  local got; got=$(printf '%s' "$OUT" | jq -r '.["hookSpecificOutput"]["updatedInput"]["command"]' 2>/dev/null)
  case "$got" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));;
    *) printf 'FAIL  %s\n      rewritten to: %s\n      out: %s\n' "$1" "$got" "$OUT"; FAIL=$((FAIL+1));; esac
  REWRITTEN=$got
}
untouched() { # untouched <label> - allowed, and NOT rewritten
  case "$OUT" in *updatedInput*) printf 'FAIL  %s - rewrote a command it should have left alone: %s\n' "$1" "$OUT"; FAIL=$((FAIL+1));;
    *) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; esac
}
says() { case "$OUT" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; *) printf 'FAIL  %s - text lacks: %s\n      out: %s\n' "$1" "$2" "$OUT"; FAIL=$((FAIL+1));; esac; }

echo "--- 1. a write that would land in the mirror THROUGH THE SHELL is moved to the tree ---"
# --- section 1
# Asserts SESSION_WRITES_IN_OWN_TREE.write_moved.
# Asserts SESSION_WRITES_IN_OWN_TREE.program_judged.
# THE TWO REAL INCIDENTS OF 2026-08-30, in the shape they actually took - refused by 169, rewritten now.
run "$WORKER" "cd $MAIN && git add -A && git commit -m 'work'"
check "the 166 incident: cd into the mirror, then add and commit -> rewritten (rc 0)" 0 "$RC"
rewritten "  ...the cd now names the tree" "cd $WORKER && git add -A && git commit -m 'work'"
says "  ...and the context says the command cd'd into the mirror" "cd'd into $MAIN"
run "$WORKER" "cd $MAIN; echo x > specs/163/request.md"
check "the 163 incident: cd into the mirror, then a redirect into a file -> rewritten" 0 "$RC"
rewritten "  ...the cd now names the tree, the rest untouched" "cd $WORKER; echo x > specs/163/request.md"
guard_named

echo "--- 2. what is still refused, and the refusal names the ACTUAL cause ---"
# --- section 2
# Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
# Asserts SESSION_WRITES_IN_OWN_TREE.unmovable_refused.
# Asserts SESSION_WRITES_IN_OWN_TREE.unknown_last_known.
# Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
run "$WORKER" "git -C $MAIN commit -am x";           check "a write that NAMES the mirror (git -C) -> refused" 2 "$RC"
says "  ...as 'names a path inside the mirror'" "names a path inside the mirror"
run "$WORKER" "cd $MAIN && git commit -am x  # MAIN_TREE_OK"
check "an escape with NO reason -> refused (feature 170)" 2 "$RC"
SID=
run "$MAIN" "git commit -am x";                      check "standing in the mirror, a session whose tree cannot be resolved (no id) -> refused" 2 "$RC"
says "  ...saying so" "cannot be resolved"
SID=t
registry "$MAIN/.worktrees/gone"
run "$MAIN" "git commit -am x";                      check "a registered tree that does not exist -> refused" 2 "$RC"
says "  ...naming the tree" "$MAIN/.worktrees/gone"
registry "$WORKER"
run "$MAIN" "f() { echo hi; }; git commit -am x";    check "a command opening with a function definition (cd && would be a syntax error) -> refused" 2 "$RC"
says "  ...as a shape that could not be rewritten" "could not be rewritten"
case "$OUT" in *"git -C $MAIN"*) printf 'ok    every refusal still gives the git -C read route\n'; PASS=$((PASS+1));;
  *) printf 'FAIL  the refusal does not give the route\n'; FAIL=$((FAIL+1));; esac

echo "--- 3. correct work is untouched (the half that decides whether this guard survives) ---"
# --- section 3
# Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
# Asserts SESSION_WRITES_IN_OWN_TREE.reads_unheld.
run "$MAIN" "git log > /tmp/out";                    check "standing in main, a redirect to /tmp -> allowed (the write lands in /tmp)" 0 "$RC"; untouched "  ...untouched"

echo "--- 4. a MENTION is not an invocation; the escape is ---"
# --- section 4
# Asserts SESSION_WRITES_IN_OWN_TREE.escape_reasoned.
# Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
run "$WORKER" "cd $MAIN && git commit -am x  # MAIN_TREE_OK: render-sync, by hand, GM asked"
check "a real escape -> allowed, and NOT rewritten (the session said what it meant)" 0 "$RC"; untouched "  ...untouched"

echo "--- 5. it records, with a rule slug and the fields an audit needs (features 168 and 204) ---"
# --- section 5
# Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
# the entry inspected is the one section 2's FIRST refusal wrote (git -C the mirror, from the coordinator's tree): section 2 writes three named-main entries and the glob's order is the filesystem's (feature 211)
rules=$(jq -rs --arg w "$WORKER" '(map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")), (map(select(.rule == "named-main" and ((.command // "") | startswith("git -C ")))) | .[0] | "FIELDS \(.session) \(.session_name) \(if .cwd == $w then "True" else "False" end) \(.tool) \(if (.command | length) > 0 then "True" else "False" end) \(.context.verdict)")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
for want in "'rewrote', 'moved-to-clone'" "'blocked', 'named-main'" "'blocked', 'clone-unresolved'" "'blocked', 'clone-missing'" "'blocked', 'shape'" "'escaped', 'main-tree-ok'" "'blocked', 'MAIN_TREE_OK-no-reason'"; do
  case "$rules" in *"($want)"*) printf 'ok    records (%s)\n' "$want"; PASS=$((PASS+1));;
    *) printf 'FAIL  did not record (%s): %s\n' "$want" "$rules"; FAIL=$((FAIL+1));; esac
done
case "$rules" in *"FIELDS t coordinator True Bash True refuse"*) printf 'ok    an entry carries session, session_name (the name of the tree the registry names), cwd, tool, command and the verdict\n'; PASS=$((PASS+1));;
  *) printf 'FAIL  the entry fields: %s\n' "$rules"; FAIL=$((FAIL+1));; esac

echo "-----"
printf 'test-main-tree-hooks: passed %s, failed %s\n' "$PASS" "$FAIL"
[ "$FAIL" = 0 ] || exit 1
