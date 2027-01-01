#!/usr/bin/env bash
# TOOL_RECORD: each run's Phase line (step `check`, name `rust-compiles`, its exit) in the event log of the tree it is booked to, written by build_slot_phase
# rust-compiles.sh <crate dir>... - `make rust-compiles`: `cargo check --all-targets` of each crate, the first red ending it, all under
# one build slot and the machine's token pool (497 T54; `scripts/hooks/lib/build-slot.sh`). Until then the recipe ran a bare cargo:
# no slot, no token and no Phase line, cargo's own -j (22) beside the pool's 8 compilers.
#
# ITS LINE AND START MARK ARE THE LANE TREE'S: the carry check runs it in a scratch repository (`lane_batch`'s `fixup_carry.rs`), whose
# event log goes with it, so `KARO_COMPILES_ROOT` names the tree they are booked to. The step is `check`, a compile alone.
# It names the crates it checked, up to the red one (537 T28).
# `KARO_GATE_CARGO` is a test's cargo, `KARO_GATE_TARGET` its target directory, as `karo-gate.sh` reads them.
# PROCESS: COMPILER_PLACES_SHARED.every_cargo_joins
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
top=$(git rev-parse --show-toplevel) || exit 2
root=${KARO_COMPILES_ROOT:-$top}
. "$here/../hooks/lib/build-slot.sh"
cargo=${KARO_GATE_CARGO:-cargo}
build_slot_cargo "$cargo"; home=$BUILD_SLOT_HOME
[ -z "${KARO_GATE_CARGO:-}" ] && [ -x "$home/.cargo/bin/cargo" ] && { cargo=$home/.cargo/bin/cargo; build_slot_cargo "$cargo"; }
. "$here/../hooks/lib/build-folder.sh"; build_name "$top"
target=${KARO_GATE_TARGET:-$home/.cache/l7r-cargo-target/$BUILD_NAME}
[ -d "$target" ] || build_folder "$top" "$target"
cd "$top" || exit 2
BUILD_SLOT_TARGET=$target/debug HOME=$home build_slot_take "${root##*/} (pid $$): cargo check --all-targets ($*)" "" "$root" rust-compiles check
t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}") rc=0 of=()
for c in "$@"; do
  of+=("$c")
  env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u RUSTC_WRAPPER -u RUSTC_WORKSPACE_WRAPPER RUSTUP_HOME="${RUSTUP_HOME:-$home/.rustup}" \
    CARGO_HOME="${CARGO_HOME:-$home/.cargo}" CARGO_TARGET_DIR="$target" ${BUILD_SLOT_WAY:+RUSTC_WRAPPER="$BUILD_SLOT_WAY"} \
    "$cargo" check --all-targets --quiet --manifest-path "$top/$c/Cargo.toml" || { rc=$?; break; }
done
build_slot_drop
gate=$(build_slot_writer "$target" "${KARO_TOOLS_DIR:-$home/.cache/l7r-tools}")
BUILD_SLOT_CRATES="${of[*]}" build_slot_phase "$gate" "$root" "$t0" "$rc" rust-compiles "" "" check
exit "$rc"
