#!/usr/bin/env bash
# test-own-script.sh - the python3 and node that stand first on an agent's PATH (scripts/gates/placed/own-script, S3504): a script past its bound
# fails alone, what it starts of ours has none, and a session started by hand finds them too. The memory asked for is never touched.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
unset KARO_OWN_SCRIPT_MIB
PLACED="$ROOT/scripts/gates/placed"
mkdir -p "$TMP/bin" "$TMP/other/scripts/gates/placed"
# a stand-in for each program, and another tree's placed ones between, which are passed over
for n in python3 node; do
  printf '#!/usr/bin/env bash\necho "%s $(ulimit -S -d) $(ulimit -H -d) $*"; cat; exit 7\n' "$n" > "$TMP/bin/$n"; chmod +x "$TMP/bin/$n"
  ln -s "$PLACED/own-script" "$TMP/other/scripts/gates/placed/$n"
done
P="$PLACED:$TMP/other/scripts/gates/placed:$TMP/bin:/usr/bin:/bin"

# Catches a script with no bound, and one whose words, input or exit are not its own.
# Asserts MEMORY_BOUGHT_WITH_TIME.own_script_bounded.
hard=$(ulimit -H -d)
got=$(echo in | PATH=$P python3 - "a b"; echo "exit ${PIPESTATUS[1]}")
is "python3 is the machine's own, its data bounded, its words, input and exit its own" "python3 1048576 $hard - a b|in|exit 7" "$(tr '\n' '|' <<< "$got" | sed 's/|$//')"
is "node too" "node 1048576 $hard -e 1" "$(PATH=$P node -e 1 < /dev/null)"
is "a saved script that needs more has the bound it names" "python3 4194304 $hard x" "$(KARO_OWN_SCRIPT_MIB=4096 PATH=$P python3 x < /dev/null)"
mkdir "$TMP/few"; for c in bash env cat; do ln -s "$(type -P $c)" "$TMP/few/$c"; done
is "python is python3 where the machine has none" "python3 1048576 $hard x" "$(PATH="$PLACED:$TMP/bin:$TMP/few" python x < /dev/null)"
is "a machine without the program is told so" "127 node: none on this machine" \
  "$(said=$(PATH="$PLACED:$TMP/few" node 2>&1); echo "$? ${said%% but*}")"
is "the real python3 past the bound ends by itself" "1 MemoryError" "$(said=$(PATH="$PLACED:$PATH" python3 -I -c 'bytes(2 << 30)' 2>&1); echo "$? ${said##*$'\n'}")"

# Catches a compiler or a tool of ours that fails under the bound of the script that started it.
# Asserts MEMORY_BOUGHT_WITH_TIME.own_script_bounded.
mkdir -p "$TMP/account/.cargo/bin"
printf '#!/usr/bin/env bash\nulimit -S -d\n' | tee "$TMP/account/.cargo/bin/cargo" > "$TMP/compiler"; chmod +x "$TMP/account/.cargo/bin/cargo" "$TMP/compiler"
under() { (ulimit -S -d 1048576; "$@" 2>/dev/null); }
is "the placed cargo lifts it" "$hard" "$(KARO_TOOLS_HOME="$TMP/account" under "$PLACED/cargo" metadata)"
is "...and the compiler wrapper" "$hard" "$(under env -u CARGO_CRATE_NAME "$ROOT/scripts/gates/rustc-placed.sh" "$TMP/compiler")"
for f in scripts/gates/karo-gate.sh scripts/hooks/karo-guard.sh; do
  is "...and ${f##*/}, before it starts anything" "ulimit -S -d hard" "$(grep -A3 '^set -uo pipefail$' "$ROOT/$f" | grep '^ulimit')"
done

# Catches a session started by hand, and the helpers it starts, left with no bound.
# Asserts MEMORY_BOUGHT_WITH_TIME.own_script_bounded.
mkdir -p "$TMP/tree/scripts/hooks" "$TMP/tree/scripts/gates/placed"; : > "$TMP/env"
cp "$ROOT/scripts/hooks/karo-hook" "$TMP/tree/scripts/hooks/"; printf 'exit 0\n' > "$TMP/tree/scripts/hooks/karo-guard.sh"
for event in SessionStart PreToolUse; do
  CLAUDE_ENV_FILE="$TMP/env" CLONE_MAIN="$TMP/none" KARO_TOOLS_DIR="$TMP/none" sh "$TMP/tree/scripts/hooks/karo-hook" "$event" < /dev/null
done
for at in tree w; do mkdir -p "$TMP/$at/scripts/gates/placed"; ln -s "$PLACED/own-script" "$TMP/$at/scripts/gates/placed/python3"; done
is "its start puts the placed programs first, once" "$TMP/tree/scripts/gates/placed:/a:/b" "$(PATH=/a:/b; . "$TMP/env"; . "$TMP/env"; echo "$PATH")"
is "...but where the lane has" "$TMP/w/scripts/gates/placed:/a" "$(PATH=$TMP/w/scripts/gates/placed:/a; . "$TMP/env"; echo "$PATH")"
is "...and where the PATH names a folder that is not there" "$TMP/tree/scripts/gates/placed:/none/scripts/gates/placed:/a" \
  "$(PATH=/none/scripts/gates/placed:/a; . "$TMP/env"; echo "$PATH")"
exit "$FAILED"
