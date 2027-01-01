#!/usr/bin/env bash
# test-placed-cargo.sh - the cargo that stands first on a session's PATH (scripts/gates/placed/cargo) and `make scratch-build` (S3448). The
# account's home is a scratch one (`KARO_TOOLS_HOME`) whose cargo is a stand-in, so no compiler runs and no machine place is held; each
# signal goes to a process this suite started, by its own pid.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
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
exit "$FAILED"
