#!/bin/bash
# judge.sh <case> <pattern of the old paths and names>: one ended case's last words, the files one side alone touched, and the old names it left
d=/ext/builds/scratch/standalone-s2868-trial/s2868-$1; cd "$d" || exit 1
grep -q "^$1 " /tmp/standalone-s2868-run/done.txt || { echo "$1 has not ended"; exit 1; }
jq -r '.result,.total_cost_usd,.duration_ms/60000' /tmp/standalone-s2868-run/$1-words.json
git add -AN . ; git diff --name-status -M40 HEAD -- . ':!specs' > /tmp/standalone-s2868-got-$1.txt
f() { awk -F'\t' '{for(i=2;i<=NF;i++)print $i}' "$1" | sort -u; }
echo "== landed only"; comm -23 <(f /tmp/standalone-s2868-landed-$1.txt) <(f /tmp/standalone-s2868-got-$1.txt)
echo "== sonnet only"; comm -13 <(f /tmp/standalone-s2868-landed-$1.txt) <(f /tmp/standalone-s2868-got-$1.txt) | grep -v refs.json
echo "== old names left"; git grep -nE "$2" -- . ':!specs' ':!docs/process/*/measurements/*-*' ':!docs/records' ':!*refs.json' | cut -c1-190 | head -25
