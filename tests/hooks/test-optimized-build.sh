#!/usr/bin/env bash
# test-optimized-build.sh - `make optimized-build` (scripts/gates/optimized-build.sh, S3682), by the real cargo on a toy of three crates:
# a tools folder whose `src` and `target` stand as develop's refresh leaves them, and a tree whose change is built over copies of both.
# It runs in a namespace with a tmpfs of its own, since a container's own disk holds no overlay. The account's home is a scratch one (`KARO_TOOLS_HOME`), so no machine place is held.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
if [ -z "${OPTIMIZED_SUITE_AT:-}" ]; then
  at=$(cd "$(mktemp -d)" && pwd -P)
  OPTIMIZED_SUITE_AT=$at unshare -Urm sh -c 'mount -t tmpfs tmpfs "$1"; cd "$1"; u=$2 g=$3; shift 3; exec unshare --map-user="$u" --map-group="$g" -U -- "$@"' sh \
    "$at" "$(id -u)" "$(id -g)" bash "$ROOT/tests/hooks/${0##*/}"
  rc=$?; rmdir "$at"; exit "$rc"
fi
TMP=$OPTIMIZED_SUITE_AT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^MAKE|^MFLAGS$|^RUSTC'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
home=$(getent passwd "$UID" | cut -d: -f6); CARGO="$home/.cargo/bin/cargo"
H="$TMP/account" TOOLS="$TMP/tools" W="$TMP/tree"; mkdir -p "$H/.cargo/bin" "$TMP/cgroup" "$TOOLS/src" "$TOOLS/target"
ln -s "$CARGO" "$H/.cargo/bin/cargo"; echo $((10 << 30)) > "$TMP/cgroup/memory.max"
printf '#!/usr/bin/env bash\necho "$*" >> "%s/phases"\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
export RUSTUP_HOME="${RUSTUP_HOME:-$home/.rustup}" CARGO_HOME="$home/.cargo" CARGO_NET_OFFLINE=true KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TOOLS" \
  KARO_TOOLS_TARGETS="$TMP/kept" KARO_MEM_CGROUP="$TMP/cgroup" KARO_BUILD_SLOT_POLL=0.05 KARO_TOOL_PHASE_GATE="$TMP/phase-gate"

# the toy: karo_gate prints what its two libraries say
crate() { mkdir -p "$W/rust/$1/src"; printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\n%s\n' "$2" "$3" > "$W/rust/$1/Cargo.toml"; }
says() { printf "pub fn says() -> &'static str {\n    \"%s\"\n}\n" "$2" > "$W/rust/$1/src/lib.rs"; }
crate gate karo_gate $'low = { path = "../low" }\nside = { path = "../side" }\n[[bin]]\nname = "karo-gate"\npath = "src/main.rs"'
crate low low ''; crate side side ''; says low one; says side one
echo 'fn main() { println!("{} {}", low::says(), side::says()); }' > "$W/rust/gate/src/main.rs"
printf '[workspace]\nmembers = ["gate", "low", "side"]\nresolver = "2"\n[profile.tool]\ninherits = "release"\nincremental = true\n' > "$W/rust/Cargo.toml"
(cd "$W/rust" && "$CARGO" generate-lockfile -q)
git init -q -b staging "$W"
commit() { git -C "$W" add -A; git -C "$W" commit -qm c; }
commit; base=$(git -C "$W" rev-parse HEAD)
# develop's refresh, as tool-refresh.sh leaves it: the checkout by an index of its own, the target, and the kept build
GIT_INDEX_FILE="$TOOLS/src.index" git -C "$W" --work-tree="$TOOLS/src" read-tree --reset -u "$base"
(cd "$TOOLS/src" && CARGO_TARGET_DIR="$TOOLS/target" "$CARGO" build -q --profile tool --manifest-path "$TOOLS/src/rust/Cargo.toml" -p karo_gate)
mkdir -p "$TOOLS/good.$base"; echo "$base" > "$TOOLS/good.$base/commit"
# every file of the target: its inode, size, time and content
stands() { (cd "$TOOLS/target" && find . -type f -printf '%i %s %T@ %p\n' | sort; find . -type f -exec cat {} + | sha256sum); }
was=$(stands)
built() { out=$(cd "$W" && env "$@" bash "$ROOT/scripts/gates/optimized-build.sh" 2> "$TMP/err"); rc=$?; }
compiled() { sed -n 's/^ *Compiling \([a-z_]*\) .*/\1/p' "$TMP/err" | sort | xargs; }

# another's commit on staging that develop does not hold, and this tree's edit after it
says low other; commit; says side two; echo '// new' > "$W/rust/side/src/new.rs"
# Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
built A=b
is "the changed crate and those above it alone are compiled" "0 karo_gate side" "$rc $(compiled)"
is "...the program is develop's with the tree's own change" "$TMP/kept/tree/optimized/karo-gate one two" "$out $("$out")"
is "...the kept build that is the before is named" 1 "$(grep -c "2 files changed from develop's $base.*REF=${base:0:10}" "$TMP/err")"
is "...develop's target stands untouched, and nothing is left beside it" "same src src.index target" \
  "$([ "$(stands)" = "$was" ] && echo same) $(cd "$TOOLS" && ls -d src* target* optimized* 2> /dev/null | xargs)"
is "...its build's line is named an optimized one" 1 "$(grep -c placed-cargo-optimized "$TMP/phases")"
printf '#!/usr/bin/env bash\n[[ $* != *overlay* ]] && exec %s "$@"\n' "$(command -v mount)" > "$TMP/mount"; mkdir "$TMP/no"; mv "$TMP/mount" "$TMP/no/"; chmod +x "$TMP/no/mount"
built PATH="$TMP/no:$PATH"
is "where no overlay can be: a whole copy, and the target untouched" "0 karo_gate side one two same" "$rc $(compiled) $("$out") $([ "$(stands)" = "$was" ] && echo same)"
built WHOLE=1
is "WHOLE=1: the tree as it stands, another's change with it" "0 karo_gate low side other two" "$rc $(compiled) $("$out")"
says low mine; built A=b
is "a change that conflicts with develop's checkout: the tree as it stands" "0 mine two" "$rc $("$out")"
says low other; echo broken > "$W/rust/side/src/lib.rs"; built A=b
is "one that does not compile: its exit, the way past named, the program of before kept" "101 1 mine two" \
  "$rc $(grep -c 'WHOLE=1 builds the tree' "$TMP/err") $("$TMP/kept/tree/optimized/karo-gate")"

# a refresh at work: its checkout under way
says side two; touch "$TOOLS/src.index.lock"; (sleep 0.5; rm "$TOOLS/src.index.lock") & built A=b; wait
is "a checkout under way is waited for" "0 one two" "$rc $("$out")"
# ...and a crate at compile, whose keys may speak for code not yet written: rustc says nothing of them, so the copy is looked at by a stand-in
mkdir -p "$TMP/bin"
for d in "$TOOLS"/target/tool/incremental/low-*/; do mkdir "$d/s-x-working"; : > "$d/s-x-working/part"; done
printf '#!/usr/bin/env bash\nfind "%s" -path "*links*" \\( -name thin-lto-past-keys.bin -o -name "*-working" \\) | grep -o "incremental/[a-z_]*" | sort -u | xargs > "%s/keys"\nexit 1\n' "$TOOLS" "$TMP" > "$TMP/bin/unshare"
chmod +x "$TMP/bin/unshare"; built PATH="$TMP/bin:$PATH"
is "the keys of a crate at compile are dropped, and no other's" "incremental/karo_gate incremental/side" "$(cat "$TMP/keys")"
built BIN=other
is "no such program" "2 1" "$rc $(grep -c 'is none of' "$TMP/err")"
built KARO_TOOLS_DIR="$TMP/none"
is "nothing compiled by a refresh yet: said" "2 1" "$rc $(grep -c 'has compiled nothing' "$TMP/err")"

# a whole build from nothing says what there is instead
mkdir -p "$TMP/copy/gate/crates"
hint() { KARO_SCRATCH_DIR=$1 KARO_SCRATCH_CARGO="$2" bash "$ROOT/scripts/gates/scratch-build.sh" 2>&1 | grep -c 'make optimized-build'; }
is "scratch-build names it for a copy of ours at an optimized setting alone" "1 0 0" \
  "$(hint "$TMP/copy" 'metadata --profile tool') $(hint "$TMP/copy" 'metadata --profile dev') $(hint "$TMP" 'metadata --release')"
[ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
