#!/usr/bin/env bash
# test-karo-gate.20.sh - THE SEARCH PROGRAM AND THE BROWSER PROGRAM ARE BUILT ONCE, FOR DEVELOP (the GM, 2026-12-24; `tools_side_build` in
# scripts/hooks/lib/tool-refresh.sh): after the refresh every hook needs, off its lock, only where their own sources moved; and every tree
# runs that build, but one whose own work is on the program. A fake cargo logs each build.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap ': > "$TMP/go"; rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
M="$TMP/main" B="$TMP/main/.worktrees/b1" L="$TMP/main/.worktrees/light1" K="$TMP/main/.worktrees/check" TOOLS="$TMP/tools" H="$TMP/home"
mkdir -p "$M/scripts/gates" "$M/scripts/hooks" "$M/scripts/container" "$M/.settings" "$M/.cargo" "$M"/rust/{gate,gate/crates/rustc,guard,embed,browser}/src "$H/.rustup/update-hashes"
echo 1.87 > "$H/.rustup/settings.toml"; echo h > "$H/.rustup/update-hashes/x"  # the toolchain the store's key names
mkdir -p "$M/.settings/project"; cp "$ROOT/.settings/project/names.toml" "$M/.settings/project/"
cp "$ROOT/scripts/gates/karo-gate.sh" "$M/scripts/gates/"; cp -r "$ROOT/scripts/hooks/lib" "$ROOT/scripts/hooks/karo-guard.sh" "$M/scripts/hooks/"
pkg() { printf '[[package]]\nname = "%s"\nversion = "%s"\n' "$1" "$2"; }
for c in gate gate/crates/rustc guard embed browser; do n=karo_${c##*/}; [ "$n" != karo_rustc ] || n=karo_gate_rustc; echo 'fn a() {}' > "$M/rust/$c/src/main.rs"; printf '[package]\nname = "%s"\n' "$n" > "$M/rust/$c/Cargo.toml"; done
for n in karo_gate karo_gate_rustc karo_guard l7r_embed l7r_browser; do pkg "$n" 0.1.0; done > "$M/rust/Cargo.lock"
: > "$M/rust/Cargo.toml"; : > "$M/.cargo/config.toml"; echo pin | tee "$M/scripts/container/onnxruntime.pin" > "$M/scripts/container/chromium.pin"
git init -q -b main "$M"; git -C "$M" add -A; git -C "$M" commit -qm base; git -C "$M" branch staging; git -C "$M" checkout -q -b develop
for t in "$B" "$L" "$K"; do git -C "$M" worktree add -q --detach "$t"; done
cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
tree="$*"; tree=${tree#*--manifest-path }; tree=${tree%%/rust/Cargo.toml*}; bins= out=tool
case " $* " in *" dev "*) out=debug ;; esac
for w in karo_guard:karo-guard:guard karo_gate:karo-gate:gate karo_gate_rustc:karo-rust:gate/crates/rustc l7r_embed:l7r-embed:embed l7r_browser:l7r-browser:browser karo_shop_two_words:karo-shop-two-words:shop/two_words; do
  case "$* " in *"-p ${w%%:*} "*) bins+=" ${w#*:}" ;; esac
done
echo "$out$(for b in $bins; do printf ' %s' "${b%%:*}"; done)" >> "$CALLS"
[ -z "${SAYS:-}" ] || echo "compiled$bins"
case "$bins" in *embed*|*browser*) [[ ! -e "$HOLDS" || $bins != *$(cat "$HOLDS")* ]] || while [ ! -e "$GO" ]; do sleep 0.05; done ;; esac
case "$bins" in *"$(cat "$BREAKS" 2>/dev/null || echo none)"*) echo "error: x" >&2; exit 101 ;; esac
mkdir -p "$CARGO_TARGET_DIR/$out"; cd "$CARGO_TARGET_DIR/$out" || exit 1
for b in $bins; do
  n=${b%%:*}; v=$(grep -c 'fn' "$tree/rust/${b#*:}/src/main.rs")
  rm -f "$n"; printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\n[ $# -gt 0 ] || { echo "usage: %s <cmd>" >&2; exit 2; }\necho "%s %s$v $*"\n' "$n" "$n" "$out" | sed "s/\$v/$v/" > "$n"; chmod +x "$n"
  echo "$PWD/$n: $tree/rust/${b#*:}/src/main.rs" > "$n.d"
done
EOS
chmod +x "$TMP/cargo"
export HOME="$H" CALLS="$TMP/calls" HOLDS="$TMP/holds" GO="$TMP/go" BREAKS="$TMP/breaks" KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo" \
  KARO_GATE_CARGO="$TMP/cargo" KARO_GUARD_CARGO="$TMP/cargo" KARO_TOOL_PHASE_GATE=/bin/true KARO_TOOLS_WAIT_SECS=300 KARO_BUILD_SLOT_DIR="$TMP/slots"
gate() { local t=$1; shift; KARO_GATE_TARGET="$TMP/t-${t##*/}" "$t/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/err" < /dev/null; }
built() { sort "$CALLS" 2>/dev/null | paste -sd, -; : > "$CALLS"; }
# settle: waits till no side build runs and none is queued. The lock alone does not say so: between one build's end and the taking of the lock by
# a call's own build queued behind it (`tools_side_wait`) it reads free, and that build then laid the commit from before the case's move
# (check-5332, r842). Each process of a build has the suite's tools in its environment, which the suite itself has not (test-project-tools.sh).
# Its bound ends a build that hangs, and is no measure of speed: at 20 s a loaded promotion looked while
# the second program still compiled (check-5120, r805), and at 30 s a call that was to answer was cut off
settle() { for _ in $(seq 4000); do flock -n "$TOOLS/side/lock" true 2>/dev/null && ! env -u KARO_TOOLS_DIR grep -qsF "KARO_TOOLS_DIR=$TOOLS" /proc/[0-9]*/environ && return 0; sleep 0.05; done; echo "      a side build still ran after 200 s"; return 1; }
tip() { git -C "$M" rev-parse develop; }
move() { echo "${2:-fn b() {\}}" >> "$M/$1"; git -C "$M" commit -qam "$1"; }
refresh() { flock "$TOOLS/lock" bash "$M/scripts/hooks/lib/tool-source.sh" refresh "$M" "$(tip)" > "$TMP/refresh" 2>&1; }
side() { refresh; flock "$TOOLS/side/lock" bash "$M/scripts/hooks/lib/tool-source.sh" side "$M" > "$TMP/side" 2>&1; }
at() { cat "$TOOLS/side/$1/commit" 2>/dev/null; }

# 1. develop's refresh, then the two: the refresh ends, its lock free, while they still compile
mkdir -p "$TOOLS"; echo "$M" > "$TOOLS/on"; : > "$HOLDS"; refresh
is "the refresh ended with the three kept" "$(tip)" "$(cat "$TOOLS/good/commit")"
for _ in $(seq 4000); do grep -q embed "$CALLS" && break; sleep 0.05; done
is "the search program compiles, after the three every hook needs" "tool l7r-embed" "$(tail -n 1 "$CALLS")"
is "...and holds the refresh's lock back from nobody" free "$(flock -n "$TOOLS/lock" echo free)"
is "...nor a call of the gate" "karo-gate tool1 x" "$(gate "$L" x)"
: > "$GO"; sleep 0.1; settle; rm -f "$HOLDS" "$GO"
is "each of the two built once and kept, of develop's commit" "$(tip) $(tip)" "$(at l7r-embed) $(at l7r-browser)"
is "...by the build that makes them fast" 2 "$(grep -cxE 'tool [a-z0-9]+-(embed|browser)' "$CALLS")"; built > /dev/null

# 1b. the settings' tables are read out of a long file at once: names.toml at 16 KB cost each call of the launcher 0.4 s, and a loaded
# promotion ran this suite and the push's past their bounds (check-5119, r804). Catches a reader that cuts the whole text at a pattern,
# whose time grows with the square of the length
mkdir -p "$TMP/long/.settings/project"
{ echo "[other]"; for i in $(seq 6000); do echo "word-$i = \"a value of no use to anyone here\""; done
  printf '%s\n' '[lists]' 'a = ["x"]' 'b = [' '  "y", # "not"' '  "z",' ']' 'open = ["w"' '[engines]' 'till = "rust/till p till"' '[last]'
} > "$TMP/long/.settings/project/names.toml"
is "a long file's tables are read, and at once" "y z,1,rust/till p till" "$(timeout 20 bash -c '. "$1/scripts/hooks/lib/engines.sh"
  project_list "$2" b; l=${PROJECT_LIST[*]}; project_list "$2" open; r=$?; engine_of till "$2"
  echo "$l,$r,$ENGINE_FOLDER $ENGINE_PKG $ENGINE_BIN"' _ "$ROOT" "$TMP/long")"

# ...and the launcher's one walk of the file (`TABLES_ONCE`) answers as the reader of one table does, over every table of ours and an odd file.
# Catches a walk that loses a table, its last row or the row after a list
mkdir -p "$TMP/odd"; cp "$ROOT/.settings/project/names.toml" "$TMP/odd/ours"; printf '[a]\nx = ["1"]\n[b]\n[c] # no\ny = 1\n[a]\nz\n\n[d]\nq = ["r"]' > "$TMP/odd/odd"
printf 'k = 1\n[[a]]\nq\n[a]\n[[c]]\nr [d]\n[d]' > "$TMP/odd/double"
is "one walk of the settings gives each table as it stands" "" "$(bash -c '. "$1/scripts/hooks/lib/engines.sh"; for f in "$2/ours" "$2/odd" "$2/double" "$2/gone"; do
  for t in $(grep -o "^\[[a-z-]*\]" "$f" 2>/dev/null | tr -d "[]") c none; do
    TABLES_ONCE=; table_rows "$f" "$t"; a="$? $TABLE_TEXT"; TABLES_ONCE=1; table_rows "$f" "$t"; [ "$a" = "$? $TABLE_TEXT" ] || echo "$f $t"; done; done' _ "$ROOT" "$TMP/odd")"
printf '[branches]\n<<<<<<< a\ndevelop = "x"\n' > "$TMP/odd/conflict"
is "...and a merge's conflict marks are seen in it" "0 1" "$(. "$ROOT/scripts/hooks/lib/engines.sh"; tables_conflict "$TMP/odd/conflict"; a=$?; tables_conflict "$TMP/odd/ours"; echo "$a $?")"
# a start that runs the kept build reads neither half of the tools' library, and each function of a half is there to ask (535 T32). Catches a start
# that reads 75 KB of shell it asks nothing of, and a function added to a half and not to its list, which a launcher would not find
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
for f in refresh command; do echo "echo $f >> '$TMP/halves'" >> "$K/scripts/hooks/lib/tool-$f.sh"; done
is "a start of the kept build reads neither half" "karo-gate tool1 layout x " "$(gate "$K" layout x) $(cat "$TMP/halves" 2>/dev/null)"
git -C "$K" checkout -q -- scripts
is "every function of a half can be asked before it is read" "" "$(TABLES_ONCE=1; . "$ROOT/scripts/hooks/lib/tool-source.sh"; for f in refresh command; do
  for n in $(grep -oE '^[a-z_]+\(\)' "$ROOT/scripts/hooks/lib/tool-$f.sh" | tr -d '()'); do [[ $(declare -f "$n") == *"/tool-$f.sh"* ]] || echo "$n"; done; done)"
is "...and is the real one once asked" "rust/gate/crates/checks" "$(TABLES_ONCE=1; . "$ROOT/scripts/hooks/lib/tool-source.sh"; tools_crate_of karo-gate check; echo "$TOOLS_CRATE")"
# a call made while a refresh runs reads no library and starts none: it ends at the lock. Catches the four `bash -n` a start back in each call
is "a refresh that runs is found by its lock, its library unread" "0 " "$(move rust/gate/src/main.rs; exec 7> "$TOOLS/lock"; flock 7
  . "$M/scripts/hooks/lib/tool-source.sh"; TOOLS_LIB=; tools_lib() { TOOLS_LIB=read; }; tools_check "$M"; echo "$? $TOOLS_LIB")"
git -C "$M" reset -q --hard HEAD~1
# the run's question whether its tools are its tree's code: asked once a build, by the judged tree alone, and by nobody once the mark stands
is "the compare with git is asked once, and of the run's own tree alone" "0 1 1 1" "$(. "$M/scripts/hooks/lib/tool-source.sh"
  export KARO_SUITE_OTHER="$TMP/mark" KARO_SUITE_OTHER_OF="$M:$TOOLS"; tools_judging "$M" x; a=$?; tools_judging "$B" x; a+=" $?"; tools_same_said x
  tools_judging "$M" x; a+=" $?"; tools_other "$M"; tools_judging "$M" y; echo "$a $?")"

# 2. every tree runs that build and compiles none: the coordinator's clone, a light one, promotion's check tree, a builder's
for t in "$M" "$L" "$K" "$B"; do is "${t##*/} runs the kept ones" "l7r-embed tool1 find x,l7r-browser tool1 crop y" "$(gate "$t" embed find x),$(gate "$t" browser crop y)"; done
is "print-fresh names the kept one" "$TOOLS/side/l7r-embed/l7r-embed" "$(KARO_GATE_PRINT_FRESH=1 gate "$B" embed)"
settle; is "nothing compiled" "" "$(built)"

# 3. only where their own sources moved
move rust/gate/src/main.rs; refresh; sleep 0.3; settle
is "the gate's sources moved: the refresh alone compiles" "tool karo-gate" "$(built)"
pkg karo_new 0.1.0 >> "$M/rust/Cargo.lock"; git -C "$M" commit -qam lock; side; is "another crate's line in the lockfile: neither of the two" "" "$(built | tr , '\n' | grep -E 'embed|browser')"
is "...and it is not asked again: kept as this commit's" "$(tip)" "$(at l7r-embed)"
move rust/embed/src/main.rs '// said'; side; is "a comment: none of the two" "" "$(built | tr , '\n' | grep -E 'embed|browser')"
move rust/embed/src/main.rs; side
is "the search program's own sources moved: it alone compiles, once" "tool l7r-embed" "$(built | tr , '\n' | grep -E 'embed|browser')"
is "...and every tree runs the new one" "l7r-embed tool2 x,l7r-browser tool1 x" "$(gate "$L" embed x),$(gate "$L" browser x)"
settle; is "...none compiled for it" "" "$(built)"

# 3b. one commit's build laid again (as another project's is when the running build moves): the folder a hook may be reading is left as it
# stands, and every link to it goes to the new one. Catches a program that is missing for a moment, which a hook then does without
# Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
links() { for l in "" running. before.; do readlink "$TOOLS/side/${l}l7r-embed"; done | paste -sd' ' -; }
was=$(readlink "$TOOLS/side/l7r-embed"); inode=$(stat -c %i "$TOOLS/side/$was")
for l in running before; do ln -sfn "$was" "$TOOLS/side/$l.l7r-embed"; done
rm "$TOOLS/side/l7r-embed/commit"; side; now=$(readlink "$TOOLS/side/l7r-embed")
is "laid again in a folder of its own, the one before it untouched" "new,$inode,$(tip)" "$([ "$now" != "$was" ] && echo new),$(stat -c %i "$TOOLS/side/$was" 2>/dev/null),$(at l7r-embed)"
is "...named by the commit at its end, and the running build's links with it" "$(tip) $now $now $now" "${now##*.} $(links)"
is "...none compiled for it" "" "$(built | tr , '\n' | grep -E 'embed|browser')"
rm "$TOOLS"/side/{running,before}.l7r-embed

# 4. a build that fails leaves the last kept one, says so once, and is not tried again within the hour
move rust/browser/src/main.rs; echo browser > "$BREAKS"; side; built > /dev/null
is "the last kept browser goes on" "l7r-browser tool1 x" "$(gate "$L" browser x)"
settle; built > /dev/null; gate "$L" browser x > /dev/null; settle; is "not tried again at each call" "" "$(built)"
is "...the line said" 1 "$(grep -c "l7r-browser of develop's .* the last kept one goes on" "$TOOLS/side/build.log" "$TMP/side" | awk -F: '$2 > 0 { n = 1 } END { print n + 0 }')"
rm -f "$BREAKS"; touch -d '2 hours ago' "$TOOLS/side/failed.l7r-browser"; gate "$L" browser x > /dev/null; sleep 0.3; settle
is "an hour on, a call starts it again" "l7r-browser tool2 x,no" "$(gate "$L" browser x),$([ -e "$TOOLS/side/failed.l7r-browser" ] && echo yes || echo no)"

# 5. a builder's tree whose own work is on the program builds its own, the cheap way; the other program is the kept one still
git -C "$B" checkout -q --detach develop; built > /dev/null; echo 'fn c() {}' >> "$B/rust/embed/src/main.rs"
is "its own edit: the cheap build, none for anybody else" "l7r-embed debug3 x,debug l7r-embed,l7r-browser tool2 x" "$(gate "$B" embed x),$(built),$(gate "$B" browser x)"
git -C "$B" commit -qam own; is "its commit, on neither branch" "l7r-embed debug3 x" "$(gate "$B" embed x)"

# 6. none kept: a call waits for the build and runs it; where that fails it is refused, and no tree compiles one
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; built > /dev/null
# (asked by a builder's own build too, of a program its task left alone, S2470: one built the map project's guards a minute before develop's
# build of them began, 2026-12-29; the plain call is the next case's)
git -C "$B" checkout -q --detach develop
is "none kept: waited for" "l7r-embed tool2 x" "$(KARO_GATE_OWN_BUILD=1 gate "$B" embed x)"
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; move rust/gate/src/main.rs; exec 8> "$TOOLS/lock"; flock 8; built > /dev/null
is "none kept and the refresh still at work: not waited for" "l7r-embed tool2 x,$(tip)" "$(timeout 200 "$L/scripts/gates/karo-gate.sh" embed x 2> "$TMP/err" < /dev/null 8>&-),$(at l7r-embed)"
exec 8>&-; settle; refresh
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; echo browser > "$HOLDS"
is "the search program kept, the browser's still compiling: not waited for" "l7r-embed tool2 x" "$(timeout 200 "$L/scripts/gates/karo-gate.sh" embed x 2> "$TMP/err" < /dev/null)"
: > "$GO"; settle; rm -f "$HOLDS" "$GO"
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; echo embed > "$BREAKS"; built > /dev/null
gate "$L" embed x > /dev/null; is "it fails: refused, saying where" "1 1" "$? $(grep -c "$TOOLS/side/l7r-embed/l7r-embed, and none is there" "$TMP/err")"

# 7. its Phase line names what cargo compiled, as the refresh's does (499 T62; test-karo-gate.5.sh)
printf '#!/usr/bin/env bash\nwhile [ $# -gt 1 ]; do [ "$1" = --cargo-json ] && cat "$2" >> "%s/said"; shift; done\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
settle; rm -f "$BREAKS" "$TOOLS"/failed "$TOOLS"/side/failed.*
move rust/embed/src/main.rs; SAYS=1 KARO_TOOL_PHASE_GATE="$TMP/phase-gate" side; settle
is "its Phase line names what cargo compiled" "compiled l7r-embed:embed" "$(grep embed "$TMP/said")"
is "...and the file is gone after" "" "$(ls "$TOOLS/side/target" | grep cargo.json)"
# 7b. a program that the project's list starts by `project <folder>` (F532.T24) is kept beside the two, built anew where the crates it is
# built on moved; a builder's tree builds one that develop does not hold yet, or that its own work is on, and none for an edit of those crates.
# Catches a listed program that no refresh builds, which every hook that asks for it would then skip for good
settle; built > /dev/null; git -C "$B" checkout -q --detach develop
mkdir -p "$B/rust/shop/two_words/src" "$B/.settings/project"; echo 'fn a() {}' > "$B/rust/shop/two_words/src/main.rs"
printf '[package]\nname = "karo_shop_two_words"\n[dependencies]\nkaro_gate = { path = "../../gate" }\n' > "$B/rust/shop/two_words/Cargo.toml"; pkg karo_shop_two_words 0.1.0 >> "$B/rust/Cargo.lock"
echo 'owed = "scripts/gates/karo-gate.sh project rust/shop/two_words reviews owed"' > "$B/.settings/project/reviews.toml"
is "not on develop yet: the builder's tree builds its own" "karo-shop-two-words debug1 reviews x,debug karo-shop-two-words" "$(gate "$B" project rust/shop/two_words reviews x),$(built)"
git -C "$B" add -A; git -C "$B" commit -qm shop
# (S2470: from a base at staging, its task having changed nothing of it)
printf '#!/usr/bin/env bash\ngrep -qx -e --kept-why <(printf "%%s\\n" "$@") && printf "%%s\\n" "$@" > "%s/why"\n' "$TMP" > "$TMP/why-gate"; chmod +x "$TMP/why-gate"
git -C "$M" branch -qf staging "$(git -C "$B" rev-parse HEAD)"; rm -rf "$TMP/t-${B##*/}"; KARO_TOOL_PHASE_GATE="$TMP/why-gate" gate "$B" project rust/shop/two_words x > /dev/null
is "on staging alone: built, its Phase line saying that develop lacks it" "no kept build (tool unchanged, built for: develop has no karo-shop-two-words yet)" "$(grep "tool unchanged" "$TMP/why")"
built > /dev/null; git -C "$M" merge -q --ff-only "$(git -C "$B" rev-parse HEAD)"; side
is "on develop: built with the others and kept" "tool karo-shop-two-words,$(tip)" "$(built | tr , '\n' | grep shop),$(at karo-shop-two-words)"
for t in "$M" "$L" "$K" "$B"; do is "${t##*/} runs the kept one" "karo-shop-two-words tool1 reviews x" "$(gate "$t" project rust/shop/two_words reviews x)"; done
is "a hook's ask too" "karo-shop-two-words tool1 x" "$(KARO_GATE_HOOK=1 gate "$L" project rust/shop/two_words x)"
settle; built > /dev/null; echo 'fn z() {}' >> "$B/rust/gate/src/main.rs"
is "a builder's edit of a crate it is built on: none built" "karo-shop-two-words tool1 x," "$(gate "$B" project rust/shop/two_words x),$(built)"
git -C "$B" checkout -q -- rust/gate; move rust/gate/src/main.rs; side
is "...that edit on develop: built anew, the two others not" "tool karo-shop-two-words" "$(built | tr , '\n' | grep -E 'embed|browser|shop')"
# Catches a verb new on develop, asked of the kept build of before it while the new one is owed, which answers it with its usage, read as
# the project's refusal (F532.T86); the gate is refreshed, and the list moved, before the programs kept beside it are built
# Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
settle; move rust/shop/two_words/src/main.rs 'fn v() { "boxes" }'; KARO_TOOLS_NO_SIDE=1 refresh
is "a verb the kept one lacks: the build that has it is waited for" "karo-shop-two-words tool2 reviews boxes" "$(gate "$M" project rust/shop/two_words reviews boxes)"
is "...and it is the kept one" "$(tip)" "$(at karo-shop-two-words)"
for f in "" shop rust/shop ../x/y rust/shop/two_words/src; do gate "$L" project $f > /dev/null; is "no package's folder [$f]: refused" "2 1" "$? $(grep -c 'usage: project rust/<folder>/<package>' "$TMP/err")"; done
settle; rm -rf "$TOOLS/side/karo-shop-two-words"*; echo shop > "$BREAKS"; KARO_GATE_HOOK=1 gate "$L" project rust/shop/two_words x > /dev/null
is "none kept: a hook's ask is skipped, as with any tool not built" 75 "$?"
settle; rm -f "$BREAKS" "$TOOLS"/side/failed.*; built > /dev/null
# 7c. a copy of this repository that the tools are not kept for (a builder's scratch clone, S2967) lays none of them under its own name: its
# call and a build asked for it leave the place as it was. Catches the kept programs passing from clone to clone, each asking while the
# other's stand there, with hooks told that none is kept
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
bash "$M/scripts/hooks/lib/tool-source.sh" side "$M" > /dev/null 2>&1; C="$TMP/copy"; git clone -q "$M" "$C"; echo 'fn y() {}' >> "$C/rust/shop/two_words/src/main.rs"; git -C "$C" commit -qam copy
laid() { cat "$TOOLS"/side/karo-shop-two-words/{clone,commit} | paste -sd' ' -; }
gate "$C" project rust/shop/two_words x > /dev/null; sleep 0.3; settle; is "a copy's call: the kept one is still develop's" "$M $(tip)" "$(laid)"
KARO_GATE_HOOK=1 gate "$C" project rust/shop/two_words x > /dev/null; sleep 0.3; settle; is "...its hook's too" "$M $(tip)" "$(laid)"
bash "$M/scripts/hooks/lib/tool-source.sh" side "$C" > /dev/null 2>&1; is "...and a build asked for it" "$M $(tip)" "$(laid)"
is "a hook here is served all the while" "karo-shop-two-words tool2 x" "$(KARO_GATE_HOOK=1 gate "$L" project rust/shop/two_words x)"
settle; built > /dev/null
# 8. it ends by having what later builds replaced removed from its own target, as the refresh does (S1826). Read in the detached
# build's log: it holds the lock as the refresh returns (535 T44), so it is the one that builds, and `side` after it finds nothing owed
# Asserts DISK_SWEPT_BY_AGE.tools_replaced
is "its own target is swept last" 1 "$(tail -n 1 "$TOOLS/side/build.log" | grep -c -- "^karo-guard .* --scratch-sweep replaced $TOOLS/side/target$")"
# 9. a builder's edit of a kept program's own folder is work of its own, its folder read from `[kept-programs]`
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
echo 'fn mine() {}' >> "$B/rust/embed/src/main.rs"
code() { ( . "$B/scripts/hooks/lib/tool-source.sh"; if tools_code_edited "$B" "$1"; then echo own; else echo kept; fi ); }
is "the search program's folder edited: its own, the browser's not" "own,kept" "$(code l7r-embed),$(code l7r-browser)"
settle; [ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
