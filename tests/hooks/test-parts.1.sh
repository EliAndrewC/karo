#!/usr/bin/env bash
# test-parts.1.sh - the first shard of parts.sh's suite (feature 451 T20 split it, plan D17), with expected-suites.sh: run_parts leaves nothing in the temp
# directory, on a normal end and on a TERM of a suite run alone, and
# keeps the suite's own EXIT trap (feature 449 T101; the GM 2026-11-11, relayed: "remove it on exit, including failure and interrupt").
# Before T101 a TERM left run_parts' work directory behind; a second `trap ... EXIT` replacing the suite's own was the leak two other
# suites had, so the suite's trap is checked to still run.
set -u
unset KARO_SUITE_CASES   # the runner's, for a suite's own parts: those that the cases here run are none (S3366)
# GUARD_EDIT_OK: feature 451 T21 - the fixture suites below must split into two parts to make the work directory these checks read;
# the runner's PARTS_MAX (CPU_COUNT / HOOKS_JOBS) is 1 at HOOKS_JOBS 12 or more on 22 cores, or at 8 on an 8-core host, and turned
# run_parts serial: "the run made its work directory" and the TERM checks failed at every such run, measured 2026-11-20
# (make hooks-test HOOKS_ALL=1 HOOKS_JOBS=12 and 16, four runs each)
unset PARTS_MAX
P="$(cd "$(dirname "$0")" && pwd)/parts.sh"
pass=0 fail=0
check() { if eval "$2"; then pass=$((pass + 1)); echo "ok    $1"; else fail=$((fail + 1)); echo "FAIL: $1"; fi; }
. "$(dirname "${BASH_SOURCE[0]}")/scratch.sh"  # its folders, and the repository read-only to it (S3724)
scratch D
trap 'pkill -P $$ 2>/dev/null; rm -rf "$D"' EXIT

# suite <file> <case body>: a suite of two cases dealt into two parts, its own EXIT trap writing $D/own-<file>
suite() {
  printf '%s\n' \
    "source '$P'" \
    "trap 'echo ran > $D/own-$1' EXIT" \
    "case_a() { $2; }" \
    "case_b() { $2; }" \
    "CASES=(case_a case_b); declare -A WEIGHT=()" \
    "run_parts 2" > "$D/$1.sh"
}

# a normal end: nothing left, the suite's trap ran
mkdir "$D/t1"; suite done "true"
TMPDIR="$D/t1" bash "$D/done.sh" > /dev/null 2>&1
check "a normal end leaves nothing" '[ -z "$(ls -A "$D/t1")" ]'
check "the suite's own EXIT trap still runs" '[ -f "$D/own-done" ]'

# a TERM mid-run: the work directory goes, the suite ends 143, its own trap runs
mkdir "$D/t2"; suite term "sleep 5"
TMPDIR="$D/t2" bash "$D/term.sh" > /dev/null 2>&1 &
pid=$!
for _ in $(seq 100); do [ -n "$(ls -A "$D/t2")" ] && break; timeout 0.05 tail -f /dev/null; done
check "the run made its work directory" '[ -n "$(ls -A "$D/t2")" ]'
kill -TERM "$pid"; wait "$pid"; code=$?
check "a TERM ends the suite with 143 ($code)" '[ "$code" = 143 ]'
left=$(cd "$D/t2" && find . -mindepth 1 | sort | head -20 | tr '\n' ' ')
check "a TERM leaves nothing (left: ${left:-nothing})" '[ -z "$(ls -A "$D/t2")" ]'
check "the suite's own EXIT trap runs on a TERM" '[ -f "$D/own-term" ]'

# WHAT A SUITE SHOULD TAKE (expected-suites.sh, 535 T21): its sum by the table of rates, and its bar. Catches a sum that leaves out a kind, the
# parts or what is set up once, a bar that one of its two halves does not hold, and a line no rate reads taken as nothing.
# Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
E="$(dirname "$P")/expected-suites.sh"; X="$D/x"; mkdir -p "$X/greens"; export KARO_EXPECTED_DIR="$X" KARO_EXPECTED_GREENS="$X/greens"
printf 'git\t0.01\ta git call\tt\nmake\t0.5\ta run\tt\nbar-times\t3\tx\tt\nbar-over\t1\tx\tt\n' > "$X/expected-rates.tsv"
# no-poll-hooks runs in 6 parts, the others in one
printf '%s\t%s\t%s\t%s\tasked\n' no-poll-hooks 60 'git 10' 'make 1' discard-hooks 10 'git 2, make 0.1' - discard-hooks 1 - 'git 30' gate-hooks 1 'git 1' - > "$X/expected-suites.tsv"
check "a suite's sum: cases by rates, divided by its parts, and the once" '[ "$("$E" sums | tr "\n" " ")" = "no-poll-hooks 1.50 discard-hooks 1.00 gate-hooks 0.01 " ]'
check "each way a suite deals its parts is read" '[ "$(printf "%s\t100\tgit 1\t-\tasked\n" sync-with-main batching-hooks review-gate > "$X/p"; mkdir "$X/2"; cp "$X/expected-rates.tsv" "$X/2"; mv "$X/p" "$X/2/expected-suites.tsv"; KARO_EXPECTED_DIR="$X/2" "$E" sums | tr "\n" " ")" = "sync-with-main 0.12 batching-hooks 0.25 review-gate 0.25 " ]'
check "one more case adds its kind and nothing else" '[ "$(sed -i "s/^gate-hooks\t1/gate-hooks\t2/" "$X/expected-suites.tsv"; "$E" sums gate-hooks)" = "gate-hooks 0.02" ]'
# the least of the green runs counts; 3.1 s is past 3 times 1.00, and 0.9 s is 45 times 0.02 and not a second above it
printf '9\n3.1\n' > "$X/greens/discard-hooks.sh.green"; echo 0.9 > "$X/greens/gate-hooks.sh.green"; echo 9 > "$X/greens/no-poll-hooks.sh.green"; echo "no-poll-hooks 4.5 standing" > "$X/slow-suites.txt"; echo 2 > "$X/greens/parts.sh.1.green"
said=$("$E" table discard-hooks gate-hooks no-poll-hooks parts.1 | cut -f1,5 | tr '\t\n' ' ,')
check "past its bar by both halves alone ($said)" '[ "$said" = "discard-hooks past,gate-hooks within,no-poll-hooks within,parts.1 no expected time,past their bar: 1 of 3," ]'
cp "$X/expected-suites.tsv" "$X/kept"; printf 'gate-hooks\t1\tjq 2\t-\tasked\n' >> "$X/expected-suites.tsv"
check "a kind with no rate stops the sum and is named" '! said=$("$E" sums 2>&1) && case $said in *"needs [jq 2]"*) ;; *) false ;; esac'
# THE ASKING: two agents, here one stand-in for claude. Catches a sentence with a time in it, or a suite short of a group, written down.
cp "$X/kept" "$X/expected-suites.tsv"
cat > "$X/claude" <<'C'
#!/bin/sh
in=$(cat); echo "$3 $in" >> "$KARO_EXPECTED_DIR/asked"
case "$3 $in" in
  step-sentence*'asked before'*) echo '`gate-hooks` | 3 | a question, asked after a while' ;;
  step-sentence*) printf '%s\n' 'gate-hooks | 3 | a question, asked after 20 s' 'discard-hooks | 4 | a file' 'discard-hooks | 1 | a wait' ;;
  *) printf '%s\n' '`gate-hooks#1` | git 2 | make 1' 'discard-hooks#1 | git 1 | -' 'discard-hooks#2 | UNCLEAR | which wait' ;;
esac
C
chmod +x "$X/claude"
said=$(KARO_LANE_CLAUDE="$X/claude" KARO_EXPECTED_WORK="$X/work" "$E" ask gate-hooks discard-hooks 2>&1)
check "a suite asked anew has its new line alone" '[ "$(grep ^gate-hooks "$X/expected-suites.tsv")" = "$(printf "gate-hooks\t3\tgit 2\tmake 1\ta question, asked after a while")" ]'
check "a suite short of a group keeps the lines it had, and is named" '[ "$(grep -c ^discard-hooks "$X/expected-suites.tsv")" = 2 ] && case $said in *"no needs that hold for discard-hooks#2"*) ;; *) false ;; esac'
second=$(sed -n "/^step-estimate/,\$p" "$X/asked")
check "the second agent is shown no time, no rate and no file" '[ -n "$second" ] && ! grep -qE "20 s|0[.]5|test-gate" <<< "$second"'

echo "parts.1: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
