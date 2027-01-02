#!/usr/bin/env bash
# TOOL_RECORD: a step of `make done`, whose run is recorded; its last line, in the gate's log, names the build and the seconds
# gate-tools.sh <tree> <file> [kept] - THE TOOLS OF ONE GATE RUN, TAKEN ONCE, BEFORE ITS FIRST CHECK (534 T28). Writes <file>, the line that names
# them, which each step of `make done` reads; exit 1 where there is none to take, its words on stderr. `make done` runs it ahead of all else.
# WHY: in 534 T25 each check made the program it wanted: 565 of preflight's 743 s were one, the suites began 31 minutes in behind two more, and
# a push gate waited 12 minutes for one. Every edit is made before a gate starts (the fixer's and a fix-up's are commits), so its programs
# are settled there.
#
# WHERE THE TOOLS ARE DEVELOP'S KEPT ONES, as in validation's tree, nothing is compiled: the kept build whose code is the tree's own is named,
# which need not be the newest. Left to each call the newest answered, so a gate that develop had moved past ran its hook suites on other code
# and wrote no stamp for them. With none kept yet, develop's refresh is waited for once, here. With none after it (the tree's tools differ from
# develop's, as by a fix-up's or the lint fixer's edit) the same refresh builds them from the batch's commit, once for each such edit, in validation's tree
# alone (`tools_batch_wait`, 534 T36). Where that fails, or for any other tree, the running build answers, and that is said at the start, not after an hour.
# A TREE WITH NO KEPT TOOLS (a private clone, a practice run) makes its three here, by its own launchers.
# `kept` (534 T37): a full `make hooks-test` run by itself, as a landing runs it for a hooks delta alone, takes the kept build of its tree's own
# code the same way; where the tree has no kept tools it writes no <file> and makes nothing, each of the run's own asks building as before.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
set -uo pipefail
TREE=${1:?gate-tools.sh: a tree} OUT=${2:?gate-tools.sh: a file} ONLY=${3:-}
HERE=$(cd "${BASH_SOURCE[0]%/*}" && pwd) || exit 1
unset KARO_GATE_FRESH KARO_GATE_FRESH_ALL KARO_GUARD_FRESH
. "$HERE/../hooks/lib/tool-source.sh" || exit 1
tools_cargo; tools_at "$TOOLS_REAL"

# own: TOOLS_BIN, the kept karo-gate made of the tree's own code; the match is kept in the tree's git directory for the next ask
own() {
  local stamp p paths=()
  stamp=$(git -C "$TREE" rev-parse --absolute-git-dir)/gate-tools.same || return 1
  tools_closure "$TREE" rust/gate
  for p in "${TOOLS_SOURCES[@]}"; do paths+=("$TREE/$p"); done
  for p in "${TOOLS_PATHS[@]}"; do case $p/ in "$TREE"/rust/gate/* | "$TREE"/rust/guard/*) ;; *) paths+=("$p") ;; esac; done
  tools_same "$TREE" karo-gate "$stamp" "${paths[@]}"
}

tools_which "$TREE" karo-gate ''
[ "$ONLY" != kept ] || [ "$TOOLS_WHICH" = kept ] || exit 0
if [ "$TOOLS_WHICH" = kept ]; then
  if ! own; then
    # the one wait: develop's refresh, where its tip has no build yet
    KARO_GATE_TOOLS=1 KARO_GATE_PRINT_FRESH=1 "$HERE/karo-gate.sh" > /dev/null < /dev/null || exit 1
    if ! own && ! { tools_batch_wait "$TREE" && own; }; then
      tools_use "$TOOLS_CLONE" karo-gate
      tools_first "${TOOLS_BIN%/*}/commit"
      echo "gate-tools: no kept build is of this tree's own code (a batch's that failed: $TOOLS/build.log), so develop's, ${TOOLS_LINE:0:10}, runs the checks, and the hook suites leave no stamp for the push" >&2
      # by its own folder, which no later refresh moves
      [ ! -x "$TOOLS/good.$TOOLS_LINE/karo-gate" ] || TOOLS_BIN=$TOOLS/good.$TOOLS_LINE/karo-gate
    fi
  fi
  gate=$TOOLS_BIN guard=${TOOLS_BIN%/*}/karo-guard
else
  # a builder's tree is answered by its launchers as any call there is
  gate=$(KARO_GATE_PRINT_FRESH=1 "$HERE/karo-gate.sh" < /dev/null) || exit 1
  # 30 minutes, where the launcher's own wait is a hook's: this build passed 600 s in the run of 2027-01-01
  # PROCESS: GUESS
  guard=$(KARO_GUARD_RUN=$$ KARO_GUARD_BUILD_SECS=1800 KARO_GUARD_PRINT_FRESH=1 "$HERE/../hooks/karo-guard.sh" < /dev/null) || exit 1
  KARO_GATE_PRINT_FRESH=1 "$HERE/karo-gate.sh" rust > /dev/null < /dev/null || exit 1
fi
[ -x "$gate" ] && [ -x "$guard" ] || { echo "gate-tools: no karo-gate and karo-guard to run this gate by (found: ${gate:-none}, ${guard:-none})" >&2; exit 1; }
printf 'export KARO_GATE_FRESH=%q KARO_GATE_FRESH_ALL=1 KARO_GUARD_FRESH=%q\n' "$gate" "$guard" > "$OUT.$$" && mv -f "$OUT.$$" "$OUT" || exit 1
echo "gate-tools: this gate runs on $gate ($SECONDS s)"
