#!/usr/bin/env bash
# test-karo-gate.8.sh - the eighth shard of karo-gate.sh's suite: A BUILD IS OWED WHERE A FILE THE BINARY WAS BUILT FROM MOVED (489 T63;
# `stale` in scripts/gates/karo-gate.sh). A scratch tree whose fake cargo writes each binary with cargo's own list of its sources beside
# it (`<binary>.d`): a test, a guide or a crate outside the list runs the binary there is, its id and time brought up to date; a listed
# source, a manifest that says something else, the lockfile, or a list that cannot vouch for the binary builds as before.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset KARO_GATE_FRESH KARO_GATE_PRINT_FRESH KARO_GATE_TOOLS KARO_GATE_STALE_OK KARO_GATE_NO_BUILD KARO_GATE_HOOK KARO_GATE_OWN_BUILD KARO_TOOLS_DIR KARO_BUILD_SLOT_DIR

C="$TMP/tree"; mkdir -p "$C/scripts/gates" "$C/scripts/hooks/lib" "$C/rust/gate/src" "$C/rust/gate/crates/core" "$C/rust/guard/src" "$C/rust/guard/shared"
cp "$ROOT/scripts/gates/karo-gate.sh" "$C/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/"*.sh "$C/scripts/hooks/lib/"
for f in Cargo.toml Cargo.lock gate/Cargo.toml gate/CLAUDE.md gate/src/main.rs gate/src/tests.rs gate/crates/core/lib.rs guard/src/lib.rs guard/shared/lib.rs; do echo a > "$C/rust/$f"; done
git init -q -b main "$C" && git -C "$C" add -A && git -C "$C" commit -qm base
cat > "$TMP/cargo" <<'EOF'
#!/usr/bin/env bash
echo built >> "$CALLS"
[ -n "${BREAK:-}" ] && exit 101
[ -n "${EDIT_MEANWHILE:-}" ] && { sleep 0.05; echo meanwhile > "$EDIT_MEANWHILE"; sleep 0.05; }
t=$CARGO_TARGET_DIR/tool; mkdir -p "$t"
# the one binary asked for, as cargo builds it
b=karo-gate own=" $LISTED/rust/gate/src/main.rs"; case " $* " in *" karo-rust "*) b=karo-rust own= ;; esac
printf '#!/usr/bin/env bash\necho "ran $*"\n' > "$t/$b"; chmod +x "$t/$b"
echo "$t/$b:$own $LISTED/rust/gate/crates/core/lib.rs $LISTED/rust/guard/shared/lib.rs" > "$t/$b.d"
EOF
chmod +x "$TMP/cargo"
export CALLS="$TMP/calls" LISTED="$C" KARO_GATE_TARGET="$TMP/target" KARO_GATE_CARGO="$TMP/cargo"
BIN="$TMP/target/tool/karo-gate"
gate() { "$C/scripts/gates/karo-gate.sh" "$@" 2>/dev/null; }
# said <gate words>...: what the call printed and the builds it made
said() { local out; : > "$CALLS"; out=$(gate "$@"); mapfile -t BUILDS < "$CALLS"; echo "$out, ${#BUILDS[@]} built"; }
# a wait for the clock, and what a case writes, start no process (535 T43)
mkfifo "$TMP/nap"; exec {NAP}<> "$TMP/nap"
sleep() { local _; read -rt "$1" -u "$NAP" _; return 0; }
# edit <file>: written now, past the last build's start whatever the clock's grain
edit() { sleep 0.03; echo b >> "$C/rust/$1"; sleep 0.03; }
# built: the tree as committed, the gate built from it. karo-rust is built where a case asks it, not before each of the 32 (535 T10)
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# A commit is built by the launcher once; after that its build is laid again from a copy, its times moved on past the tree put back (535 T25)
built() {
  local copy; git -C "$C" checkout -q -- .; git -C "$C" clean -qfd; rm -rf "$TMP/target"; sleep 0.03
  copy=$TMP/built.$(git -C "$C" rev-parse HEAD)
  if [ -d "$copy" ]; then cp -r "$copy" "$TMP/target"; touch -r "$BIN.d" "$BIN.began" "$BIN"
  else gate x > /dev/null; cp -r "$TMP/target" "$copy"; fi
}

# 1. a file no binary was built from: the binary there is, no build
built; gate rust x > /dev/null
is "nothing moved: no build" "ran x, 0 built" "$(said x)"
for f in gate/src/tests.rs gate/CLAUDE.md guard/src/lib.rs gate/src/new_tests.rs; do
  edit "$f"
  is "$f, in no list: no build" "ran x, 0 built" "$(said x)"
done
is "karo-rust: a guard source it does not build on: no build" "ran y, 0 built" "$(said rust y)"
# its id names the tree as it stands, as the empty build wrote it (451 T197), and the next call's walk finds nothing newer
blob=$(git -C "$C" hash-object "$C/rust/gate/src/tests.rs")
case $(cat "$BIN.build.json") in *"\"rust/gate/src/tests.rs\": \"$blob\""*) got=named ;; *) got=$(cat "$BIN.build.json") ;; esac
is "its id names the uncommitted test at its blob" named "$got"
is "the binary is stamped past the test" "" "$(find "$C/rust" -newer "$BIN")"
# EVERY KIND OF CHANGE GIT NAMES, IN ONE ID (535 T42): a file staged under a new name by that name, one gone as deleted, a name with a space or a quote
# as it is. Catches the one ask of git read by the wrong field, and the blobs, asked together, given to each other's files
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
git -C "$C" mv rust/gate/src/tests.rs rust/gate/src/moved_tests.rs; rm "$C/rust/guard/src/lib.rs"; edit "gate/src/a b_tests.rs"; edit 'gate/src/q"_tests.rs'; echo c >> "$C/rust/gate/src/a b_tests.rs"
said x > /dev/null; at() { git -C "$C" hash-object "$C/rust/gate/src/$1"; }
is "its id: renamed, gone, a space" "$(git -C "$C" rev-parse HEAD) $(at moved_tests.rs) deleted $(at 'a b_tests.rs')" \
  "$(jq -r '[.commit, .dirty["rust/gate/src/moved_tests.rs"], .dirty["rust/guard/src/lib.rs"], .dirty["rust/gate/src/a b_tests.rs"]] | join(" ")' "$BIN.build.json")"
git -C "$C" mv rust/gate/src/moved_tests.rs rust/gate/src/tests.rs; git -C "$C" checkout -q -- rust/guard; rm "$C/rust/gate/src/a b_tests.rs" "$C/rust/gate/src/q\"_tests.rs"
git -C "$C" add -A; git -C "$C" commit -qm tests; edit gate/CLAUDE.md; git -C "$C" commit -qam guide
is "a guide committed: no build" "ran x, 0 built" "$(said x)"
is "its id names the new commit" "{\"commit\": \"$(git -C "$C" rev-parse HEAD)\", \"dirty\": {}}" "$(cat "$BIN.build.json")"
edit gate/src/tests.rs
is "print-fresh: the binary named, no build" "$BIN, 0 built" "$(KARO_GATE_PRINT_FRESH=1 said)"
edit gate/src/tests.rs
is "a hook's query: it runs, not skipped as unbuilt" "ran x, 0 built" "$(KARO_GATE_HOOK=1 said x)"

# 2. whatever the binary was built from: built
for f in gate/src/main.rs guard/shared/lib.rs gate/Cargo.toml Cargo.toml Cargo.lock; do
  built; edit "$f"
  is "$f edited: built" "ran x, 1 built" "$(said x)"
done
built; edit gate/src/tests.rs; gate x > /dev/null; edit gate/src/main.rs
is "a listed source edited after a test was: built" "ran x, 1 built" "$(said x)"
built; mkdir -p "$C/.cargo"; sleep 0.03; echo b > "$C/.cargo/config.toml"
is "cargo's configuration edited: built" "ran x, 1 built" "$(said x)"
built; edit gate/src/main.rs; BREAK=1 gate x > /dev/null; edit gate/src/tests.rs
is "a build that failed, then a test edited: built" "ran x, 1 built" "$(said x)"

# 2b. A MANIFEST OR CARGO'S CONFIGURATION IS READ BY WHAT IT SAYS (S161): a comment, a blank line or white space owes no build, a word does,
# and so does any edit of a file whose text the reader cannot be sure of. Catches a comment that sends a build to a wide slot, and a changed
# word, or a changed file put back over a red build, read as nothing moved
# put <file> <text>: the file written now, whole
put() { [ -d "$C/${1%/*}" ] || mkdir -p "$C/${1%/*}"; sleep 0.03; printf '%b' "$2" > "$C/$1"; sleep 0.03; }
said_at() { built; put "$1" "$2"; gate x > /dev/null; }  # built with <file> saying <text>
said_at rust/Cargo.toml '[a]\nk = "v"\n'
put rust/Cargo.toml '# why\n\n[a]\n  k = "v" # a note\r\n'
is "a comment alone: no build" "ran x, 0 built" "$(said x)"
put rust/Cargo.toml '# why\n[a]\nk = "w"\n'
is "a word: built" "ran x, 1 built" "$(said x)"
# WHAT A FILE SAYS IS ASKED OF ITS FUNCTION, two texts compared, not of a build each (535 T11)
S=$TMP/said; mkdir -p "$S/rust/x"
says() { printf '%b' "$1" > "$S/rust/x/Cargo.toml"; ( . "$C/scripts/hooks/lib/build-slot.sh"; _build_slot_said "$S" "$S/rust/x/Cargo.toml" ); }
same() { [ "$(says "$1")" = "$(says "$2")" ] && echo same || echo differs; }
is "a # inside a string is no comment" differs "$(same "[a]\nk = \"a#b\"\n" "[a]\nk = \"a#d\"\n")"
is "nor inside a single-quoted one" differs "$(same "[a]\nl = '#c'\n" "[a]\nl = '#e'\n")"
for text in 'k = """\n# text\n"""\n' "k = '''\n# text\n'''\n" 'k = "a\\\\b" # c\n' 'k = "open # c\n' 'build = "b.rs"\n'; do
  is "a text not read (${text%%\\n*}) never reads as unmoved" differs "$(same "$text" "$text")"
done
built
is "every manifest and cargo's configuration are read" ".cargo/config.toml rust/Cargo.toml rust/gate/Cargo.toml " \
  "$( (. "$C/scripts/hooks/lib/build-slot.sh"; mkdir -p "$C/.cargo"; : > "$C/.cargo/config.toml"; _build_slot_manifests "$C") | sed "s|^$C/||" | LC_ALL=C sort | tr '\n' ' ')"
built; put rust/gate/build.rs 'x'; put rust/gate/Cargo.toml 'a\n'; gate x > /dev/null; put rust/gate/Cargo.toml '# why\na\n'
is "a crate with a build script: built" "ran x, 1 built" "$(said x)"
built; put rust/gate/crates/new/Cargo.toml '# why\n'
is "a manifest there was none of: built" "ran x, 1 built" "$(said x)"
built; rm "$BIN.began.said"; put rust/Cargo.toml '# why\na\n'
is "no record of what they said: built" "ran x, 1 built" "$(said x)"
built; put rust/Cargo.toml 'b\n'; BREAK=1 gate x > /dev/null; put rust/Cargo.toml 'a\n'
is "a word that built red, put back: built" "ran x, 1 built" "$(said x)"
built; put rust/Cargo.toml '# why\na\n'; edit gate/src/main.rs; BREAK=1 gate x > /dev/null; touch -d '-1 hour' "$C/rust/gate/src/main.rs"
mkdir -p "$C/.git"; (cd "$C" && find rust/gate/src/main.rs -printf '%T@ %C@ %p\n' | sed -E 's/([.][0-9]{9})0 /\1 /g') > "$C/.git/given-times"  # the case's own old time, no file put back
is "a comment beside a source that built red: the record stands" "ran x, 0 built" "$(said x)"

# A DIRECTORY CARGO LISTS IS LOOKED INTO, and a file by the shell itself (535 T42): catches a file under it that moved and is not seen
told() ( . "$C/scripts/hooks/lib/build-slot.sh"; echo "$TMP/x: $C/rust/gate/src/main.rs $TMP/inc" > "$TMP/x.d"; build_slot_tell "$TMP/x.began" "$C" "" "$TMP/x"; echo "${BUILD_SLOT_TOLD:-$BUILD_SLOT_WHY}" )
built; mkdir "$TMP/inc"; echo a > "$TMP/inc/f"; cp "$TMP/cargo" "$TMP/x"; sleep 0.03; : > "$TMP/x.began"
is "a listed directory, nothing in it moved: nothing to build" none "$(told)"
sleep 0.03; echo b > "$TMP/inc/f"; is "a file in it moved: owed" "newer: $TMP/inc/f" "$(told)"

# 3. a list that cannot vouch for the binary: built
built; rm "$C/rust/guard/shared/lib.rs"
is "a listed source gone: built" "ran x, 1 built" "$(said x)"
built; rm "$BIN.d"; edit gate/src/tests.rs
is "no list: built" "ran x, 1 built" "$(said x)"
built; rm "$BIN.began"; edit gate/src/tests.rs
is "no build's start kept: built" "ran x, 1 built" "$(said x)"
cp -r "$C" "$TMP/other"
built; LISTED="$TMP/other"; rm "$BIN"; gate x > /dev/null; LISTED="$C"; edit gate/src/tests.rs
is "a list that names another tree's sources: built" "ran x, 1 built" "$(said x)"

# 4. a source edited while its build runs is not in it: the next call builds
built; edit gate/src/main.rs
EDIT_MEANWHILE="$C/rust/gate/crates/core/lib.rs" gate x > /dev/null
is "a source edited during the build: built again" "ran x, 1 built" "$(said x)"
is "and then not again" "ran x, 0 built" "$(said x)"

[ "$FAILED" -eq 0 ] && echo "test-karo-gate.8.sh: all passed"
exit "$FAILED"
