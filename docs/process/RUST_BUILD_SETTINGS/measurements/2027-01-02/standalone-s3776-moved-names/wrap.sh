#!/bin/bash
# Times each compile of variant V: A as cargo asks, B with a test program's metadata fixed, C with every workspace crate's fixed.
v=VARIANT
[ -n "$CARGO_CRATE_NAME" ] || exec "$@"
t=; c=; in=; for a; do case "$a" in --test) t=1;; 'feature="'*) c="$c,$a";; src/*|*/src/*.rs|*/tests/*.rs|*/build.rs) [ -z "$in" ] && in=$a;; esac; done
own=; case "$CARGO_MANIFEST_DIR" in */standalone-s3776-t/repo/*) own=1;; esac
fix=; [ $v = B ] && [ -n "$t" ] && fix=1; [ $v = C ] && [ -n "$own" ] && fix=1
if [ -n "$fix" ]; then
  n="fixed$t-$CARGO_PKG_NAME-$CARGO_CRATE_NAME-${in##*/repo/}-$c"; n=$(printf %s "$n" | tr -c 'A-Za-z0-9_-' _)
  args=(); for a; do case "$a" in metadata=*) a="metadata=$n";; esac; args+=("$a"); done; set -- "${args[@]}"
fi
TIMEFORMAT="%R %U %S $CARGO_CRATE_NAME test=$t"
exec 9>>/ext/builds/scratch/standalone-s3776-t/log$v
{ time "$@" 2>&8; } 8>&2 2>&9
