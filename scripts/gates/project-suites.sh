#!/usr/bin/env bash
# project-suites.sh <project's tree> [<guard>] - `make hooks-test` in a project whose tree holds no tools of its own (S2839; 532 FR-024).
#
# A project's suites are written beside the tools' runner and helpers (`$HERE/seen.sh`, `$HERE/../../scripts/...`, a guard's link to
# guard-shim.sh), which such a tree does not hold. They run in a world laid out for the run: the project's own files, linked, with the
# tools' beside them wherever the project has none. Nothing is written in the project's tree.
#
# `--hookrun <project's tree> <args>` lays out the same world and runs hookrun.sh there with the args: `make guard-messages SUITE=`,
# which renders one suite's messages into the tree's store and judges them (S3181).
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
set -uo pipefail
HOOKRUN=""; [ "${1:-}" != --hookrun ] || { HOOKRUN=1; shift; }
TOOLS=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd) ROOT=$(cd "${1:?the project tree}" && pwd) ONLY=""
if [ -n "$HOOKRUN" ]; then shift; else ONLY=${2:-}; fi
say() { printf 'hooks-test: %s\n' "$*"; }
gate() { (cd "$ROOT" && "$TOOLS/scripts/gates/karo-gate.sh" "$@"); }
# each run is recorded as it ends, whichever way it ends; a `--hookrun` is a step of `make guard-messages`, which takes two and records its own run
W=
ended() {
  local rc=$? outcome=passed
  [ "$rc" = 0 ] || outcome=refused
  [ -n "$HOOKRUN" ] || gate log usage --tool project-suites --kind check --outcome "$outcome" > /dev/null 2>&1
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

ranat=$(gate stamp --key hooks 2>/dev/null)

W=$(mktemp -d)
world=$W/tree; mkdir -p "$world/tests/hooks" "$world/scripts" "$W/logs" "$W/tmp"
shopt -s dotglob
for f in "$ROOT"/*; do case ${f##*/} in tests | scripts) ;; *) ln -s "$f" "$world/" ;; esac; done
for f in "$ROOT"/tests/*; do [ "${f##*/}" = hooks ] || ln -s "$f" "$world/tests/"; done
# the tools' runner and helpers, never their suites; a guard's link is copied as the link it is, so it names the helper beside it
for f in "$TOOLS"/tests/hooks/*; do
  case ${f##*/} in test-*) continue ;; esac
  if [ -L "$f" ]; then cp -P "$f" "$world/tests/hooks/"; else ln -s "$f" "$world/tests/hooks/"; fi
done
for f in "$ROOT"/tests/hooks/*; do
  to=$world/tests/hooks/${f##*/}; rm -rf "$to"
  if [ -L "$f" ]; then cp -P "$f" "$to"; else ln -s "$f" "$to"; fi
done
# The tools' scripts as stubs: run or sourced, each is the tools' own file at the tools' own path, so a launcher reads its sources and
# its kept build there and not in the world.
while IFS= read -r p; do
  to=$world/scripts/$p; mkdir -p "${to%/*}"
  case $p in
  *.sh)
    printf '#!/usr/bin/env bash\nif [ "${BASH_SOURCE[0]}" = "$0" ]; then exec %q "$@"; fi\n. %q\n' "$TOOLS/scripts/$p" "$TOOLS/scripts/$p" > "$to"
    chmod +x "$to" ;;
  *) ln -s "$TOOLS/scripts/$p" "$to" ;;
  esac
done < <(cd "$TOOLS/scripts" && find . -type f -o -type l | sed 's|^\./||')
while IFS= read -r p; do
  to=$world/scripts/$p; mkdir -p "${to%/*}"; rm -f "$to"; ln -s "$ROOT/scripts/$p" "$to"
done < <(cd "$ROOT" && [ -d scripts ] && cd scripts && find . -type f -o -type l | sed 's|^\./||')

# as hookrun.sh clears them: no session's escape, lane marker or feature reaches a suite
while IFS='=' read -r name _; do case $name in *_OK) unset "$name" 2>/dev/null ;; esac; done < <(env)
unset KARO_LANE_AGENT SUITE MAKEFLAGS MFLAGS MAKELEVEL CLAUDE_CODE_CHILD_SESSION CLAUDE_CODE_ENTRYPOINT
unset SPECIFY_FEATURE SPECIFY_FEATURE_DIRECTORY KARO_FEATURE_DIRECTORY KARO_EVENTS_DIR
# the build a session was started by, which a guard would ask for the project's programs in place of these tools
unset KARO_GATE_STARTED KARO_GATE_FRESH KARO_GATE_BUILD KARO_GATE_TREE
# the tools answer for this project, whose lists name its guards; without it a kept build answers for the tools' own checkout, which lists none
export KARO_PROJECT_TREE=$ROOT
# a tools' tree builds into its own target, never one named for the world (guard-shim.sh would name it so)
export KARO_GUARD_TARGET=${KARO_GUARD_TARGET:-$HOME/.cache/l7r-cargo-target/${TOOLS##*/}}
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
if [ -n "$HOOKRUN" ]; then (cd "$world" && "$world/tests/hooks/hookrun.sh" "$@"); exit; fi
# PROCESS: NONE - hookrun.sh's bound on one suite, so a hung one ends
bound=${HOOKS_SUITE_TIMEOUT_S:-1200}
one() { # <suite>
  mkdir -p "$W/tmp/$1"
  (cd "$world" && TMPDIR="$W/tmp/$1" timeout -k 5 "$bound" bash "$world/tests/hooks/$1") < /dev/null > "$W/logs/$1" 2>&1
  echo $? > "$W/logs/$1.rc"
}
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel
jobs=${HOOKS_JOBS:-$(n=$(nproc); echo $((n < 8 ? n : 8)))} running=0
for s in "${suites[@]}"; do
  one "$s" &
  running=$((running + 1))
  [ "$running" -lt "$jobs" ] || { wait -n; running=$((running - 1)); }
done
wait

red=()
for s in "${suites[@]}"; do
  [ "$(cat "$W/logs/$s.rc" 2>/dev/null)" = 0 ] || { red+=("$s"); printf '\nHOOK TESTS FAILED: %s\n' "$s"; tail -n 40 "$W/logs/$s" | sed 's/^/  /'; }
done
say "$((${#suites[@]} - ${#red[@]})) of ${#suites[@]} of this project's guard suites green"
[ "${#red[@]}" = 0 ] && [ "${#missing[@]}" = 0 ] || exit 1
[ -n "$ONLY" ] || [ -z "$ranat" ] || gate stamp --write hooks "$ranat" || say "no hooks stamp written: a hook path changed while the suites ran" >&2
exit 0
