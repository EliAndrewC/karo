#!/usr/bin/env bash
# Minutes from a builder's first start to its hand-in, and to develop, for each standalone task since 2026-12-24 whose commits
# together changed 1-2 code lines; ends with the count and the medians.
cd "$(git rev-parse --show-toplevel)" || exit 1
lane="$(git rev-parse --git-common-dir)/karo-lane/lane.jsonl"
git log --since=2026-12-24 --no-merges --reverse --format='%H %aI %s' develop | grep -E '^[^ ]+ [^ ]+ S[0-9]{4}(:| )' |
while read -r h a s _; do
  n=$(git show --numstat --format= "$h" | awk '$3!~/(^specs\/|^docs\/|\.md$|tests\.rs$|_tests\.rs$|\/tests\/|refs\.json$|\.jsonl$|\.json$)/{x+=($1>$2?$1:$2)} END{print x+0}')
  echo "${s%:} $n $h $a"
done | awk '$2 == 0 { next } { n[$1] += $2; if (!($1 in h)) { h[$1] = $3; a[$1] = $4 } } END { for (s in n) if (n[s] >= 1 && n[s] <= 2) print s, n[s], h[s], a[s] }' | sort |
while read -r s n h a; do
  start=$(grep -F "\"task\":\"standalone $s\"" "$lane" | grep -F '"move":"run-dispatch"' | grep -o '"utc":"[^"]*"' | head -1 | cut -d'"' -f4)
  [ -n "$start" ] || continue
  moved=$(git log --first-parent --ancestry-path --reverse --format=%cI "$h..develop" | head -1)
  s0=$(date -d "$start" +%s) s1=$(date -d "$a" +%s)
  [ "$s1" -ge "$s0" ] || continue
  s2=$s1; [ -z "$moved" ] || s2=$(date -d "$moved" +%s)
  awk -v s="$s" -v n="$n" -v x=$((s1 - s0)) -v y=$((s2 - s0)) 'BEGIN { printf "%s lines=%s handin_min=%.1f develop_min=%.1f\n", s, n, x/60, y/60 }'
done | awk '{ print; split($3, x, "="); split($4, y, "="); p[NR] = x[2] + 0; q[NR] = y[2] + 0; if (x[2] + 0 <= 1) one++ }
  function med(v, c,   i, j, t) { for (i = 2; i <= c; i++) { t = v[i]; for (j = i - 1; j >= 1 && v[j] > t; j--) v[j+1] = v[j]; v[j+1] = t } return c % 2 ? v[(c+1)/2] : (v[c/2] + v[c/2+1]) / 2 }
  END { if (NR) printf "tasks=%d handin_median=%.1f develop_median=%.1f handin_min_to_max=%.1f..%.1f within_a_minute=%d\n", NR, med(p, NR), med(q, NR), p[1], p[NR], one + 0 }'
