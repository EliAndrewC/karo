#!/bin/bash
# what each live Bash call's process tree holds (PSS, MB), a row a call each 10 s: watch.sh <samples> <out>; the compilers of the shared places
# and agents (claude) stand in columns of their own, and a row past 700 MB names its programs
slots=$HOME/.cache/karo-build-slots
for i in $(seq "$1"); do t=$(date -u +%H:%M:%S)
 ps axo pid=,ppid=,comm= | while read -r p pp c _; do
  a=$(tr '\0' ' ' 2>/dev/null < "/proc/$p/cmdline") || continue; k=n; s=own
  case $a in *bash\ -c*/.claude/shell-snapshots/*) k=C ;; claude\ *|*/claude\ *) s=agent ;; esac
  [ "$c" = rustc ] && tr '\0' '\n' 2>/dev/null < "/proc/$p/environ" | grep -q "fifo:$slots/" && s=pool
  m=$(awk '/^Pss:/{print $2}' "/proc/$p/smaps_rollup" 2>/dev/null); echo "$p $pp ${m:-0} $c $k $s"; done 2>/dev/null | awk -v t=$t '{pp[$1]=$2;r[$1]=$3;c[$1]=$4;k[$1]=$5;s[$1]=$6}
  END{for(p in r){q=p;n=0;l=s[p];while(q>1&&k[q]!="C"&&n++<60){q=pp[q];if(s[q]=="pool")l="pool"} if(k[q]!="C")continue; m[q,l]+=r[p];all[q]=1; if(r[p]>50000)w[q]=w[q]","c[p]"="int(r[p]/1000)}
  for(q in all){printf "%s %d own %d pool %d agent %d%s\n",t,q,m[q,"own"]/1000,m[q,"pool"]/1000,m[q,"agent"]/1000,(m[q,"own"]>700000?" "w[q]:"")}}' >> "$2"
 sleep 10
done
