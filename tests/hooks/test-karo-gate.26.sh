#!/usr/bin/env bash
# test-karo-gate.26.sh - the twenty-sixth shard of karo-gate.sh's suite: A GATE RUN TAKES ITS TOOLS ONCE, BEFORE ITS FIRST CHECK (534 T28;
# scripts/gates/gate-tools.sh). Validation's tree, at a commit develop has moved past, over kept builds made by hand: the build of its own
# code is named, each launcher then runs that one, and nothing is compiled. And a clone with no kept tools, whose first call makes all three.
# Asserts HOOK_AND_GUARD_BRANCH.guard_from_develop.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^MAKE|^MFLAGS$'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
cd "$TMP" || exit 1

M="$TMP/main"
mkdir -p "$M/scripts/gates" "$M/scripts/hooks" "$M/scripts/container" "$M/rust/gate/src" "$M/rust/guard/src" "$M/.cargo" "$M/.settings/project"
cp "$ROOT/scripts/gates/"{karo-gate,gate-tools}.sh "$M/scripts/gates/"; cp "$ROOT/scripts/hooks/karo-guard.sh" "$M/scripts/hooks/"; cp -r "$ROOT/scripts/hooks/lib" "$M/scripts/hooks/"
cp "$ROOT/.settings/project/names.toml" "$M/.settings/project/"
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; : > "$M/.cargo/config.toml"; : > "$M/rust/gate/Cargo.toml"; : > "$M/rust/guard/Cargo.toml"; echo pin > "$M/scripts/container/sccache.pin"
echo g1 > "$M/rust/guard/src/lib.rs"; echo a > "$M/rust/gate/src/lib.rs"
git init -q -b main "$M" && git -C "$M" add -A && git -C "$M" commit -qm one && git -C "$M" branch develop
echo .worktrees/ >> "$M/.git/info/exclude"
ONE=$(git -C "$M" rev-parse HEAD)
L="$M/.worktrees/land"; git -C "$M" worktree add -q --detach "$L"
# develop moves past the batch in the gate's own code
echo b > "$M/rust/gate/src/lib.rs"; git -C "$M" commit -qam two; git -C "$M" branch -f develop; TWO=$(git -C "$M" rev-parse HEAD)

TOOLS="$TMP/tools"; mkdir -p "$TOOLS"; echo "$M" > "$TOOLS/on"
# kept <commit>: a kept build of it, each program saying whose it is
kept() {
  local d="$TOOLS/good.$1" b
  mkdir -p "$d"; echo "$1" > "$d/commit"; echo "$M" > "$d/clone"; : > "$d/compiled"
  for b in karo-gate karo-rust karo-guard; do printf '#!/usr/bin/env bash\necho "%s %s"\n' "$b" "${1:0:7}" > "$d/$b"; chmod +x "$d/$b"; done
  ln -sfn "good.$1" "$TOOLS/good"
}
kept "$ONE"; kept "$TWO"
# a compile of any kind leaves a line
printf '#!/usr/bin/env bash\necho "$*" >> "%s/calls"\nexit 1\n' "$TMP" > "$TMP/cargo"; chmod +x "$TMP/cargo"
export KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo" KARO_GATE_CARGO="$TMP/cargo" KARO_GUARD_CARGO="$TMP/cargo" KARO_GATE_TARGET="$TMP/target" KARO_GUARD_TARGET="$TMP/target"
took() { "$L/scripts/gates/gate-tools.sh" "$L" "$TMP/env" > "$TMP/out" 2> "$TMP/err"; }
# by <launcher and words>: what answers a check of the gate, the file read first as the recipe's lines read it
by() { ( . "$TMP/env"; cd "$L" && "$@" 2>/dev/null ); }

is "left to itself a check in validation's tree runs develop's newest build" "karo-gate ${TWO:0:7}" "$(cd "$L" && scripts/gates/karo-gate.sh stamp 2>/dev/null)"
took; is "the gate's tools are taken" 0 $?
is "... the kept build of the tree's own code, older than the newest" "export KARO_GATE_FRESH=$TOOLS/good.$ONE/karo-gate KARO_GATE_FRESH_ALL=1 KARO_GUARD_FRESH=$TOOLS/good.$ONE/karo-guard" "$(cat "$TMP/env")"
is "... which answers a check" "karo-gate ${ONE:0:7}" "$(by scripts/gates/karo-gate.sh stamp)"
is "... and a Rust check, by the karo-rust kept beside it" "karo-rust ${ONE:0:7}" "$(by scripts/gates/karo-gate.sh rust lint)"
is "... and a call of the guard" "karo-guard ${ONE:0:7}" "$(by scripts/hooks/karo-guard.sh deps --check)"
is "... and the suites' ask for the fresh one" "$TOOLS/good.$ONE/karo-gate" "$(by env KARO_GATE_PRINT_FRESH=1 scripts/gates/karo-gate.sh)"

# `make hooks-test` by itself (534 T37): what its recipe takes, the same build, and then the names its own asks get
alone() { rm -f "$TMP/env"; "$L/scripts/gates/gate-tools.sh" "$L" "$TMP/env" kept > "$TMP/out" 2> "$TMP/err"; }
alone; is "the hook suites run by themselves take the tools of the tree's own code" "0 $TOOLS/good.$ONE/karo-guard" "$? $(. "$TMP/env"; echo "$KARO_GUARD_FRESH")"
is "... which the guard's ask for the fresh one names" "$TOOLS/good.$ONE/karo-guard" "$(by env KARO_GUARD_PRINT_FRESH=1 scripts/hooks/karo-guard.sh)"
hooks=$(awk '/^hooks-test:/{p=1} p' "$ROOT/scripts/make/hooks-test.mk")
is "make hooks-test takes its tools before it asks anything of them" gate-tools.sh \
  "$(grep -vE '^[[:space:]]*: "' <<< "$hooks" | grep -oE 'gate-tools\.sh" |karo-gate\.sh" |KARO_GUARD_PRINT_FRESH' | head -n 1 | grep -o 'gate-tools\.sh')"

is "nothing was compiled" "" "$(cat "$TMP/calls" 2>/dev/null)"

# a fix-up's edit of the gate's code, in no build: develop's refresh builds the batch's commit, once, and the build judges that gate alone (534 T36)
echo fixed > "$L/rust/gate/src/lib.rs"; git -C "$L" commit -qam fix; FIX=$(git -C "$L" rev-parse HEAD)
B="$M/.worktrees/review"; git -C "$M" worktree add -q --detach "$B" "$FIX"
land=$L L=$B; took; rc=$? L=$land
is "another tree at the same code compiles nothing: develop's answers it" "0 $TOOLS/good.$TWO/karo-gate none" "$rc $(. "$TMP/env"; echo "$KARO_GATE_FRESH") $([ -e "$TMP/calls" ] && echo some || echo none)"
took; is "a batch whose tools do not build still has tools" 0 $?
is "... develop's" "$TOOLS/good.$TWO/karo-gate" "$(. "$TMP/env"; echo "$KARO_GATE_FRESH")"
is "... and says what that leaves undone" 1 "$(grep -c 'leave no stamp for the push' "$TMP/err")"
is "... and develop's own build is not said to have failed" none "$([ -e "$TOOLS/failed" ] && echo failed || echo none)"
cat > "$TMP/cargo" <<EOS
#!/usr/bin/env bash
echo "\$PWD" >> "$TMP/calls"; mkdir -p "\$CARGO_TARGET_DIR/tool"
for b in karo-gate karo-rust karo-guard; do printf '#!/usr/bin/env bash\necho "%s batch"\n' "\$b" > "\$CARGO_TARGET_DIR/tool/\$b"; chmod +x "\$CARGO_TARGET_DIR/tool/\$b"; done
EOS
rm -f "$TMP/calls"
# mark: whether a suites' run by the tools taken is marked as run on other code, for which `make hooks-test` writes no stamp
mark() {
  rm -f "$TMP/other"
  ( . "$TMP/env"; export KARO_SUITE_OTHER="$TMP/other"; cd "$L" && { KARO_GATE_PRINT_FRESH=1 scripts/gates/karo-gate.sh; KARO_GUARD_PRINT_FRESH=1 scripts/hooks/karo-guard.sh; } ) > /dev/null 2>&1
  [ -e "$TMP/other" ] && echo other || echo own
}
is "on develop's build the suites' run is marked as on other code" other "$(mark)"
took; is "the batch's tools are taken" 0 $?
is "... the build of its own commit" "export KARO_GATE_FRESH=$TOOLS/good.$FIX/karo-gate KARO_GATE_FRESH_ALL=1 KARO_GUARD_FRESH=$TOOLS/good.$FIX/karo-guard" "$(cat "$TMP/env")"
is "... compiled in the refresh's own folder" "$TOOLS/src" "$(cat "$TMP/calls")"
is "... which answers a check" "karo-gate batch" "$(by scripts/gates/karo-gate.sh stamp)"
is "... and the suites' run is marked no more, so its stamp is written" own "$(mark)"
is "every other call stays on develop's" "good.$TWO karo-gate ${TWO:0:7}" "$(readlink "$TOOLS/good") $(cd "$B" && scripts/gates/karo-gate.sh stamp 2>/dev/null)"
is "the build is marked, so no hook falls back to it" yes "$([ -e "$TOOLS/good.$FIX/batch" ] && echo yes)"
took; echo note > "$L/note"; git -C "$L" add note; git -C "$L" commit -qm note; took
is "a further run, and a commit that leaves the tools alone, build nothing more" "1 $TOOLS/good.$FIX/karo-gate" "$(wc -l < "$TMP/calls") $(. "$TMP/env"; echo "$KARO_GATE_FRESH")"
echo loose > "$L/rust/gate/src/lib.rs"; took
is "an edit no commit holds is not built" "1 $TOOLS/good.$TWO/karo-gate" "$(wc -l < "$TMP/calls") $(. "$TMP/env"; echo "$KARO_GATE_FRESH")"
git -C "$L" checkout -q -- rust; rm -f "$TMP/calls"

# a clone that keeps no tools: all three are made by the first line, and a later check makes none
git clone -q "$M" "$TMP/clone"
cat > "$TMP/cargo" <<EOS
#!/usr/bin/env bash
case "\$* " in *"build "*) ;; *) exit 0 ;; esac
for b in karo-gate karo-rust karo-guard; do case "\$* " in *"--bin \$b "* | *"-p \${b//-/_} "*)
  echo "\$b" >> "$TMP/calls"; mkdir -p "\$CARGO_TARGET_DIR/tool"
  printf '#!/usr/bin/env bash\necho "own %s"\n' "\$b" > "\$CARGO_TARGET_DIR/tool/\$b"; chmod +x "\$CARGO_TARGET_DIR/tool/\$b" ;; esac; done
EOS
unset KARO_TOOLS_DIR KARO_TOOLS_CARGO
L="$TMP/clone"
alone; is "the suites by themselves in a clone with no kept tools take none here and make none" "0 none " "$? $([ -e "$TMP/env" ] && echo some || echo none) $(cat "$TMP/calls" 2>/dev/null)"
took; is "a clone with no kept tools takes its own" 0 $?
is "... each of the three made once" "karo-gate karo-guard karo-rust" "$(sort "$TMP/calls" | xargs)"
is "... and a check of an area runs that karo-gate, making no program more" "own karo-gate 3" "$(by scripts/gates/karo-gate.sh preflight) $(wc -l < "$TMP/calls")"

printf '#!/usr/bin/env bash\nexit 101\n' > "$TMP/cargo"; rm -rf "$TMP/target" "$TMP/env"
took; is "a clone whose tools do not build has no gate" "1 none" "$? $([ -e "$TMP/env" ] && echo some || echo none)"

# the recipe: the taking is ahead of every other launcher call of `make done`, and each of its lines reads what was taken
recipe=$(awk '/^done: /{p=1; next} p && !/^\t/{exit} p' "$ROOT/scripts/make/gate.mk")
is "make done takes its tools before it asks anything of them" gate-tools.sh "$(grep -oE 'gate-tools\.sh|karo-gate\.sh|RUNSTATS' <<< "$recipe" | head -n 1)"
is "... and no line of it that starts a launcher goes without them" "" \
  "$(awk '!c {print} {c = /\\$/} ' <<< "$recipe" | grep 'karo-gate\.sh' | grep -vE 'GATE_TOOLS\)|gate-tools\.sh' | cut -c1-120)"
exit $FAILED
