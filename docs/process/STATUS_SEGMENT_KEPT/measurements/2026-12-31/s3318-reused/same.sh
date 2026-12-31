#!/usr/bin/env bash
# compares the line of the old program with a reused and a freshly made line of the new one, on one frozen state as it is made to move
P=$1; R=$P/snap/same; cd "$R" || exit 1; g=.git
run() { FAKETIME_DONT_FAKE_MONOTONIC=1 LD_PRELOAD=/usr/lib/x86_64-linux-gnu/faketime/libfaketimeMT.so.1 FAKETIME="$at" "$@"; }
at=$(date -d @1798743207 '+%F %T')
both() {
  run "$P/new.d/karo-gate-lane" lane segment >"$P/s.kept"
  mv $g/karo-cache/segment-* "$P/kept/"; rm -f $g/karo-cache/queued-count; run "$P/old.d/karo-gate-lane" lane segment >"$P/s.old"
  rm -f $g/karo-cache/queued-count; run "$P/new.d/karo-gate-lane" lane segment >"$P/s.new"
  mv "$P"/kept/segment-* $g/karo-cache/
  cmp -s "$P/s.old" "$P/s.kept" && cmp -s "$P/s.old" "$P/s.new" && r=same || r=DIFFER
  echo "$1: $r"; [ $r = same ] || cat "$P"/s.{old,kept,new}
}
mkdir -p "$P/kept"
both start; both again
s=$(git -C "$R" rev-parse refs/heads/staging); d=$(git -C "$R" rev-parse refs/heads/develop)
git -C "$R" update-ref refs/heads/develop "$s"; both "develop at staging"; git -C "$R" update-ref refs/heads/develop "$d"; both "and back"
cp -p $g/builder-pool.log "$P/pl"; grep '"done"' $g/builder-pool.log | tail -1 | sed 's/standalone S[0-9]*/standalone S1/' >>$g/builder-pool.log; both "a hand-in more"; cat "$P/pl" >$g/builder-pool.log; both "and gone"
echo '{"utc":"2026-12-31T18:50:00Z","event":"owed","repair":"r804","moved":false}' >>$g/karo-lane/lane.jsonl; both "the repair given back"
cat "$P/s.kept"
