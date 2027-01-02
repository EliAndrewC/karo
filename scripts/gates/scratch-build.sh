#!/usr/bin/env bash
# TOOL_RECORD: each build's Phase line, written by the placed cargo it runs
# scratch-build.sh - `make scratch-build`: the cargo words of KARO_SCRATCH_CARGO run in KARO_SCRATCH_DIR, a copy or a toy crate outside this
# tree, by the placed cargo (`placed/cargo` says what that gives), into KARO_SCRATCH_TARGET where one is named.
# A build of the tools, or by their profile, is refused there, whatever the folder (`hooks/lib/tool-compile.sh`).
# PROCESS: COMPILER_PLACES_SHARED.every_cargo_joins
set -uo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); top=$(cd "$here/../.." && pwd -P)
if [ -z "${KARO_SCRATCH_CARGO:-}" ] || [ -z "${KARO_SCRATCH_DIR:-}" ] || ! cd "$KARO_SCRATCH_DIR" 2>/dev/null; then
  echo 'make scratch-build: DIR=<a directory there is> and CARGO="<words>" are required - e.g. make scratch-build DIR=/ext/builds/scratch/<copy>/rust CARGO="build -p <package>"' >&2
  exit 2
fi
case $(pwd -P)/ in "$top"/*)
  echo "make scratch-build: $KARO_SCRATCH_DIR stands in this tree, whose code is built by make rust-test CRATE=<dir> or make builder-checks" >&2
  exit 2 ;;
esac
[ -z "${KARO_SCRATCH_TARGET:-}" ] || export CARGO_TARGET_DIR=$KARO_SCRATCH_TARGET
read -ra words <<< "$KARO_SCRATCH_CARGO"
exec "$here/placed/cargo" "${words[@]}"
