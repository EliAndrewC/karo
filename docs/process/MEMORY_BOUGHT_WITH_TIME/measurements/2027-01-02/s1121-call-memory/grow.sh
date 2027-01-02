#!/bin/bash
# how fast one command's memory grows: rss every 0.1 s, until it ends or 1.6 GB or 20 s
"$@" >/dev/null 2>&1 & p=$!; t0=$(date +%s%N); max=0
while r=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); [ -n "$r" ]; do
 ms=$(( ($(date +%s%N)-t0)/1000000 )); [ $r -gt $max ] && max=$r
 for b in 256000 512000 1024000; do [ $r -ge $b ] && [ -z "${seen[$b]}" ] && { seen[$b]=1; echo "  $((b/1000)) MB at $ms ms"; }; done
 { [ $r -gt 1600000 ] || [ $ms -gt 20000 ]; } && { kill -9 $p; echo "  stopped at $ms ms"; break; }; sleep 0.1; done
echo "  peak $((max/1000)) MB, $(( ($(date +%s%N)-t0)/1000000 )) ms"
