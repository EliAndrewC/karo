#!/usr/bin/env bash
# trial.sh cold|edit <rounds>: by turns with serde_derive, syn, quote and proc-macro2 at 2 and at 0, uncached.
# cold: serde and the four it stands on, from nothing. edit: karo_queue (19 derives, the most of any crate) type-checked again after an
# edit, its libraries kept, so that what the macro takes to write its code is not lost in the crate's own compile
set -uo pipefail
K=$(cd "$(dirname "$0")" && pwd); cargo=$HOME/.cargo/bin/cargo; TIMEFORMAT='%R %U %S'
cd "$K/src" || exit 1
unset RUSTC_WRAPPER
M="--offline --manifest-path rust/guard/shared/queue/Cargo.toml"
t() { local n=$1 l s; shift; l=$(cut -d' ' -f1 /proc/loadavg); s=$( { time "$@" >/dev/null 2>>"$K/err"; } 2>&1 ) && echo "opt$o $n wall/user/sys $s load $l" || echo "opt$o $n FAILED"; }
for r in $(seq "$2"); do for o in $([ $((r % 2)) = 1 ] && echo 2 0 || echo 0 2); do
 cfg=(); for p in serde_derive syn quote proc-macro2; do cfg+=(--config "profile.dev.package.$p.opt-level=$o"); done
 export CARGO_TARGET_DIR=$K/$1-$o
 case $1 in
 cold) rm -rf "$CARGO_TARGET_DIR"; t serde-from-nothing $cargo build -q $M -p serde "${cfg[@]}";;
 edit) [ -e "$K/warm-$o" ] || { t first-check $cargo check -q $M "${cfg[@]}"; touch "$K/warm-$o"; }
  echo "// $r" >> rust/guard/shared/queue/src/lib.rs; t queue-checked-again $cargo check -q $M "${cfg[@]}";;
 esac
done; done
