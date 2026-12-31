#!/usr/bin/env bash
# run.sh <test program>: runs lane_tier's tests outside e2e whole, 8 at once, and prints processor seconds, wall seconds and the load.
cd "$(git rev-parse --show-toplevel)/rust/gate/crates/lane_tier"; t=$(mktemp -d); TIMEFORMAT="%U %S %R"
export TMPDIR=$t CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=karo_gate_lane_tier MAKELEVEL=1 MAKEFLAGS='' GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none
u=$( { time "$1" --skip e2e --test-threads=8 >"$t.out" 2>&1 </dev/null; } 2>&1 )
echo "$u" | awk -v l="$(cut -d' ' -f1 /proc/loadavg)" '{printf "cpu %.2f wall %s load %s ", $1+$2,$3,l}'; grep -o '[0-9]* passed; [0-9]* failed' "$t.out"; rm -rf "$t" "$t.out"
