#!/usr/bin/env bash
# compares the lines the old and the new program make of the lane's log cut at earlier points, with validation held and with no hold
# the head, up to the first ` · `, is left out: it is read from the machine's own processes, which come and go between the two
# usage: same.sh <the scratch folder of count.sh, run to its end> held|free <lines of the log kept>...
P=$1 state=$2; shift 2; R=$P/snap/same; [ -d "$R" ] || cp -a "$P/snap/new" "$R"; cd "$R" || exit 1
g=.git; log=$g/karo-lane/lane.jsonl; at=$(date '+%F %T')
run() { FAKETIME_DONT_FAKE_MONOTONIC=1 LD_PRELOAD=/usr/lib/x86_64-linux-gnu/faketime/libfaketimeMT.so.1 FAKETIME="$at" "$@"; }
[ -e "$P/whole.jsonl" ] || cp "$log" "$P/whole.jsonl"
cp "$P/snap/new/.git/karo-lane/hold.json" $g/karo-lane/hold.json; [ "$state" = held ] || rm -f $g/karo-lane/hold.json
for kept; do
  head -n "$kept" "$P/whole.jsonl" >"$log"
  for s in old new; do rm -f $g/karo-cache/{queued-count,segment-*}; run "$P/$s.d/karo-gate-lane" lane segment | sed 's/^[^·]*· //' >"$P/s.$s"; done
  cmp -s "$P/s.old" "$P/s.new" && r=same || r=DIFFER
  echo "validation $state, $kept lines: $r"; cat "$P/s.old"; [ $r = same ] || cat "$P/s.new"
done
