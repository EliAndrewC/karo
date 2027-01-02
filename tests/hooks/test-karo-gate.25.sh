#!/usr/bin/env bash
# test-karo-gate.25.sh - the twenty-fifth shard of karo-gate.sh's suite: THE TOOL BUILDS' COMPILER PLACES LENT AND GIVEN BACK
# (scripts/hooks/lib/build-slot.sh, slot-pool.sh): idle tokens borrowed, who goes first, and a grown place returned. Split from shard 5,
# whose world it builds: a fake cargo on a scratch slot directory.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch TMP; trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
has() { # label needle haystack
  case $3 in *"$2"*) printf 'ok    %s\n' "$1" ;; *) printf 'FAIL  %s\n      wanted it to hold [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1 ;; esac
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset CARGO_BUILD_JOBS CARGO_MAKEFLAGS MAKEFLAGS KARO_BUILD_TOKENS KARO_BUILD_TOKENS_RESERVED KARO_BUILD_CRITICAL KARO_BUILD_JOBS KARO_BUILD_JOBS_SMALL KARO_BUILD_SLOT_HELD KARO_GATE_STALE_OK KARO_GATE_FRESH KARO_GUARD_FRESH KARO_TOOLS_DIR KARO_BUILD_SLOTS KARO_BUILD_SLOTS_SMALL KARO_BUILD_SLOT_CEILING

C="$TMP/tree"; mkdir -p "$C/scripts/gates" "$C/scripts/hooks/lib" "$C/rust/gate" "$C/rust/guard"
cp "$ROOT/scripts/gates/karo-gate.sh" "$C/scripts/gates/"
cp "$ROOT/scripts/hooks/karo-guard.sh" "$C/scripts/hooks/"
cp "$ROOT/scripts/hooks/lib/"*.sh "$C/scripts/hooks/lib/"
: > "$C/rust/Cargo.toml"; : > "$C/rust/Cargo.lock"; : > "$C/rust/gate/lib.rs"; : > "$C/rust/guard/lib.rs"
SLOTS="$TMP/slots"; mkdir -p "$SLOTS"
# shellcheck source=tests/hooks/karo-gate-fakes.sh
. "$HERE/karo-gate-fakes.sh"

# 22. NO PLACES, AND IDLE TOKENS LENT (494 T22; `slot/pool.rs`, `slot/policy.rs`): a tool build waits for no place, only for its first token;
#     it grows by the lane's and the critical path's tokens while nobody entitled to them waits; a short build's first goes before a
#     long one's; and `policy` beside the slots, holding `places`, brings back the four places
# Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
# lent [<tree>]: `slotted` at the settings' own counts, no room slot or lane's token held back
lent() { ( unset KARO_BUILD_SLOTS_ROOM KARO_BUILD_TOKENS_EXPRESS; slotted "$@" ); }
# asks first|grown|lent: one decision at the same settings
asks() { ( unset KARO_BUILD_SLOTS_ROOM KARO_BUILD_TOKENS_EXPRESS; token_of "$@" ); }
fresh; hold slot-0 slot-1 slot-2 slot-3
KARO_BUILD_SLOT_CEILING=0 lent
is "no places: a fifth wide build waits for none" "mark=1" "$(last "$CALLS" | cut -d' ' -f1)"
release; fresh; : > "$JOBSLOG"; hold token-5 token-6 token-7
PROBE_GROW=1 PROBE_TOKEN=2 lent
is "lent: with the common tokens held a build grows by the lane's" "grown=token-2:held" "$(jobs_of grown)"
# 499 T87: catches the fake cargo looking at a token by its lock while the broker chooses one, the flake of the case above
is "lent: a build that grows has looked at no token before" "" "$(jobs_of token-0)$(jobs_of token-2)"
# (every token past the critical path's held, as they are once the build that asks holds its own first)
release; hold token-2 token-3 token-4 token-5 token-6 token-7
# 511 T14: catches an ordinary build borrowing a token of the critical path's, a critical one kept off them, and a back-out's word unread
is "kept back: an ordinary build never grows by the critical path's" none "$(asks grown)"
is "kept back: at the word one it grows by the second" token-1 "$(KARO_BUILD_POLICY=one asks grown)"
is "kept back: at the word all by the first" token-0 "$(KARO_BUILD_POLICY=all asks grown)"
share token-want-critical
is "lent: none while a critical build waits for its first" none "$(KARO_BUILD_POLICY=all asks grown)"
release; hold token-0 token-2 token-3 token-4 token-5 token-6 token-7  # the first its own, as it holds it while it grows
# S1716: catches a critical build that grows onto the place the next one starts on
is "kept back: a critical build grows by neither, every other held" none "$(KARO_BUILD_CRITICAL=1 asks grown)"
release
# (that a build which waits so goes on once the mark is gone is a real build's below, "gate first: a long build")
freed() { kill "$wanting"; wait "$wanting" 2>/dev/null; }
share token-want-lane
is "short first: a long build takes no first token while a short one waits" none "$(asks first)"
freed
is "short first: and one once none does" token-4 "$(asks first)"
# A CRITICAL BUILD'S FIRST BEFORE A SHORT ONE'S (501 T37): catches a short build's first token taken while a critical build waits for its
# own, the common and the lane's tokens free (no memory figure, so no ninth)
share token-want-critical; rm -f "$SLOTS/mem-used"
is "critical first: a short build takes no first token while a critical one waits" none "$(KARO_TOOL_BUILD_SLOT=small asks first)"
freed
is "critical first: and one once none does" token-4 "$(KARO_TOOL_BUILD_SLOT=small asks first)"
# S2489: catches a look at the mark, which holds its file alone for an instant, read as a critical build that waits
release; hold token-want-critical
is "critical first: another call's look at the mark is no waiter" token-4 "$(KARO_TOOL_BUILD_SLOT=small asks first)"
release
# A CRITICAL BUILD GROWS FIRST (497 T91): short of a token it holds `token-want-more`, no other build growing meanwhile; the first one
# freed is its own. Catches develop's refresh left on its first token while builders' builds took each one freed
fresh; : > "$JOBSLOG"; hold token-1 token-2 token-3 token-4 token-5 token-6 token-7
( KARO_BUILD_CRITICAL=1 PROBE_GROW=1 PROBE_TOKEN=5 lent ) & critw=$!
more() { [ ! -e "$SLOTS/token-want-more" ] || flock -n "$SLOTS/token-want-more" true 2>/dev/null && echo free || echo held; }
for _ in {1..60}; do [ "$(more)" = held ] && break; nap 0.05; done
is "critical grows first: short of a token, it says so" held "$(more)"
kill "$HELD_token_5"; wait "$critw"
is "critical grows first: the token freed is its own" "grown=token-5:held" "$(jobs_of grown)"
is "critical grows first: and says so no more once it ended" free "$(more)"
release
share token-want-more
is "critical grows first: an ordinary build starts, and does not grow" "token-4 none" "$(asks first) $(asks grown)"
# A BUILDER'S GATE BUILD GOES FIRST (499 T57, a trial): a builder tree's karo-gate build waiting for its first token marks
# `token-want-gate`, which a long build's first gives way to; short of a further token it holds `token-want-gate-more`, which no other
# build but a critical one grows past; `off` in `gate-first` backs it out. Catches the builder's build sharing the pool evenly
B="$TMP/.worktrees/b1"; mkdir -p "$TMP/.worktrees"; rm -rf "$B"; cp -r "$C" "$B"
mark_of() { [ ! -e "$SLOTS/$1" ] || flock -n "$SLOTS/$1" true 2>/dev/null && echo free || echo held; }
release; fresh; : > "$JOBSLOG"; hold token-2 token-3 token-4 token-5 token-6 token-7
( lent "$B" ) & gatew=$!
for _ in {1..60}; do [ "$(mark_of token-want-gate)" = held ] && break; nap 0.05; done
is "gate first: a builder's gate build waiting for its first says so" held "$(mark_of token-want-gate)"
kill "$HELD_token_7"; wait "$gatew"
is "gate first: and says so no more once it ended" free "$(mark_of token-want-gate)"
release; fresh; : > "$JOBSLOG"; hold token-0 token-1 token-2 token-3 token-5 token-6 token-7
( PROBE_GROW=1 PROBE_TOKEN=5 lent "$B" ) & gatew=$!
for _ in {1..60}; do [ "$(mark_of token-want-gate-more)" = held ] && break; nap 0.05; done
is "gate first: short of a token, a builder's gate build says so" held "$(mark_of token-want-gate-more)"
kill "$HELD_token_5"; wait "$gatew"
is "gate first: the token freed is its own" "grown=token-5:held" "$(jobs_of grown)"
is "gate first: and it says so no more once it ended" free "$(mark_of token-want-gate-more)"
release; echo off > "$SLOTS/gate-first"; fresh; : > "$JOBSLOG"; hold token-0 token-1 token-2 token-3 token-5 token-6 token-7
( PROBE_GROW=1 PROBE_TOKEN=5 lent "$B" ) & gatew=$!
for _ in {1..400}; do [ -s "$CALLS" ] && break; nap 0.05; done; sleep 0.3  # its broker has looked: a tick is 0.025 s
# looked at till it is free: the build asks for others' marks by locking this one an instant, and one look can meet that; its own would stay
for _ in {1..20}; do [ "$(mark_of token-want-gate-more)" = free ] && break; nap 0.05; done
is "gate first, off: a builder's gate build marks nothing" free "$(mark_of token-want-gate-more)"
kill "$HELD_token_5"; wait "$gatew"; rm -f "$SLOTS/gate-first"
release
share token-want-gate-more
is "gate first: an ordinary build starts, and does not grow" "token-4 none" "$(asks first) $(asks grown)"
fresh; : > "$JOBSLOG"
PROBE_GROW=1 PROBE_TOKEN=5 lent "$B"
is "gate first: another builder's gate build grows" "grown=token-5:held" "$(jobs_of grown)"
release
share token-want-gate
fresh; rm -f "$TMP/long-ended"
( lent; echo done > "$TMP/long-ended" ) & longw=$!
seen_waiting
is "gate first: a long build takes no first token while a builder's gate build waits" "" "$(cat "$TMP/long-ended" 2>/dev/null)"
kill "$wanting"; wait "$longw"
is "gate first: and goes on once none does" done "$(cat "$TMP/long-ended" 2>/dev/null)"
release
# ONE IDLE PLACE IS LENT AS A FIRST (`slot/pool.rs`' `borrowed`): a long build that waits starts on token-1 once it stood idle for
# `lend-idle` seconds. Catches one lent with none left below it, near the memory line, past a critical build or at `off`, one that
# critical builds are kept waiting by, and one held on beside a common place that stands free
started() { local l t=; while read -r l; do [[ $l != *'"ev":"Token"'* ]] || { t=${l#*\"token\":\"}; t=${t%%\"*}; }; done 2>/dev/null < "$SLOTS/holds.jsonl"; echo "$t"; }
# lends <label> <wanted token> [VAR=value]...: the token a long build has started on - waited for up to 30 s where one is wanted, since a loaded
# machine takes over a second to start it, else until it is seen waiting - or none; then its places let go
lends() {
  local label=$1 wanted=$2; shift 2
  fresh; rm -f "$SLOTS/holds.jsonl"; hold token-2 token-3 token-4 token-5 token-6 token-7
  ( [ "$1" != env ] || shift; for v in "$@"; do export "${v?}"; done; lent ) & longw=$!
  if [ -n "$wanted" ]; then for _ in {1..600}; do [ -n "$(started)" ] && break; nap 0.05; done; else seen_waiting; fi
  is "one place lent: $label" "$wanted" "$(started)"
  kill "$HELD_token_7"; wait "$longw"
}
echo 0 > "$SLOTS/lend-idle"; echo $((1 << 30)) > "$SLOTS/mem-used"
lends "a long build that waits starts on the idle one" token-1 env; release
lends "none before it stood idle for the knob's time" "" env KARO_BUILD_LEND_IDLE=60; release
# (the rest asked of the decision, the idle one standing free as above but where a case says so)
is "one place lent: asked alone, the idle one" token-1 "$(asks lent)"
is "one place lent: none at the word off" none "$(KARO_BUILD_LEND_IDLE=off asks lent)"
# (and the word itself read: taken for no number it is 10 s, which the case above, looking for less, passes too)
is "one place lent: the word off is no number of seconds" "off 0" "$(. "$C/scripts/hooks/lib/build-slot.sh"; KARO_BUILD_LEND_IDLE=off _build_slot_lend_idle "$SLOTS" || printf 'off '; KARO_BUILD_LEND_IDLE=0 _build_slot_lend_idle "$SLOTS"; echo "$_BUILD_SLOT_LEND_IDLE")"
is "one place lent: a short build is lent none" none "$(KARO_TOOL_BUILD_SLOT=small KARO_BUILD_POLICY=eight asks lent)"
hold token-0; is "one place lent: none with the other held" none "$(asks lent)"; release
share token-want-more
is "one place lent: none while a critical build is short of one" none "$(asks lent)"; release
echo $((9 << 30)) > "$SLOTS/mem-used"
is "one place lent: none with memory near its line" none "$(asks lent)"
echo $((1 << 30)) > "$SLOTS/mem-used"
hold token-1 token-2 token-3 token-4 token-5 token-6 token-7
is "one place lent: a critical build starts at once on the other" token-0 "$(KARO_BUILD_CRITICAL=1 asks first)"
release
# (the broker alone, its launcher a sleep: the lent token open here as the launcher holds it, a common one free)
sleep 60 & parent=$!
mkfifo "$SLOTS/lend.fifo" "$SLOTS/lend.fifo.tick"
back=$( . "$C/scripts/hooks/lib/build-slot.sh"; exec {BUILD_SLOT_TOKEN}<> "$SLOTS/token-1"; flock "$BUILD_SLOT_TOKEN"
  _build_slot_broker "$SLOTS" "$SLOTS/lend.fifo" 4 8 "$parent" 2 4 "" lent < /dev/null > /dev/null 2>&1 & broker=$!
  for _ in {1..100}; do [ "$(mark_of token-1)" = free ] && break; nap 0.05; done
  echo "$(mark_of token-1) $(mark_of token-4)"; rm -f "$SLOTS/lend.fifo" "$SLOTS/lend.fifo.tick"; wait "$broker" )
is "one place lent: it comes back once a common one is free, kept in its stead" "free held" "$back"
# A GROWN PLACE GIVEN BACK (S2124, `slot/way.rs`): a broker that has grown, with a call waiting for its first, lays its mark; the compile that takes it
# waits, a common token comes free, and the next one cargo returns is that compile's. Catches a tool build that keeps all it grew by to its end
# (the lane's places held: the broker would grow by one of them again within 250 ms of the give-back, and the compile, as it should, go on at once)
# Asserts COMPILER_PLACES_SHARED.grown_place_given_back.
gives() {
  local broker wanting at=$SLOTS/way.fifo got
  mkfifo "$at" "$at.tick" "$at.go"; exec 8<> "$at"
  . "$C/scripts/hooks/lib/build-slot.sh"
  _build_slot_broker "$SLOTS" "$at" 4 6 "$parent" 2 4 < /dev/null > /dev/null 2>&1 & broker=$!
  read -r -n 2 -t 20 -u 8 got; echo "grown $got"
  share token-want
  for _ in {1..200}; do [ -e "$at.yield" ] && break; nap 0.05; done
  echo "common $(mark_of token-4) $(mark_of token-5)"; rm "$at.yield"
  for _ in {1..200}; do [ "$(mark_of token-5)" = free ] && break; nap 0.05; done
  echo "given $(mark_of token-4) $(mark_of token-5)"
  { read -r -t 0 < "$at.go" || echo waits; } 8<> "$at.go"
  printf + >&8; { read -r -t 20 -u 7 got && echo goes on; } 7<> "$at.go"
  kill "$wanting"; rm -f "$at" "$at.tick" "$at.go" "$at.yield"; wait "$broker"; rm -f "$at.lent"; exec 8>&-
}
hold token-2 token-3
is "a grown place: given back between two crates, its compile first at the next" "grown ++
common held held
given held free
waits
goes on" "$(gives 2>/dev/null)"
# S1716: the same with an ordinary build waiting, which keeps the lent one where it is until a critical build stands on the other;
# catches a borrower that keeps the last critical place beside a critical build
regains() { ( . "$C/scripts/hooks/lib/build-slot.sh"; _build_slot_regained "$SLOTS" 2 4 8 && echo "$_BUILD_SLOT_TOKEN_NAME" || echo none ); }
is "one place lent: no common one is taken past a waiter with place 0 free" none "$(regains)"
hold token-0
is "one place lent: one is, a critical build on place 0" token-4 "$(regains)"
share token-want-critical
is "one place lent: none past a critical build that waits for its first" none "$(regains)"; release; freed
rm -f "$SLOTS/lend-idle" "$SLOTS/mem-used" "$SLOTS/lend.fifo.lent"
release
# ANY TOOL BUILD OF A PRIORITIZED TREE GOES FIRST TOO (511 T22, `slot/first.rs`): develop's `karo-rust first` answers for the tree, by the
# tree alone. Catches a prioritized builder's tool build waiting behind the others
ASK="$TMP/ask"; mkdir -p "$ASK/good"
printf '#!/bin/sh\necho "$1 $KARO_GATE_TREE" >> "%s/asked"\n[ "$1" = first ]\n' "$ASK" > "$ASK/good/karo-rust"; chmod +x "$ASK/good/karo-rust"
goes_first() { ( . "$C/scripts/hooks/lib/build-slot.sh"; KARO_TOOLS_DIR=$ASK build_slot_critical_of "$1"; _build_slot_gate "$SLOTS" "$1" "$2" tool-build && echo first || echo no ); }
is "first: a prioritized tree's guard build goes first" first "$(goes_first "$C" karo-guard)"
is "first: it is asked of the tree" "first $C" "$(grep first "$ASK/asked")"
echo off > "$SLOTS/gate-first"
is "first: backed out with the gate build's" no "$(goes_first "$C" karo-guard)"; rm -f "$SLOTS/gate-first"
printf '#!/bin/sh\nexit 1\n' > "$ASK/good/karo-rust"
is "first: a tree of no prioritized task's guard build does not" no "$(goes_first "$C" karo-guard)"
release; fresh; hold token-4 token-5 token-6 token-7
# (ended once the line is said, not after a fixed 2 s: on a loaded machine the gate had not come to its first notice by then, main r807)
KARO_BUILD_SLOT_NOTICE=100000 timeout 30 env -u KARO_BUILD_TOKENS_EXPRESS "$C/scripts/gates/karo-gate.sh" x 2> "$TMP/tok-said" > /dev/null & tokw=$!
for _ in {1..600}; do grep -q "waiting on a compiler token" "$TMP/tok-said" 2>/dev/null && break; kill -0 "$tokw" 2>/dev/null || break; nap 0.05; done
kill "$tokw" 2>/dev/null; wait "$tokw" 2>/dev/null; out=$(cat "$TMP/tok-said")
has "tokens: a waiter's line says which tokens it means" "all 4 of the 8 that it may start on held (477 T707): tree (pid " "$out"
release; echo places > "$SLOTS/policy"; fresh; hold slot-0 slot-1 slot-2 slot-3
KARO_BUILD_SLOT_CEILING=0 lent
is "policy places: the four places held, none taken" "mark=" "$(last "$CALLS" | cut -d' ' -f1)"
release; rm -f "$SLOTS/policy"

exit $FAILED
