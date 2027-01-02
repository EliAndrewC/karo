# karo-gate-fakes.sh - sourced by test-karo-gate.5.sh and .25.sh: the fake cargo, the fake Phase writer and the helpers of their cases, under $TMP.
# the fake cargo: the mark it ran under and each slot file's state (`held` where a look cannot lock it), then the binaries
cat > "$TMP/cargo" <<'EOF'
#!/usr/bin/env bash
s=; for f in small-0 slot-0 slot-1; do flock -n "$SLOTS/$f" true 2>/dev/null && s+=" $f:free" || s+=" $f:held"; done
echo "mark=${KARO_BUILD_SLOT_HELD:-}$s" >> "$CALLS"
echo "cargo-jobs=${CARGO_BUILD_JOBS-unset}" >> "$JOBSLOG"
# each build directory whose turn is held as this cargo runs (519 T13)
for t in "$CARGO_TARGET_DIR"/*/.karo-turn; do [ -e "$t" ] && ! flock -n "$t" true && echo "$t" >> "$TURNS"; done
echo "cargo-flags=${CARGO_MAKEFLAGS-unset}" >> "$JOBSLOG"
# (none looked at under PROBE_GROW: a look holds the token while it lasts, so the broker, choosing at that instant, passed it over for the
# next and the case read `grown=token-0:free`, 499 T87)
[ -n "${PROBE_GROW:-}" ] || for i in 0 2; do flock -n "$SLOTS/token-$i" true 2>/dev/null && echo "token-$i=free" >> "$JOBSLOG" || echo "token-$i=held" >> "$JOBSLOG"; done
# PROBE_GROW: one more token read from the jobserver (the broker offers it), token-3 (PROBE_TOKEN) then held, and the byte given back
if [ -n "${PROBE_GROW:-}" ] && [[ ${CARGO_MAKEFLAGS:-} == *fifo:* ]] && exec 7<> "${CARGO_MAKEFLAGS##*fifo:}" && read -r -N 1 -t "${PROBE_WAIT:-5}" -u 7 b; then
  p=token-${PROBE_TOKEN:-3}; flock -n "$SLOTS/$p" true 2>/dev/null && echo "grown=$p:free" >> "$JOBSLOG" || echo "grown=$p:held" >> "$JOBSLOG"; printf %s "$b" >&7
fi
# PROBE_JSON: one artifact compiled, in cargo's JSON on stdout (499 T55)
[ -n "${PROBE_JSON:-}" ] && printf '%s\n' '{"reason":"compiler-artifact","target":{"kind":["lib"],"name":"karo_probe"},"fresh":false}'
# PROBE_LOG: cargo's log of why it compiles a crate among its own words on stderr, only where it is asked (S1750)
[ -n "${PROBE_LOG:-}" ] && [ -n "${CARGO_LOG:-}" ] && { at="  0.1s  INFO x{target=\"p\"}: $CARGO_LOG"; at="${at%=info}: "
  printf '%s\n' 'warning: before' "${at}fingerprint error for p" "$at    err: no \`x\`" '' 'Caused by:' '    No such file' 'warning: after' '    kept' >&2; }
# (a slot asked for alone, `slotted`, runs no tool after)
[ -z "${SLOT_ALONE:-}" ] || exit 0
mkdir -p "$CARGO_TARGET_DIR/tool"
for b in karo-gate karo-rust karo-guard; do
  printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\necho "tool-jobs=${CARGO_BUILD_JOBS-unset}" >> "$JOBSLOG"\necho "tool-flags=${CARGO_MAKEFLAGS-unset}" >> "$JOBSLOG"\ns=; for f in small-0 slot-0 slot-1; do flock -n "$SLOTS/$f" true 2>/dev/null && s+=" $f:free" || s+=" $f:held"; done\necho "ran$s"\n' > "$CARGO_TARGET_DIR/tool/$b"
done
chmod +x "$CARGO_TARGET_DIR/tool/"*
EOF
# the fake Phase writer: its arguments, a line a call, and the cargo JSON it was named copied to $PHASES.json; OLD_GATE set, it refuses
# `--cargo-json` as a gate binary built before it does
printf '#!/usr/bin/env bash\na=("$@"); for i in "${!a[@]}"; do [ "${a[$i]}" = --cargo-json ] || continue; [ -n "${OLD_GATE:-}" ] && exit 2; cat "${a[$((i + 1))]}" > "$PHASES.json"; done\necho "$*" >> "$PHASES"\n' > "$TMP/phase-gate"
chmod +x "$TMP/cargo" "$TMP/phase-gate"

export SLOTS TURNS="$TMP/turns" JOBSLOG="$TMP/jobs" CALLS="$TMP/calls" PHASES="$TMP/phases" KARO_BUILD_SLOT_DIR="$SLOTS" KARO_TOOL_PHASE_GATE="$TMP/phase-gate" \
  KARO_MEM_CGROUP="$TMP/cgroup" KARO_GATE_TARGET="$TMP/target" KARO_GATE_CARGO="$TMP/cargo" KARO_BUILD_SLOT_POLL=0.051 WAITS="$TMP/waits"
# a build that looks again for its slot or token says so in $WAITS: its pause alone is 0.051 s. So a case waits for that, and no fixed seconds
sleep() { [ "$1" != 0.051 ] || : > "$WAITS"; command sleep "$@"; }; export -f sleep
# nap <seconds>: a wait that starts no program. Opened once a run: a pipe opened anew for a second case ended each wait at once
[ -n "${NAP:-}" ] || exec {NAP}<> <(:)
nap() { read -r -t "$1" -u "$NAP" _; }
# seen_waiting: returns once a build has paused twice from now on, so it looked at least once in between; 20 s at most
seen_waiting() { local n; for n in 1 2; do rm -f "$WAITS"; for _ in {1..1000}; do [ -e "$WAITS" ] && break; nap 0.02; done; done; }
# every section but 18, 20 and 22 holds the two counted slots alone: no room slot past them
export KARO_BUILD_SLOTS_ROOM=0
# and every section but 21 the lane's own token off, so an ordinary build's first is token-2
export KARO_BUILD_TOKENS_EXPRESS=0
mkdir -p "$TMP/cgroup"; limit() { echo "$(($1 << 30))" > "$TMP/cgroup/memory.max"; }; limit 10
gate() { "$C/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/err"; }
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# slotted [<tree>]: THE SLOT AND TOKEN DECISIONS ALONE, by the launcher's own library and words (karo-gate.sh's `take_slot`, cargo, the drop, the
# Phase line), in this shell: a launch starts some 50 processes round them, and about 100 launches were two thirds of this suite's time
# (S3276). Sections 1, 2, 6, 7, 16, 17, 20, 21 and 23 show that the launcher itself asks them. GROW_ONCE: the broker's one decision, `_build_slot_grown`
# with the broker's own arguments, asked once and written as the fake cargo writes it, `none` for a no: no look waited for
# (the library read once, here, and its cargo looked up once: both are the same at each ask)
. "$C/scripts/hooks/lib/build-slot.sh"; build_slot_cargo "$TMP/cargo"
slotted() { (
  export SLOT_ALONE=1
  [ -z "${GROW_ONCE:-}" ] || _build_slot_broker() { _build_slot_grown "$1" "$3" "$4" "$6" "$7" "$8" && echo "grown=$_BUILD_SLOT_TOKEN_NAME:held" >> "$JOBSLOG" || echo grown=none >> "$JOBSLOG"; }
  BUILD_SLOT_TARGET=$TMP/target/tool build_slot_take "tree (pid $BASHPID): cargo build --profile tool" "" "${1:-$C}" karo-gate tool-build
  t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}"); CARGO_TARGET_DIR="$TMP/target" "$TMP/cargo"
  build_slot_drop; build_slot_phase "$TMP/phase-gate" "$C" "$t0" 0 karo-gate
) > /dev/null 2> "$TMP/err"; }
# slot_of: the file of the slot a build would take at one look, by the library's own take with the launcher's words (KARO_TOOL_BUILD_SLOT,
# KARO_BUILD_CRITICAL and the counts as a build reads them), signed and marked as a build's; let go again as this ends. `none` where the build
# would go on without one, `waits` where a live holder keeps it past the ceiling. No token is taken and no cargo runs (535 T36)
slot_of() { (
  _build_slot_join() { at=$f; }  # (the take's own name for the file it holds)
  sleep() { echo waits; exit; }
  KARO_BUILD_SLOT_CEILING=0 build_slot_take "tree (pid $BASHPID): cargo build --profile tool" "" "$C" karo-gate tool-build
  [ "$BUILD_SLOT_KIND" = none ] && echo none || echo "$at"
); }
# token_of first|grown|lent [gate]: one token decision alone, by the pool's own functions with the arguments `build_slot_take` and its broker give
# them: the token's name, let go again as this ends, or none. For a case that turns on what the decision is, not on a build that asks it
token_of() { (
  dir=$SLOTS critical=${KARO_BUILD_CRITICAL:-} asked=${2:-} _BUILD_SLOT_STOOD= _BUILD_SLOT_TICKET=
  _build_slot_counts
  case $1 in
    first) _build_slot_first "$dir" "$own" "$from" "$count" "$after" "$ninth" "$kind" ;;
    grown) _build_slot_grown "$dir" "$from" "$count" "$reserved" "$common" "$gate" ;;
    lent) [ -n "$spare" ] && _build_slot_borrowed "$dir" "$spare" "$kind" "$gate" ;;
  esac && echo "$_BUILD_SLOT_TOKEN_NAME" || echo none
); }
last() { tail -n 1 "$1" 2>/dev/null; }
# the last start mark of a holds.jsonl, its `Token` lines passed over (499 T30)
lasthold() { grep '"ev":"Hold"' "$1" 2>/dev/null | tail -n 1; }
fresh() { rm -rf "$TMP/target" "$CALLS" "$PHASES"; }
# hold <file>...: each slot file locked by a holder in the background until `release`; share <file>: a mark held as a waiting call holds it, by a shared lock
# (one program a holder: `flock` locks the file and becomes the sleep, so the pid killed is the one holding the lock; HELD_<file> names it, `wanting` the
# mark's. Each was a shell, a flock and a sleep, and its wait two programs a look)
hold() { local f pids=(); for f in "$@"; do flock -F "$SLOTS/$f" sleep 60 & pids+=($!); printf -v "HELD_${f//-/_}" %s $!; done; standing "${pids[@]}"; }
share() { flock -s -F "$SLOTS/$1" sleep 60 & wanting=$!; standing "$wanting"; }
# standing <pid>...: returns once each holder has its lock, told by its name, which is `sleep` from then on
standing() { local p c; for p in "$@"; do for _ in {1..1000}; do { read -r c < "/proc/$p/comm"; } 2>/dev/null && [ "$c" != sleep ] || break; nap 0.005; done; done; }
release() { kill $(jobs -p) 2>/dev/null; wait 2>/dev/null; unset ${!HELD_@}; }
# release_held: the same, and the other background calls of the case left running
release_held() { local v p; for p in $(jobs -rp); do for v in ${!HELD_@}; do [ "${!v}" != "$p" ] || kill "$p" 2>/dev/null; done; done; unset ${!HELD_@}; }
jobs_of() { grep "^$1=" "$JOBSLOG" | tail -n 1; }
