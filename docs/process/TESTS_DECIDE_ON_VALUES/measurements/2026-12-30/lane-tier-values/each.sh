#!/usr/bin/env bash
# each.sh <test program of lane_tier> <out>: each of its tests outside e2e alone, six at a time: milliseconds of processor time, user and system seconds, name.
export exe=$1 here; here=$(git rev-parse --show-toplevel)/rust/gate/crates/lane_tier
each(){
  cd "$here" || exit; t=$(mktemp -d); TIMEFORMAT="%U %S"
  export TMPDIR=$t CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=karo_gate_lane_tier MAKELEVEL=1 MAKEFLAGS='' GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none
  u=$( { time "$exe" --exact "$1" --test-threads=1 >/dev/null 2>&1 </dev/null; } 2>&1 )
  echo "$(echo "$u" | awk '{print ($1+$2)*1000}') $u $1"; rm -rf "$t"
}
export -f each
"$exe" --list | sed -n 's/: test$//p' | grep -v e2e | xargs -P 6 -I{} bash -c 'each {}' > "$2"
