#!/usr/bin/env bash
# TOOL_RECORD: a `Token` line for each place taken, in holds.jsonl beside the places, by _build_slot_join
# rustc-placed.sh <compiler> <word>... - the compiler wrapper of a cargo that took no compiler place: one called by its full path, which
# `placed/cargo` never sees, or started by a crate's test. Cargo finds it by CARGO_BUILD_RUSTC_WRAPPER, whatever name it was called by. That is
# set in each session the lane starts, in a replay's runs (`karo_lane_facts::placed_cargo`) and in a crate's tests (`rustc/run.rs`'s `tests_tmp`).
# RUSTC_WRAPPER stands over it, so each build that has the project's own wrapper keeps that, and a script that names one goes past this.
#
# Such a build compiles one crate at a time, each on a place it waits for: the lock on its build directory is held with the place, else each
# of its compiles would stand in line as a build of its own, a dozen at once. Both locks are the open files', which the compiler inherits,
# so they end with it however it ends. Nothing is said: cargo's words are read by the test that started it.
# WHY (S3489): 3 of the 12 scratch builds seen outside the places in the day before 2027-01-01T05Z went past the placed cargo.
# PROCESS: COMPILER_PLACES_SHARED.every_cargo_joins
f=${CARGO_MAKEFLAGS##*fifo:} f=${f%% *} p=${f##*/jobserver-}
# a question of cargo's, which compiles nothing; a build that holds its place; and one on the pool's own jobserver, its maker alive
ulimit -S -d hard # the bound of an own script whose cargo this serves (placed/own-script)
[ -n "${CARGO_CRATE_NAME:-}" ] && [ -z "${KARO_BUILD_SLOT_HELD:-}" ] || exec "$@"
case $f in */.cache/karo-build-slots/jobserver-*) [ -d "/proc/${p%%-*}" ] && exec "$@" ;; esac

# its cargo's own words and folder: a copy of the tools is compiled by no cargo but the launchers', which never come this far
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
if . "${BASH_SOURCE[0]%/*}/../hooks/lib/tool-compile.sh" 2>/dev/null && mapfile -d '' -t asked < "/proc/$PPID/cmdline"; then
  ! tool_compile_refused "$(readlink "/proc/$PPID/cwd")" "${asked[@]:1}" || exit 1
fi

was= out=
for a; do [ "$was" != --out-dir ] || out=$a; was=$a; done
out=${out%/deps} out=${out%/examples} out=${out%/build/*}
{ [ -d "$out" ] && exec {one}< "$out" && flock "$one"; } 2>/dev/null
if . "${BASH_SOURCE[0]%/*}/../hooks/lib/build-slot.sh"; then
  # one compile grows by no further place, so nothing stands beside it to offer one
  _build_slot_broker() { :; }
  build_slot_cargo cargo
  places=$BUILD_SLOT_HOME/.cache/karo-build-slots _BUILD_SLOT_WAITS=
  mkdir -p "$places" && KARO_TOOL_BUILD_SLOT=${KARO_PLACED_BUILD:-wide} _build_slot_join "$places" "${KARO_BUILD_CRITICAL:-}" "" rustc-placed
  [ -z "$_BUILD_SLOT_WAITS" ] || echo "${EPOCHREALTIME/[.,]/}" >> "$_BUILD_SLOT_WAITS"
  # the place kept, by its open file, and all else the join set put back
  BUILD_SLOT_TOKEN=; build_slot_drop
fi > /dev/null 2>&1
# its cargo was stopped while it waited
[ -d "/proc/$PPID" ] || exit 1
exec "$@"
