# karo-gate-fakes.sh - sourced by test-karo-gate.5.sh: the fake cargo and the fake Phase writer it builds beside, written under its $TMP.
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
