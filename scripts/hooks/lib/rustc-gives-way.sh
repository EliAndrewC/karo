#!/bin/sh
# rustc-gives-way.sh <rustc> <word>... - the compiler wrapper of a build that has no other: before a crate's compile begins, its compiler place
# goes back where another build waits for its first, and the compile waits for the next one its build gets (`slot/way.rs` says how).
# PROCESS: COMPILER_PLACES_SHARED.grown_place_given_back
f=${CARGO_MAKEFLAGS##*fifo:} f=${f%% *}
if [ -n "$CARGO_CRATE_NAME" ] && [ -e "$f.yield" ]; then
  p=${f##*/jobserver-}
  [ -d "/proc/${p%%-*}" ] && rm "$f.yield" 2>/dev/null && read -r p < "$f.go"
fi
exec "$@"
