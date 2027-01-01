#!/usr/bin/env bash
# project-suites.sh <project's tree> [<guard>] - `make hooks-test` in a project whose tree holds no tools of its own (S2839; 532 FR-024).
#
# A project's suites are written beside the tools' runner and helpers (`$HERE/seen.sh`, `$HERE/../../scripts/...`, a guard's link to
# guard-shim.sh), which such a tree does not hold. They run in a world laid out for the run: the project's own files, linked, with the
# tools' beside them wherever the project has none. Nothing is written in the project's tree.
# Each suite runs by hookrun.sh, so its messages are rendered into the tree's store, and a whole run judges them (S3198).
#
# `--hookrun <project's tree> <args>` lays out the same world and runs hookrun.sh there with the args: `make guard-messages SUITE=`,
# which renders one suite's messages into the tree's store and judges them (S3181).
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
set -uo pipefail
HOOKRUN=""; [ "${1:-}" != --hookrun ] || { HOOKRUN=1; shift; }
TOOLS=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd) ROOT=$(cd "${1:?the project tree}" && pwd) ONLY=""
if [ -n "$HOOKRUN" ]; then shift; else ONLY=${2:-}; fi
say() { printf 'hooks-test: %s\n' "$*"; }
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# one start of the gate's launcher for the three things a run asks it: it names the program, which answers the other two (535 T25). The folder of
# names is this run's alone: a caller's names a program chosen for another tree, and a suite is handed none
. "$TOOLS/scripts/hooks/lib/gate-ask.sh"; unset KARO_GATE_ASKS; gate_asks_open; export -n KARO_GATE_ASKS
gate() { (cd "$ROOT" && gate_ask "$TOOLS/scripts/gates/karo-gate.sh" "$@"); }
gate_guard() { (cd "$ROOT" && "$TOOLS/scripts/hooks/karo-guard.sh" "$@"); }
logs=${KARO_HOOKS_LOGS:-.tooling/logs} own=${HOOKS_OWN:-}
unset KARO_HOOKS_LOGS HOOKS_OWN HOOKS_NAMED
# each run is recorded as it ends, whichever way it ends; a `--hookrun` is a step of `make guard-messages`, which takes two and records its own run
W=
ended() {
  local rc=$? outcome=passed
  [ "$rc" = 0 ] || outcome=refused
  [ -n "$HOOKRUN" ] || gate log usage --tool project-suites --kind check --outcome "$outcome" > /dev/null 2>&1
  gate_asks_close
  [ -z "$W" ] || rm -rf "$W"
  exit "$rc"
}
trap ended EXIT

shopt -s nullglob
suites=() missing=()
for f in "$ROOT"/tests/hooks/test-*.sh; do suites+=("${f##*/}"); done
for f in "$ROOT"/tests/hooks/*-hooks.sh; do
  [ -L "$f" ] || continue
  g=${f##*/}; held=("$ROOT/tests/hooks/test-$g" "$ROOT/tests/hooks/test-${g%.sh}".[0-9]*.sh)
  [ -f "${held[0]}" ] || [ "${#held[@]}" -gt 1 ] || missing+=("$g")
done
if [ -n "$ONLY" ]; then
  missing=() named=()
  for s in ${suites[@]+"${suites[@]}"}; do
    case $s in "test-${ONLY%.sh}.sh" | "test-${ONLY%.sh}".[0-9]*.sh) named+=("$s") ;; esac
  done
  [ "${#named[@]}" -gt 0 ] || { say "no tests/hooks/test-${ONLY%.sh}.sh in $ROOT" >&2; exit 1; }
  suites=("${named[@]}")
fi
for g in ${missing[@]+"${missing[@]}"}; do printf 'GUARD WITHOUT A TEST: %s has no tests/hooks/test-%s\n' "$g" "$g"; done
[ "${#suites[@]}" -gt 0 ] || [ -n "$HOOKRUN" ] || { say "this project has no guard suite of its own"; [ "${#missing[@]}" = 0 ]; exit; }

ranat=; [ -n "$HOOKRUN$ONLY" ] || ranat=$(gate stamp --key hooks 2>/dev/null)  # a whole run alone writes the stamp, below

W=$(mktemp -d)
world=$W/tree; mkdir -p "$world/tests/hooks" "$world/scripts" "$W/logs" "$W/tmp"
shopt -s dotglob
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# laid <folder> <file>...: each linked there, a link copied as the link it is, by two processes and not one a file: some 400 a run (535 T10)
laid() {
  local to=$1 f; local -a links=() files=(); shift
  for f in "$@"; do if [ -L "$f" ]; then links+=("$f"); elif [ -e "$f" ]; then files+=("$f"); fi; done
  [ "${#links[@]}" = 0 ] || cp -P "${links[@]}" "$to/"
  [ "${#files[@]}" = 0 ] || ln -sfn "${files[@]}" "$to/"
}
mine=(); for f in "$ROOT"/*; do case ${f##*/} in tests | scripts) ;; *) mine+=("$f") ;; esac; done
[ "${#mine[@]}" = 0 ] || ln -s "${mine[@]}" "$world/"
mine=(); for f in "$ROOT"/tests/*; do [ "${f##*/}" = hooks ] || [ ! -e "$f" ] || mine+=("$f"); done
[ "${#mine[@]}" = 0 ] || ln -s "${mine[@]}" "$world/tests/"
# the tools' runner and helpers, never their suites; a guard's link is copied as the link it is, so it names the helper beside it
mine=(); for f in "$TOOLS"/tests/hooks/*; do case ${f##*/} in test-*) ;; *) mine+=("$f") ;; esac; done
laid "$world/tests/hooks" "${mine[@]}"
mine=("$ROOT"/tests/hooks/*); gone=("${mine[@]/#*\//$world/tests/hooks/}"); rm -rf "${gone[@]}"  # the project's own in place of the tools' of that name
laid "$world/tests/hooks" "${mine[@]}"
# The tools' scripts as stubs: run or sourced, each is the tools' own file at the tools' own path, so a launcher reads its sources and
# its kept build there and not in the world.
mapfile -t dirs < <(for at in "$TOOLS" "$ROOT"; do [ ! -d "$at/scripts" ] || (cd "$at/scripts" && find . -type d); done)
(cd "$world/scripts" && mkdir -p "${dirs[@]}")
stubs=()
# placed <root>: PUT's files of <root>/scripts, each linked at its own folder in the world, by one process a folder and not one a file (535 T43)
declare -A PUT=()
put() { local d=.; [[ $1 != */* ]] || d=${1%/*}; PUT[$d]+=$1$'\n'; }
placed() {
  local d; local -a files
  for d in "${!PUT[@]}"; do mapfile -t files <<< "${PUT[$d]%$'\n'}"; ln -sfn "${files[@]/#/$1/scripts/}" "$world/scripts/$d/"; done
  PUT=()
}
while IFS= read -r p; do
  to=$world/scripts/$p
  case $p in
  *.sh)
    printf '#!/usr/bin/env bash\nif [ "${BASH_SOURCE[0]}" = "$0" ]; then exec %q "$@"; fi\n. %q\n' "$TOOLS/scripts/$p" "$TOOLS/scripts/$p" > "$to"
    stubs+=("$to") ;;
  *) put "$p" ;;
  esac
done < <(cd "$TOOLS/scripts" && find . -type f -o -type l | sed 's|^\./||')
placed "$TOOLS"
[ "${#stubs[@]}" = 0 ] || chmod +x "${stubs[@]}"
while IFS= read -r p; do put "$p"; done < <(cd "$ROOT" && [ -d scripts ] && cd scripts && find . -type f -o -type l | sed 's|^\./||')
placed "$ROOT"

# as hookrun.sh clears them: no session's escape, lane marker or feature reaches a suite
while IFS='=' read -r name _; do case $name in *_OK) unset "$name" 2>/dev/null ;; esac; done < <(env)
unset KARO_LANE_AGENT SUITE MAKEFLAGS MFLAGS MAKELEVEL CLAUDE_CODE_CHILD_SESSION CLAUDE_CODE_ENTRYPOINT
unset SPECIFY_FEATURE SPECIFY_FEATURE_DIRECTORY KARO_FEATURE_DIRECTORY KARO_EVENTS_DIR
# the build a session was started by, which a guard would ask for the project's programs in place of these tools
unset KARO_GATE_STARTED KARO_GATE_FRESH KARO_GATE_BUILD KARO_GATE_TREE
# the tools answer for this project, whose lists name its guards; without it a kept build answers for the tools' own checkout, which lists none
export KARO_PROJECT_TREE=$ROOT
# the guard's own tree, which hookrun.sh asks the guard's program for; the world's scripts are stubs of it (535 T25)
export HOOKS_TOOLS=$TOOLS
# a tools' tree builds into its own target, never one named for the world (guard-shim.sh would name it so)
export KARO_GUARD_TARGET=${KARO_GUARD_TARGET:-$HOME/.cache/l7r-cargo-target/${TOOLS##*/}}
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
if [ -n "$HOOKRUN" ]; then (cd "$world" && "$world/tests/hooks/hookrun.sh" "$@"); exit; fi
# EACH SUITE RUNS BY hookrun.sh, AS THE TOOLS' OWN DO (S3198): run by bash it kept no rendering, so no wording was ever judged here.
gitdir=$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir) || exit 1
store=$(gate_guard messages store "$ROOT") && [ -n "$store" ] || { say "no store of rendered messages (karo-guard messages store $ROOT said nothing)" >&2; exit 1; }
guards=()
for s in "${suites[@]}"; do
  g=${s#test-}; g=${g%.sh}; [[ $g =~ ^(.*)\.[0-9]+$ ]] && g=${BASH_REMATCH[1]}
  case " ${guards[*]-} " in *" $g "*) ;; *) guards+=("$g") ;; esac
done
# a whole run renders the store afresh, so a suite that has gone leaves no wording behind
[ -n "$ONLY" ] || rm -f "$store"/*.jsonl
one() { # <guard>
  "$world/tests/hooks/hookrun.sh" --suite "$gitdir" "$store" "$1" hooks-test < /dev/null > "$W/logs/$1" 2>&1
  echo $? > "$W/logs/$1.rc"
}
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel
jobs=${HOOKS_JOBS:-$(n=$(nproc); echo $((n < 8 ? n : 8)))} running=0
for g in "${guards[@]}"; do
  (cd "$world" && one "$g") &
  running=$((running + 1))
  [ "$running" -lt "$jobs" ] || { wait -n; running=$((running - 1)); }
done
wait

red=()
for g in "${guards[@]}"; do
  [ "$(cat "$W/logs/$g.rc" 2>/dev/null)" = 0 ] || { red+=("$g"); printf '\nHOOK TESTS FAILED: test-%s.sh\n' "$g"; sed 's/^/  /' "$W/logs/$g"; }
done
say "$((${#guards[@]} - ${#red[@]})) of ${#guards[@]} of this project's guard suites green"
[ "${#red[@]}" = 0 ] && [ "${#missing[@]}" = 0 ] || exit 1
# SUITE= leaves its wordings to `make guard-messages SUITE=`; the correctness tier (HOOKS_OWN) asks, and withholds only the stamp
# PROCESS: GUARD_MESSAGE_TERSE.budget_by_kind
[ -z "$ONLY" ] || exit 0
# suites that fire no guard render nothing, which the check reads as a run that was not made
if grep -qs . "$store"/*.jsonl && ! gate_guard messages check "$store" "$ROOT/$logs/guard-messages.tsv"; then
  if [ -n "$own" ]; then say "no hooks stamp written: the guard-messages check is red here - the full make hooks-test fails on it"; exit 0; fi
  say "FAILED: guard-messages"; exit 1
fi
[ -z "$ranat" ] || gate stamp --write hooks "$ranat" || say "no hooks stamp written: a hook path changed while the suites ran" >&2
exit 0
