# The processor seconds of a launcher start that builds, and of one that builds and stores, set beside the real launcher start that the table's
# `launcher` rate was timed on (535 T45): by turns, 7 rounds, least and middle, and beside them a shell start (the table's `shell`, 0.0026 when timed), the yardstick. It runs 535 T42's two fixtures. Run from the tree.
set -u; R=$(git rev-parse --show-toplevel); F=$R/docs/process/HOOK_SUITES_RUN_BY_CHANGE/measurements/2027-01-01/535-t42-start-that-builds
T=$(mktemp -d); bash "$F/fixture.sh" "$R" "$T/b" > /dev/null 2>&1; bash "$F/fixture-store.sh" "$R" "$T/s" > /dev/null 2>&1
export TIMEFORMAT='%U %S'; CALL='{"tool_name":"Bash","tool_input":{"command":"ls"}}'
kept() { for i in 1 2 3 4 5; do bash "$T/b/none"; done; }
builds() { for i in 1 2 3 4 5; do bash "$T/b/builds"; done; }
stores() { for i in 1 2 3 4 5; do bash "$T/s/go"; done; }
real() { for i in 1 2 3 4 5; do "$R/tests/hooks/discard-hooks.sh" pretool <<< "$CALL"; done; }
shell() { for i in $(seq 50); do bash -c :; done; }
for k in $(seq 7); do for f in shell real kept builds stores; do
  n=5; [ $f != shell ] || n=50; { time "$f" > "$T/$f.out" 2>&1 < /dev/null; } 2>&1 | awk -v n="$f" -v c=$n '{ printf "%s %.4f\n", n, ($1 + $2) / c }'
done; done > "$T/all"
echo "$(date -u +%FT%TZ) load $(cut -d' ' -f1-3 /proc/loadavg) on $(nproc) cores"
sort -k1,1 -k2,2n "$T/all" | awk '$1 != n { n = $1; i = 0 } { i++ } i == 1 { a = $2 } i == 4 { printf "%s\tleast %s\tmiddle %s\n", n, a, $2 }'
for f in builds stores; do echo "--- $f said:"; tail -n 3 "$T/$f.out"; done
echo "--- stored builds and calls:"; ls "$T/s" "$T/s"/t-a 2>/dev/null | head -30; wc -l "$T/b/calls" "$T/s/calls" 2>/dev/null
/usr/bin/rm -rf "$T"
