#!/usr/bin/env bash
# TOOL_RECORD: make builder-checks, make crate-checks and make rust-test ask it before they compile; an escape goes to the guard log
# meets-staging.sh refuse|compile - WOULD THIS TREE'S WORK CONFLICT WITH staging's TIP? Asked before a builder compiles, as its hand-in will
# ask it after (the GM, 2026-12-23: "that is the point at which we should check for a merge conflict"; 2026-12-24: "prior to running any
# compilation within a builder"). A conflict exits 3, the one exit that stops the make. `refuse` is make builder-checks'; `compile`, make
# rust-test's and make crate-checks', lets a tree by that is resolving a conflict already, so that its resolution can be tested.
# `settled` asks another thing: whether the tree's stopped hand-in asks any compile of what it holds. Exit 4 where it does not, and make
# builder-checks then compiles nothing (S2433). Only a tree that holds a stop, or a green carried past one, starts the program for it.
# The answer is rust/gate/crates/land_hand_in/src/hand_in/foreseen.rs'. No build is made or waited for, and what cannot be asked - no build
# there is, one older than the question, git failing - is one line, exit 0. AN ANSWER THAT DOES NOT COME IN LIMIT IS A REFUSAL TOO (the
# GM, 2026-12-24): it says what the time went to, for the coordinating session to mend. The limit is not to be raised.
set -uo pipefail
# PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.silence_refused
LIMIT=10  # PROCESS: GUESS - the seconds the answer is waited for
here=$(cd "${BASH_SOURCE[0]%/*}" && pwd)
gate="$here/karo-gate.sh"
# THE COPY KEPT WITH DEVELOP'S TOOLS BUILD ANSWERS, where it serves this tree's repository: it starts its program at once. The tree's own
# launcher first finds which build fits the tree's sources, some 15 processes that took 7 to 10 s of LIMIT on a busy machine (S8). Read by
# the shell alone, no process started; a tree with no such copy asks its own launcher.
kept="${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}/running" at='' main=''
[ -e "$kept/commit" ] || kept="${kept%/*}/good"
[ ! -f "$here/../../.git" ] || read -r _ at < "$here/../../.git"
[ ! -r "$kept/main-checkout" ] || read -r main < "$kept/main-checkout"
ask=$gate
[ -z "$main" ] || [ "${at%/worktrees/*}" != "$main/.git" ] || [ ! -x "$kept/karo-gate" ] || [ ! -x "$kept/scripts/gates/karo-gate.sh" ] ||
  ask="$kept/scripts/gates/karo-gate.sh"

# PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused
if [ "${1:-}" = settled ]; then
  # PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.documents_told
  own=$(git rev-parse --absolute-git-dir) || exit 0
  compgen -G "$own/karo-hand-in/*.left" > /dev/null || grep -qs -- ' --carried ' "$own/builder-green" || exit 0
elif [ -n "${STAGING_CONFLICT_OK:-}" ] && [ "${1:-}" != asks ]; then
  if ! printf '%s' "$STAGING_CONFLICT_OK" | KARO_GATE_AS_BUILT=1 "$gate" escape reason-ok > /dev/null; then
    echo "meets-staging: STAGING_CONFLICT_OK needs a reason of two words or more" >&2
    exit 3
  fi
  . "$here/../hooks/lib/guardlog.sh"
  guard_log meets-staging escaped "$STAGING_CONFLICT_OK" staging-conflict-ok
  exit 0
fi
# THE ASK'S SCRATCH STANDS IN MEMORY (S121): its index, its scratch tree and the objects it writes, which no one reads after it. On the disk
# the creation of each such file waited for whatever else was being synced there, 3 to 6 s of LIMIT for 0.2 s of work. Where memory's
# directory is short of ROOM the scratch stands on the disk as before, and what killed asks left there is cleared for the next.
memory=/dev/shm
ROOM=16384  # PROCESS: GUESS - the KiB to be free there: an ask holds at most some 11,700, the largest feature a conflict's rules read
free=$(df --output=avail -k "$memory" 2> /dev/null)
free=${free##*[!0-9]}
if [ "${free:-0}" -lt "$ROOM" ]; then
  find "$memory" -maxdepth 1 -name 'karo-meets.*' -mmin +5 -exec rm -rf {} + 2> /dev/null
  memory=${TMPDIR:-/tmp}
fi
scratch=$(mktemp -d "$memory/karo-meets.XXXXXX") || scratch=''
# nor is the tree's own index written, which a git diff refreshes unasked: 3.8 MB on the disk
export GIT_OPTIONAL_LOCKS=0  # PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
steps=/dev/null
if [ -n "$scratch" ]; then
  trap 'rm -rf "$scratch"' EXIT
  steps=$scratch/steps; : > "$steps"  # the program adds to it, and makes none
  export TMPDIR=$scratch
  objects=${at%/worktrees/*}/objects
  if [ -d "$objects" ] && mkdir "$scratch/objects"; then
    export GIT_OBJECT_DIRECTORY=$scratch/objects GIT_ALTERNATE_OBJECT_DIRECTORIES=$objects
  fi
fi
CPU_US= CPU_SAID=
. "$here/../hooks/lib/cpu-spent.sh" && cpu_spent
used=$CPU_US
began=${EPOCHREALTIME/,/.}
said=$(KARO_STEP_SPANS='' KARO_MEETS_STEPS="$steps" KARO_GATE_AS_BUILT=1 KARO_GATE_NO_BUILD=1 timeout "$LIMIT" "$ask" meets-staging "${1:-}" 2>&1)
rc=$?
[ -z "$used" ] || cpu_said "$used"
[ -z "${KARO_STEP_SPANS:-}" ] || printf 'meets-staging:%s:%s:%s%s\n' "$began" "${EPOCHREALTIME/,/.}" "$rc" "${CPU_SAID:+::$CPU_SAID}" >> "$KARO_STEP_SPANS"
case $rc in
  0 | 3 | 4) [ -z "$said" ] || printf '%s\n' "$said" >&2; exit "$rc" ;;
  124)
    # each step's seconds, from its line to the next one's
    went=$({ echo "$began starting the program"; cat "$steps"; echo "${EPOCHREALTIME/,/.} end"; } |
      LC_ALL=C awk '{ at = $1; $1 = ""; if (NR > 1) printf "%s%s %.1f s", (NR > 2 ? "," : ""), step, at - was; was = at; step = $0 }')
    [ "${1:-}" != settled ] || { echo "meets-staging: not answered in $LIMIT s whether the stopped hand-in asks a compile, so one is made" >&2; exit 0; }
    # the hand-in's questions asked ahead stop nothing by being slow: the hand-in asks them itself
    [ "${1:-}" != asks ] || { echo "meets-staging: the hand-in's questions were not answered in $LIMIT s, the checks go on. The time went to:$went" >&2; exit 0; }
    cat >&2 <<EOF
meets-staging: refused before compiling - whether this work conflicts with staging was not answered in $LIMIT s. The time went to:$went
The check is too slow, and not your work: put these two lines in your report, since the coordinating session must look at it.
To compile first all the same: STAGING_CONFLICT_OK="<reason, two words or more>" on that make.
EOF
    exit 3
    ;;
  # PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.unaskable_goes_on
  *) case ${1:-} in asks) what="the hand-in's questions" ;; settled) what="whether the stopped hand-in asks a compile" ;; *) what="whether this work conflicts with staging" ;; esac
    echo "meets-staging: not asked $what (exit $rc), the checks go on: ${said%%$'\n'*}" >&2 ;;
esac
exit 0
