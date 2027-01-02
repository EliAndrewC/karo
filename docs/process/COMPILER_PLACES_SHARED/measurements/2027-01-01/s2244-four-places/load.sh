#!/usr/bin/env bash
# load.sh <tree> <scratch dir> [<seconds at each limit>]: how many compiles run at once in a pool of 10 places while cargo builds go on, and the
# memory limit is lowered from 10 GiB to 8 under them and raised again.
# The pool is a private one (KARO_TOOLS_HOME): its tokens and its limit file are in the scratch directory, the machine's are not touched, and no place
# of the machine's is asked for. So the compiles must weigh nothing: a stub stands in rustc's place, sleeps a second, then compiles a crate of one
# function. Five launchers build workspaces of 60 such crates again and again through the tree's own build-slot.sh, each with the wrapper that
# gives way. A look each half second counts the stubs at work and the places held.
set -uo pipefail
tree=$1 at=$2 secs=${3:-45}; home=$at/home slots=$at/home/.cache/karo-build-slots
mkdir -p "$home/.cargo/bin" "$slots" "$at/cg" "$at/running"; ln -sf "$(PATH=$HOME/.cargo/bin:$PATH type -P cargo)" "$home/.cargo/bin/cargo"
echo 10 > "$slots/compiler-places"; echo $((10 << 30)) > "$at/cg/memory.max"
unset KARO_BUILD_TOKENS KARO_BUILD_SLOT_HELD CARGO_MAKEFLAGS MAKEFLAGS MFLAGS CARGO_BUILD_JOBS RUSTC_WRAPPER
real=$(cd "$tree/rust" && PATH=$HOME/.cargo/bin:$PATH rustc --print sysroot)/bin/rustc
cat > "$at/stub" <<S
#!/usr/bin/env bash
# rustc's stand-in: a compile sleeps a second first
[ -n "\${CARGO_CRATE_NAME:-}" ] || exec "$real" "\$@"
: > "$at/running/\$\$"; sleep 1; "$real" "\$@"; rc=\$?; rm "$at/running/\$\$"; exit \$rc
S
chmod +x "$at/stub"
export KARO_TOOLS_HOME=$home KARO_MEM_CGROUP=$at/cg KARO_BUILD_SLOT_DIR=$slots CARGO_INCREMENTAL=0 RUSTC=$at/stub
for w in 1 2 3 4 5; do
  mkdir -p "$at/w$w"; printf '[workspace]\nmembers = ["c*"]\nresolver = "2"\n' > "$at/w$w/Cargo.toml"
  for c in $(seq 60); do
    mkdir -p "$at/w$w/c$c/src"; printf '[package]\nname = "c%s"\nversion = "0.1.0"\nedition = "2021"\n' "$c" > "$at/w$w/c$c/Cargo.toml"
    echo "pub fn f() -> u64 { $c }" > "$at/w$w/c$c/src/lib.rs"
  done
done
touch "$at/go"
launcher() {
  . "$tree/scripts/hooks/lib/build-slot.sh"; build_slot_cargo "$home/.cargo/bin/cargo"
  while [ -e "$at/go" ]; do
    rm -rf "$at/w$1/target"; cd "$at/w$1" || return
    build_slot_take "load $1" "" "$at/w$1" load build; echo "$(date +%s) $1 began" >> "$at/builds"
    RUSTC_WRAPPER=$BUILD_SLOT_WAY "$home/.cargo/bin/cargo" build --offline -q 2>> "$at/err" && echo "$(date +%s) $1 ended" >> "$at/builds"
    build_slot_drop
  done
}
for w in 1 2 3 4 5; do launcher "$w" > /dev/null 2>> "$at/err" & done
look() {  # <phase> <seconds>
  local end=$((SECONDS + $2)) from=$SECONDS n t i f
  while [ "$SECONDS" -lt "$end" ]; do
    n=0; for f in "$at"/running/*; do [ -e "$f" ] && n=$((n + 1)); done
    t=0; for i in {0..9}; do [ -e "$slots/token-$i" ] && ! flock -n "$slots/token-$i" true && t=$((t + 1)); done
    echo "$1 $((SECONDS - from)) $n $t"; sleep 0.5
  done
}
look full "$secs"; echo $((8 << 30)) > "$at/cg/memory.max"; look lowered "$secs"; echo $((10 << 30)) > "$at/cg/memory.max"; look raised 15
rm "$at/go"; wait
