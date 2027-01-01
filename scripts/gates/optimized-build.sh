#!/usr/bin/env bash
# TOOL_RECORD: each build's Phase line (`placed-cargo-optimized`), written by the placed cargo it runs
# optimized-build.sh - `make optimized-build [BIN=karo-gate|karo-guard|karo-rust] [WHOLE=1]`: this tree's change as an optimized program, built as
# develop's tools are, for a speed-up's `after` (`make callgrind BIN=`, or a run beside the kept build). It names the kept build that is the
# `before`, and prints the program's path last.
#
# ONLY WHAT THE TREE CHANGED IS COMPILED (S3682). Develop's refresh keeps its checkout (`src`) and cargo's folder (`target`) under the tools'
# folder. Cargo knows a crate by its path and a file by its time, so a copy elsewhere, or a fresh one, is built from nothing: 7 to 18
# minutes. Here both are copied, and cargo runs in a mount namespace where the copies stand at the places of the originals. No other
# process sees them, and they are removed at the end.
#
# WHAT IS BUILT is develop's checkout with the tree's own change merged in: its edits since it left `staging`. What others have on `staging`
# and develop does not hold yet is left out, or it would be compiled too and be part of what is compared. Where the two conflict, or by
# WHOLE=1, it is the tree as it stands.
#
# DEVELOP'S TARGET IS NEVER WRITTEN. Its copy is of hard links, and lies under an overlay, so a write goes to a layer of this run's own:
# rustc does write one file in place (`thin-lto-past-keys.bin`), and by wrong keys a later build would take old optimized code for new.
# A folder that can hold no overlay (one on a container's own disk) gets a whole copy.
# A REFRESH MAY BE AT WORK MEANWHILE and is not waited for. So what is written in place is copied and not linked; the fingerprints go
# first, since one is written after what it speaks for, and one half replaced is at worst compiled again; the keys of a crate at compile
# are dropped; and where the checkout moved (`src.index`) the copy is made again, for an old fingerprint could then stand by newer code.
# PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out
set -uo pipefail
{ # one block, read whole before it runs: an edit of this file while a build goes on would break it
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
die() { echo "make optimized-build: $*" >&2; exit 2; }
tree=$(git rev-parse --show-toplevel) || die 'not inside a git tree'
case ${BIN:=karo-gate} in
  karo-gate) crate=karo_gate ;; karo-guard) crate=karo_guard ;; karo-rust) crate=karo_gate_rustc ;;
  *) die "BIN=$BIN is none of karo-gate, karo-guard, karo-rust" ;;
esac
. "$here/../hooks/lib/tool-source.sh"; . "$here/../hooks/lib/build-folder.sh"; . "$here/../hooks/lib/branches.sh"
tools_cargo; tools_at "$TOOLS_REAL"; branch_names "$tree"
src=$TOOLS/src
target=$(realpath -e "$TOOLS/target" 2>/dev/null) && [ -d "$target/tool/.fingerprint" ] && [ -d "$src/rust" ] \
  || die "develop's refresh has compiled nothing in $TOOLS to build upon"
# the folders that programs are built from; what stands in the others is read where it stands
parts=(rust scripts .settings .cargo)

# what a run killed outright left behind
find "${target%/*}" -maxdepth 1 -name 'optimized.*' -mmin +720 -exec rm -rf {} + # PROCESS: GUESS - 12 hours, past any build
at=$(mktemp -d "${target%/*}/optimized.XXXXXX") || die "no folder beside $target"
job=
trap 'rc=$?; trap "" TERM INT HUP; [ -z "$job" ] || { kill "$job"; wait "$job"; } 2>/dev/null; chmod -f 700 "$at/work/work"; rm -rf "$at"; exit "$rc"' EXIT
trap 'exit 143' TERM; trap 'exit 130' INT; trap 'exit 129' HUP
mkdir "$at"/{upper,work}

# checkout_at: the checkout as it stands, in one line; false while git is moving it
checkout_at() { [ ! -e "$TOOLS/src.index.lock" ] && stat -c '%i %Y %s' "$TOOLS/src.index"; }
# copied: both copied, false where the checkout moved meanwhile. A file the refresh replaces under the copy is missed without harm
copied() {
  local was now part w links=$at/links/tool
  was=$(checkout_at) || return 1
  rm -rf "$at/src" "$at/links"; mkdir -p "$at/src" "$links"
  cp -a "$target/tool/.fingerprint" "$target/tool/build" "$links/" 2>/dev/null
  for part in "${parts[@]}"; do [ ! -e "$src/$part" ] || cp -a "$src/$part" "$at/src/" 2>/dev/null; done
  cp "$TOOLS/src.index" "$at/index"
  ( cd "$target/tool" && find deps incremental -type f \( -name '*.d' -o -name '*.lock' -o -name thin-lto-past-keys.bin \) -print0 \
    | tar -c --null -T - | tar -x -C "$links"; cp -aln deps incremental "$links/" ) 2>/dev/null
  for w in "$links"/incremental/*/*-working; do [ ! -e "$w" ] || rm -rf "$w" "${w%/*}"/*/thin-lto-past-keys.bin; done
  now=$(checkout_at) && [ "$was" = "$now" ]
}
tries=0
until copied; do
  tries=$((tries + 1)); [ "$tries" -lt 20 ] || die "develop's checkout moved under 20 copies of it; ask again" # PROCESS: GUESS
  sleep 1
done

# the three as git's trees: the checkout's, the tree's own as it stands, edits and new files with it, and what it began from
# (the index keeps its own time: by a later one git takes an edit of the same size, made in the second of the last commit, for none)
made=$(GIT_INDEX_FILE=$at/index git -C "$tree" write-tree) || die "$TOOLS/src.index could not be read"
cp -p "$(git -C "$tree" rev-parse --path-format=absolute --git-path index)" "$at/own" \
  && for part in "${parts[@]}"; do [ ! -e "$tree/$part" ] || GIT_INDEX_FILE=$at/own git -C "$tree" add -A -- "$part"; done
mine=$(GIT_INDEX_FILE=$at/own git -C "$tree" write-tree) || die "$tree could not be read"
said="the tree as it stands" want=$mine
if [ -z "${WHOLE:-}" ] && base=$(git -C "$tree" merge-base HEAD "$BRANCH_STAGING" 2>/dev/null) \
  && merged=$(git -C "$tree" merge-tree --write-tree --merge-base="$base^{tree}" "$made" "$mine" 2>/dev/null); then
  want=$merged said="develop's checkout and this tree's own change"
fi
changed=0
while IFS= read -r -d "" how && IFS= read -r -d '' file; do
  rm -f "$at/src/$file"; changed=$((changed + 1))
  [ "$how" = D ] || { mkdir -p "$at/src/${file%/*}" && git -C "$tree" cat-file blob "$want:$file" > "$at/src/$file"; } || die "$file could not be read"
done < <(git -C "$tree" diff-tree -r -z --no-renames --name-status "$made" "$want" -- "${parts[@]}")
for part in "$tree"/* "$tree"/.[!.]*; do
  case ${part##*/} in .git) ;; *) [ -e "$at/src/${part##*/}" ] || ln -s "$part" "$at/src/" ;; esac
done
before=
for w in "$TOOLS"/good.*/commit; do
  tools_first "$w"; [ "$(git -C "$tree" rev-parse --verify --quiet "$TOOLS_LINE^{tree}")" != "$made" ] || before=$TOOLS_LINE
done
echo "make optimized-build: $BIN of $said, $changed files changed from develop's ${before:-checkout}${before:+, whose kept build is the before (make callgrind REF=${before:0:10})}" >&2

env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u RUSTC_WORKSPACE_WRAPPER -u RUSTC_WRAPPER -u LLVM_PROFILE_FILE \
  CARGO_TARGET_DIR="$TOOLS/target" unshare -Urm sh -c '
    u=$1 g=$2; mount --bind "$3/src" "$4" \
      && { mount -t overlay -o "userxattr,lowerdir=$3/links,upperdir=$3/upper,workdir=$3/work" overlay "$5" 2> /dev/null \
        || { cp -a "$3/links/." "$3/upper/" && mount --bind "$3/upper" "$5"; }; } && cd "$4" || { echo "make optimized-build: the copies could not be mounted" >&2; exit 97; }
    shift 5; exec unshare --map-user="$u" --map-group="$g" -U -- "$@"' sh "$(id -u)" "$(id -g)" "$at" "$src" "$target" \
  "$here/placed/cargo" build --profile tool --manifest-path "$src/rust/Cargo.toml" -p "$crate" &
job=$!
wait "$job"; rc=$?; job=
[ "$rc" -eq 0 ] || { [ "$want" = "$mine" ] || echo "make optimized-build: where the change needs what develop does not hold yet, WHOLE=1 builds the tree as it stands" >&2; exit "$rc"; }
build_name "$tree"
program=$at/upper/tool/$BIN
out=${KARO_TOOLS_TARGETS:-$TOOLS_REAL/.cache/l7r-cargo-target}/$BUILD_NAME/optimized
mkdir -p "$out" && cp "$program" "$out/$BIN.new" && mv -f "$out/$BIN.new" "$out/$BIN" || die "$BIN could not be kept in $out"
echo "$out/$BIN"
exit 0
}
