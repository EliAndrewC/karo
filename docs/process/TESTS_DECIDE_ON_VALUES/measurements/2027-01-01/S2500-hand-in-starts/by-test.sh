#!/usr/bin/env bash
# by-test.sh [<words of libtest>]: the real git that each test of land_hand_in starts, by the program last built in this tree (measured in b4)
set -u
cd /karo/.worktrees/b4/rust/gate/crates/land_hand_in
exe=$(ls -t $HOME/.cache/l7r-cargo-target/b4/debug/deps/karo_gate_land_hand_in-* | while read -r f; do [ -x "$f" ] && [[ "${f##*/}" != *.* ]] && echo "$f" && break; done)
at=/tmp/standalone-s2500-told; : > $at; t=$(mktemp -d /tmp/standalone-s2500-td.XXXX)
env KARO_GIT_STARTS=$at TMPDIR=$t CARGO_MANIFEST_DIR=$PWD GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none timeout 150 "$exe" "$@" </dev/null 2>&1 | tail -5
echo "starts $(wc -l < $at)"; sort $at | uniq -c | sort -rn; rm -rf "$t"
