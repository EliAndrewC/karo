#!/usr/bin/env bash
# test-layout-world.sh - the guards' cases run with the trees of a scratch world of the develop branch layout as their cwd (feature 463
# T113, step 5 unit E1b; plan E1's job 2). `layout-world.sh` builds the world - a bare origin, the main checkout, its trees
# `.worktrees/{coordinator,b1,check,land}` (each `.git` a file), the registry naming the coordinator's - and each case stands in one
# of those trees, through the guard's own link (`tests/hooks/<guard>.sh` -> `guard-shim.sh` -> `karo-guard --only <guard>`), as a
# session's hook does: the process's cwd and the payload's `cwd` both the tree.
#
# The guards are step 2's units whose answer turns on where a tree stands: main-tree (H1, T011: the mirror is the main checkout, never
# the tree's own top cut at `/.clones/`) and no-branch's push to main (H1, T011: the switch record is the coordinator's, read from any
# tree). Before step 2 (d654dac278, L0's parent) the guards took each tree for its own mirror and clone, so section 1's rewrites and
# section 2's refusals fail. The third, new-file's ledger (H11, T021), went to the map project with its guard.
# Run: tests/hooks/test-layout-world.sh   (exit 0 = all green)
# GUARD_EDIT_OK: feature 463 T113 - a new suite: the guards in the new layout's trees.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=tests/hooks/layout-world.sh
. "$HERE/layout-world.sh"
PASS=0; FAIL=0
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch T; trap 'rm -rf "$T"' EXIT
export GUARD_LOG_DIR="$T/guard-log" HOME="$T/home"; mkdir -p "$HOME"
layout_world "$T" || { echo "FAIL  the scratch world could not be built"; exit 1; }

js() { jq -nc '$ARGS.positional[0]' --args -- "$1"; }
bash_in() { # bash_in <guard> <tree> <command> -> RC, OUT
  OUT=$(cd "$2" && printf '{"session_id":"t","cwd":"%s","tool_name":"Bash","transcript_path":"%s/none.jsonl","tool_input":{"command":%s}}' \
        "$2" "$T" "$(js "$3")" | "$HERE/$1.sh" pretool 2>&1); RC=$?
}
check() { if [ "$2" = "$3" ]; then printf 'ok    %s (rc=%s)\n' "$1" "$3"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"; FAIL=$((FAIL+1)); fi; }
says() { case "$OUT" in *"$2"*) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; *) printf 'FAIL  %s - text lacks: %s\n      out: %s\n' "$1" "$2" "$OUT"; FAIL=$((FAIL+1));; esac; }
untouched() { case "$OUT" in *updatedInput*) printf 'FAIL  %s - rewrote: %s\n' "$1" "$OUT"; FAIL=$((FAIL+1));;
              *) printf 'ok    %s\n' "$1"; PASS=$((PASS+1));; esac; }
name() { printf '%s' "${1#"$LW_MAIN"/}"; }

echo "--- 0. the world is the new shape ---"
for t in $LW_TREES; do
  [ -f "$t/.git" ] && [ "$(git -C "$t" rev-parse --path-format=absolute --git-common-dir)" = "$LW_MAIN/.git" ] \
    && { printf 'ok    %s is a worktree of the main checkout\n' "$(name "$t")"; PASS=$((PASS+1)); } \
    || { printf 'FAIL  %s is no worktree of the main checkout\n' "$(name "$t")"; FAIL=$((FAIL+1)); }
done

# catches a world whose trees name nothing: the page runner's folder is then no record, and the write below is refused (S3316)
# Asserts FAULT_FIXED_AT_ITS_CAUSE.class_mended.
for t in $LW_TREES $LW_MAIN; do
  bash_in main-tree-hooks "$t" "echo x > $LW_MAIN/.git/page-sessions/index.txt"
  check "$(name "$t"): a name of the project reaches the guard - the page runner's folder is a record" 0 "$RC"
  [ -z "$(git -C "$t" status --porcelain)" ] && { echo "ok      ...and the names leave the tree clean"; PASS=$((PASS+1)); } || { echo "FAIL  the names stand in git's status"; FAIL=$((FAIL+1)); }
done

echo "--- 1. main-tree: the mirror is the main checkout, from every tree (H1) ---"
for t in $LW_TREES; do
  bash_in main-tree-hooks "$t" "cd $LW_MAIN && echo x > f"
  check "$(name "$t"): a cd into the main checkout, then a write -> rewritten" 0 "$RC"
  says "  ...the cd now names the coordinator's tree" "\"command\":\"cd $LW_COORD && echo x > f\""
  bash_in main-tree-hooks "$t" "echo x > $LW_MAIN/f"
  check "$(name "$t"): a write that names the main checkout -> refused" 2 "$RC"
  says "  ...naming the file" "Named: $LW_MAIN/f"
  bash_in main-tree-hooks "$t" "echo x > f"
  check "$(name "$t"): a write standing in the tree itself -> allowed" 0 "$RC"
  untouched "  ...and not rewritten: the tree is no mirror"
done

echo "--- 2. no-branch: a push to main is refused, from every tree (H1) ---"
for t in $LW_TREES $LW_MAIN; do
  bash_in no-branch-hooks "$t" "git push origin HEAD:main"
  check "$(name "$t"): git push origin HEAD:main -> refused" 2 "$RC"
  says "  ...naming the staged route" "make file-staged MSG="
done

echo
echo "test-layout-world: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
