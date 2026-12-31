#!/usr/bin/env bash
# counts the instructions, and times by turns, of status lines made by an old and a new program, each on its own frozen copy of the state
# usage: count.sh <scratch folder> <old program> <new program>. The clock stands still (faketime), or a slow count would outlive what is kept
K=$(git rev-parse --path-format=absolute --git-common-dir); K=${K%/.git}; P=$1; declare -A bin=([old]=$2 [new]=$3); at=$(date '+%F %T')
run() { FAKETIME_DONT_FAKE_MONOTONIC=1 LD_PRELOAD=/usr/lib/x86_64-linux-gnu/faketime/libfaketimeMT.so.1 FAKETIME="$at" "$@"; }
for s in old new; do
  r=$P/snap/$s
  [ -d "$r" ] || git clone -q --shared --no-checkout "$K" "$r" || exit 1
  find $K/.git -maxdepth 1 -type f ! -name index ! -name '*.lock' ! -name config ! -name HEAD -exec cp -p {} "$r/.git/" \;
  rm -rf "$r"/.git/{karo-lane,refs}; cp -a $K/.git/karo-lane $K/.git/refs $K/.git/packed-refs "$r/.git/"
  mkdir -p "$r/.git/karo-cache" "$P/$s.d"
  find $K/.git/karo-cache -maxdepth 1 -type f -size -20M ! -name queued-count ! -name 'segment-*' -exec cp -p {} "$r/.git/karo-cache/" \;
  rm -f "$r"/.git/karo-cache/{queued-count,segment-*}
  git -C "$r" switch -q -f --detach refs/remotes/origin/develop 2>/dev/null || git -C "$r" switch -q -f --detach HEAD
  cp "${bin[$s]}" "$P/$s.d/karo-gate-lane"
done
making() { (cd "$P/snap/$1" && TIMEFORMAT='%U %S %R' && time run "$P/$1.d/karo-gate-lane" lane segment >"$P/$1.line") 2>&1 | awk '{printf "%.2f %s", $1 + $2, $3}'; }
grow() { # <case>: what is written before the making
  for s in old new; do
    case $1 in
      priority) echo '{"utc":"2026-12-31T18:30:00Z","event":"priority","list":"standing","was":[]}' >>"$P/snap/$s/.git/builder-pool.log" ;;
      moved) echo '{"utc":"2026-12-31T18:30:01Z","event":"landed","batch":"none-such","landed":[]}' >>"$P/snap/$s/.git/karo-lane/lane.jsonl" ;;
    esac
  done
}
for s in old new; do making $s >/dev/null; done
for turn in 1 2 3 4 5 6; do for c in quiet moved; do
  grow $c
  for s in $([ $((turn % 2)) = 0 ] && echo old new || echo new old); do echo "time $c $s $(making $s) load $(cut -d' ' -f1 /proc/loadavg)"; done
done; done
cmp "$P/old.line" "$P/new.line" && cat "$P/new.line"
for c in quiet moved; do
  grow $c
  for s in old new; do
    (cd "$P/snap/$s" && run valgrind --tool=callgrind --callgrind-out-file="$P/cg.$s.$c" "$P/$s.d/karo-gate-lane" lane segment 2>"$P/$s.$c.vg" >"$P/$s.$c.line"
      echo "count $c $s $(sed -n 's/.*Collected : //p' "$P/$s.$c.vg")") &
  done; wait
  cmp "$P/old.$c.line" "$P/new.$c.line"
done
