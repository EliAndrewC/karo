#!/usr/bin/env bash
# test-placed-cargo.sh - the cargo that stands first on a session's PATH (scripts/gates/placed/cargo), `make scratch-build` (S3448), and the
# compiler wrapper of a cargo that never met it (scripts/gates/rustc-placed.sh, S3489). The account's home is a scratch one
# (`KARO_TOOLS_HOME`) whose cargo is a stand-in, so no machine place is held, and but for one toy crate no compiler runs; each
# signal goes to a process this suite started, by its own pid.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^MAKE|^MFLAGS$|^RUSTC'); do unset "$v"; done
H="$TMP/account"; MACHINE="$H/.cache/karo-build-slots"; mkdir -p "$H/.cargo/bin" "$TMP/copy" "$TMP/cgroup"
echo $((10 << 30)) > "$TMP/cgroup/memory.max"
export TMP MACHINE KARO_TOOLS_HOME="$H" KARO_MEM_CGROUP="$TMP/cgroup" KARO_BUILD_SLOT_POLL=0.05 KARO_TOOL_PHASE_GATE="$TMP/phase-gate"
cat > "$H/.cargo/bin/cargo" <<'EOS'
#!/usr/bin/env bash
held=no; for i in "$MACHINE"/token-[0-9]*; do [ -e "$i" ] && ! flock -n "$i" true && held=yes; done
echo "place=$held in=${PWD##*/} target=${CARGO_TARGET_DIR:-} words=$*" > "$TMP/ran"
[ "$1" != build ] || { sleep 60 & echo "$!" > "$TMP/rustc"; echo "$$" > "$TMP/cargo"; wait; }
exit 7
EOS
printf '#!/usr/bin/env bash\necho "$*" >> "$TMP/phases"\n' > "$TMP/phase-gate"
chmod +x "$H/.cargo/bin/cargo" "$TMP/phase-gate"
PLACED="$ROOT/scripts/gates/placed"

# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
printf 'cd "$TMP/copy" && RUSTC_WRAPPER= cargo +stable --config a=b test -p x\n' > "$TMP/script.sh"
PATH="$PLACED:$PATH" bash "$TMP/script.sh"; rc=$?
is "a script's cargo, by its name: on a machine's place, its words and its exit its own" \
  "7 place=yes in=copy target= words=+stable --config a=b test -p x" "$rc $(cat "$TMP/ran")"
is "...and its build's line written" 1 "$(grep -c -- '--root .*:7:placed-cargo' "$TMP/phases")"
(cd "$TMP/copy" && "$PLACED/cargo" check --release; cd "$TMP/copy" && CARGO_PROFILE_DEV_OPT_LEVEL=2 "$PLACED/cargo" check; "$PLACED/cargo" check --profile dev)
is "...an optimized build, by its words or its environment, is named so in its line" 2 "$(grep -c -- ':placed-cargo-optimized' "$TMP/phases")"
"$PLACED/cargo" metadata; rc=$?
is "a question of cargo's takes no place" "7 place=no" "$rc $(cut -d' ' -f1 "$TMP/ran")"
KARO_BUILD_SLOT_HELD=1 "$PLACED/cargo" check
is "a cargo under a build that has its place takes no second" "place=no" "$(cut -d' ' -f1 "$TMP/ran")"

# what was seen: the cargo stopped, its compilers at work with no parent
# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
gone() { # <pid>: waits till it has ended, 10 s at most
  local i; for ((i = 0; i < 200; i++)); do kill -0 "$1" 2>/dev/null || { echo gone; return; }; sleep 0.05; done; echo "still there"
}
for stop in "TERM cargo" "TERM placed" "KILL placed"; do
  rm -f "$TMP/cargo" "$TMP/rustc"
  "$PLACED/cargo" build & placed=$!
  for ((i = 0; i < 400; i++)); do [ -s "$TMP/cargo" ] && break; sleep 0.05; done
  pid=$placed; [ "${stop#* }" = placed ] || pid=$(cat "$TMP/cargo")
  kill "-${stop% *}" "$pid"; wait "$placed" 2>/dev/null; rc=$?
  is "${stop% *} to the ${stop#* } one: its compiler ends too" "$([ "${stop% *}" = KILL ] && echo 137 || echo 143) gone" "$rc $(gone "$(cat "$TMP/rustc")")"
done

# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
scratch() { make -s -C "$ROOT" scratch-build "$@" 2>&1; }
scratch DIR="$TMP/copy" CARGO="test -p x" TARGET="$TMP/t" > /dev/null
is "make scratch-build: in the copy, on a place, into the target named" "place=yes in=copy target=$TMP/t words=test -p x" "$(cat "$TMP/ran")"
is "...a folder of this tree is refused" 1 "$(scratch DIR="$ROOT/rust" CARGO=test | grep -c 'stands in this tree')"
is "...and a call with no words, or with no such folder" "1 1" "$(scratch DIR="$TMP/copy" | grep -c 'are required') $(scratch DIR="$TMP/none" CARGO=test | grep -c 'are required')"

# a copy of the tools is compiled by no cargo but the launchers': S3677's build of one, and each other way to it
# Asserts HOOK_AND_GUARD_BRANCH.guard_from_develop.
W="$TMP/whole/rust"; mkdir -p "$W/gate" "$W/toy" "$TMP/named"
printf '[workspace]\nmembers = ["gate"]\n[profile.tool]\ninherits = "release"\n' > "$W/Cargo.toml"
printf '[package]\nname = "karo_gate"\n' > "$W/gate/Cargo.toml"
printf '[package]\nname = "toy"\nedition = "2021"\n[dependencies]\nkaro_text = { path = "x" }\n' > "$TMP/named/Cargo.toml"
printf '[package]\nname = "toy"\n' > "$TMP/copy/Cargo.toml"
asked() { # <folder> <words>: refused or passed
  . "$ROOT/scripts/hooks/lib/tool-compile.sh"; local w; read -ra w <<< "$2"
  if tool_compile_why "$1" "${w[@]}"; then echo refused; else echo passed; fi
}
while IFS='|' read -r want at words; do is "$want: cargo $words, in ${at##*/}" "$want" "$(asked "$at" "$words")"; done <<EOF
refused|$W|build --profile tool -p karo_gate
refused|$TMP/copy|check --profile=tool
refused|$W|build -p karo_gate_rustc
refused|$W|+stable -q b --package=karo_guard@0.1.0
refused|$W|run -pkaro_gate_lane -- -p x
refused|$W|build
refused|$W/gate|build
refused|$W/gate|build --workspace
refused|$TMP/copy|build --manifest-path $W/Cargo.toml
refused|$W|test --release -p karo_gate_plan
refused|$W|test -qr -p karo_gate_plan
refused|$TMP/named|build --release
passed|$TMP/named|build
passed|$W|test -p karo_gate_plan
passed|$W|test --no-run -p karo_gate -p karo_guard
passed|$W|check
passed|$W|build -p toy
passed|$W|test -p x -- --release
passed|$TMP/copy|build --release
passed|$TMP/none|build
EOF
rm -f "$TMP/ran"; got=$(scratch DIR="$W" CARGO="build --profile tool -p karo_gate"); log="$H/.cache/l7r-tools/refused-compiles.log"
is "make scratch-build of one: refused, nothing run, what to do instead said, and kept in the log" "1 none 1 1" \
  "$(grep -c 'cargo: refused - this compiles the tools. own profile' <<< "$got") $(cat "$TMP/ran" 2>/dev/null || echo none) $(grep -c 'make kept-counts' <<< "$got") $(grep -c 'build --profile tool -p karo_gate$' "$log")"

# A line names the task its build began for (S3726): a tree of the pool's, its holder changed while cargo runs
# Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
P="$TMP/pooled"; mkdir -p "$P/scripts/gates/placed" "$P/scripts/hooks"; git init -q "$P"
cp "$PLACED/cargo" "$P/scripts/gates/placed/"; cp -r "$ROOT/scripts/hooks/lib" "$P/scripts/hooks/"
held() { printf '{"trees":[{"tree":"%s","feature":"standalone","tasks":["%s"],"since":"%s"}]}' "$P" "$1" "$2" > "$P/.git/builder-pool.json"; }
cp "$H/.cargo/bin/cargo" "$TMP/plain"
printf '#!/usr/bin/env bash\n[ -z "${NEXT:-}" ] || sed -i "s/S1/$NEXT/; s/T01/T02/" "$TMP/pooled/.git/builder-pool.json"\n' > "$H/.cargo/bin/cargo"
: > "$TMP/phases"; held S1 T01; (cd "$P" && NEXT=S2 "$P/scripts/gates/placed/cargo" check)
is "a build whose tree was handed on is filed to the task it began for" 1 "$(grep -c -- '--feature standalone --task S1 ' "$TMP/phases")"
: > "$TMP/phases"; held S1 T01; (cd "$P" && "$P/scripts/gates/placed/cargo" check)
is "...and one whose holder stands is left to the writer" "1 0" "$(grep -c -- ':placed-cargo' "$TMP/phases") $(grep -c -- '--task' "$TMP/phases")"
cp "$TMP/plain" "$H/.cargo/bin/cargo"

# a cargo that never met the placed one: a stand-in compiler run through the wrapper as cargo runs it, in the account's own places
# Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
mkdir -p "$TMP/b/debug/deps" "$TMP/b/debug/build/y-1"
cat > "$TMP/compiler" <<'EOS'
#!/usr/bin/env bash
held=no; for i in "$MACHINE"/token-*[0-9k]; do [ -e "$i" ] && ! flock -n "$i" true && held=yes; done
echo "place=$held flags=${CARGO_MAKEFLAGS:-} lane=${KARO_TOOL_BUILD_SLOT:-} words=$*" > "$TMP/compiled"
case $CARGO_CRATE_NAME in
  x) mkdir "$TMP/at-once" 2>/dev/null || echo two >> "$TMP/beside"; sleep 0.3; rmdir "$TMP/at-once" ;;
  long) echo "$$" > "$TMP/long"; exec sleep 60 ;;
esac
exit 3
EOS
chmod +x "$TMP/compiler"; WRAP="$ROOT/$(sed -n 's/^const WRAPPER.*"\(.*\)";$/\1/p' "$ROOT/rust/guard/shared/lane_facts/src/placed_cargo.rs")"
compiled() { "$WRAP" "$TMP/compiler" "$@"; rc=$?; echo "$rc $(cat "$TMP/compiled")"; }
free() { # whether every place is free
  local i; for i in "$MACHINE"/token-*[0-9k]; do flock -n "$i" true || { echo no; return; }; done; echo yes
}
is "a compile past the placed cargo: on a place, its words, its cargo's jobserver and its exit its own" \
  "3 place=yes flags=-j --jobserver-auth=8,9 lane= words=--crate-name y --out-dir $TMP/b/debug/deps" \
  "$(CARGO_CRATE_NAME=y CARGO_MAKEFLAGS='-j --jobserver-auth=8,9' compiled --crate-name y --out-dir "$TMP/b/debug/deps")"
is "...the place free once it has ended, and no fifo left" "yes 0" "$(free) $(find "$MACHINE" -name 'jobserver-*' | wc -l)"
is "...a question of cargo's takes none" "3 place=no flags= lane= words=-vV" "$(compiled -vV)"
is "...nor a compile under a build that has its place" "3 place=no" "$(KARO_BUILD_SLOT_HELD=1 CARGO_CRATE_NAME=y compiled | cut -d' ' -f1,2)"
is "...nor one on the pool's own jobserver" "3 place=no" \
  "$(CARGO_CRATE_NAME=y CARGO_MAKEFLAGS="--jobserver-auth=fifo:$MACHINE/jobserver-$$-1" compiled | cut -d' ' -f1,2)"
is "...but one on the jobserver of a maker that is gone, or of another pool, does" "3 place=yes 3 place=yes" \
  "$(CARGO_CRATE_NAME=y CARGO_MAKEFLAGS="--jobserver-auth=fifo:$MACHINE/jobserver-99999999-1" compiled | cut -d' ' -f1,2) $(
    CARGO_CRATE_NAME=y CARGO_MAKEFLAGS="--jobserver-auth=fifo:$TMP/elsewhere/jobserver-$$-1" compiled | cut -d' ' -f1,2)"
for d in deps deps build/y-1; do CARGO_CRATE_NAME=x "$WRAP" "$TMP/compiler" --out-dir "$TMP/b/debug/$d" & done; wait
is "one build's compiles go one at a time" none "$(cat "$TMP/beside" 2>/dev/null || echo none)"
# the compiler killed outright: its place is its open file's, so none stands held by nobody
CARGO_CRATE_NAME=long "$WRAP" "$TMP/compiler" --out-dir "$TMP/b/debug/deps" & placed=$!
for ((i = 0; i < 400; i++)); do [ -s "$TMP/long" ] && break; sleep 0.05; done
is "...a compile under way holds it" no "$(free)"
kill -KILL "$placed"; wait "$placed" 2>/dev/null
is "...and killed, lets it go" "$placed yes" "$(cat "$TMP/long") $(free)"
# while another compile of its build goes on it waits, and where its cargo is stopped meanwhile it compiles nothing
mkdir -p "$TMP/b2/deps"; exec {lock}< "$TMP/b2"; flock "$lock"; rm -f "$TMP/compiled"
bash -c 'CARGO_CRATE_NAME=y "$0" "$1" --out-dir "$2/b2/deps" & echo $! > "$2/waits"; wait' "$WRAP" "$TMP/compiler" "$TMP" {lock}<&- & cargo=$!
for ((i = 0; i < 400; i++)); do [ -s "$TMP/waits" ] && pgrep -P "$(cat "$TMP/waits")" -x flock > /dev/null && break; sleep 0.05; done
kill -KILL "$cargo"; wait "$cargo" 2>/dev/null; exec {lock}<&-
is "a compile whose cargo was stopped while it waited never starts" "gone none" "$(gone "$(cat "$TMP/waits")") $(cat "$TMP/compiled" 2>/dev/null || echo none)"
# the real cargo, called by its full path, asks the wrapper: nothing else here shows that it reads the variable
home=$(getent passwd "$UID" | cut -d: -f6)
mkdir -p "$TMP/toy/src"; printf '[package]\nname = "toy"\nversion = "0.1.0"\nedition = "2021"\n' > "$TMP/toy/Cargo.toml"; echo 'pub fn a() {}' > "$TMP/toy/src/lib.rs"
rm -f "$MACHINE/holds.jsonl"
(cd "$TMP/toy" && CARGO_BUILD_RUSTC_WRAPPER="$WRAP" CARGO_TARGET_DIR="$TMP/toy/t" "$home/.cargo/bin/cargo" build -q --offline); rc=$?
is "a real cargo by its full path: built, on one place" "0 1" "$rc $(grep -c '"ev":"Token"' "$MACHINE/holds.jsonl")"
# ...and refuses a program of the tools, whatever the cargo was called by
# Asserts HOOK_AND_GUARD_BRANCH.guard_from_develop.
sed -i 's/"toy"/"karo_gate"/' "$TMP/toy/Cargo.toml"
got=$(cd "$TMP/toy" && CARGO_BUILD_RUSTC_WRAPPER="$WRAP" CARGO_TARGET_DIR="$TMP/toy/t2" "$home/.cargo/bin/cargo" build -q --offline 2>&1); rc=$?
is "a real cargo by its full path, asked for a program of the tools: refused" "101 1" "$rc $(grep -c 'cargo: refused - this compiles karo_gate, a package' <<< "$got")"
exit "$FAILED"
