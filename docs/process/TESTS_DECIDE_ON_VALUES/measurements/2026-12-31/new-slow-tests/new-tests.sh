#!/usr/bin/env bash
# Times the tests that develop gained since a day, one at a time, from test programs already built in the trees' caches, and prints the
# share past each bar. Run it from the top of a tree: new-tests.sh <YYYY-MM-DD> <an empty scratch directory>
set -u
root=$PWD; day=$1; out=$2
base=$(git rev-list -1 --before="$day" develop)
git diff -U0 "$base" develop -- '*.rs' | awk '/^\+\+\+ /{f=substr($2,3)} /^-.*#\[test\]/{d=1;next} /^\+.*#\[test\]/{a=1;next} /^\+.*fn /&&a{match($0,/fn [a-z0-9_]+/);print "A\t"f"\t"substr($0,RSTART+3,RLENGTH-3);a=0} /^-.*fn /&&d{match($0,/fn [a-z0-9_]+/);print "D\t"f"\t"substr($0,RSTART+3,RLENGTH-3);d=0}' >"$out/new.tsv"
# a name that the same span removes somewhere is a test moved
awk -F'\t' 'NR==FNR{if($1=="D")d[$3]=1;next} $1=="A"&&!($3 in d){f=$2;sub(/\/(src|tests)\/.*/,"",f);print f"\t"$3}' "$out/new.tsv" "$out/new.tsv" | sort -u >"$out/want.tsv"
: >"$out/times.tsv"
for c in $(cut -f1 "$out/want.tsv" | sort -u); do
  [ -f $root/$c/Cargo.toml ] || continue
  n=$(sed -n 's/^name = "\(.*\)"/\1/p' $root/$c/Cargo.toml | head -1 | tr - _)
  exe=$(ls -t ~/.cache/l7r-cargo-target/{check,b?,lintall}/debug/deps/$n-* 2>/dev/null | grep -v "[.][a-z]*$" | head -14 | while read e; do cd $root/$c; k=$(timeout 10 $e --list 2>/dev/null | grep -c ': test$'); [ "$k" -gt 0 ] && echo "$k $e"; done | sort -rn | head -1 | cut -d' ' -f2)
  [ -n "$exe" ] || { echo "none $c" >&2; continue; }
  cd $root/$c; t=$(mktemp -d "$out/tmp-XXXX")
  names=$($exe --list 2>/dev/null | sed -n 's/: test$//p' | awk -F'\t' -v c=$c 'NR==FNR{if($1==c)w[$2]=1;next}{n=split($0,p,"::"); if(p[n] in w)print}' "$out/want.tsv" -)
  [ -n "$names" ] && TMPDIR=$t RUSTC_BOOTSTRAP=1 CARGO=cargo CARGO_MANIFEST_DIR=$root/$c timeout 60 $exe -Z unstable-options --report-time --test-threads=1 --exact $names 2>/dev/null | sed -n "s#^test \(.*\) \.\.\. \(ok\|FAILED\).*<\(.*\)s>#$c\t\1\t\2\t\3#p" >>"$out/times.tsv"
  rm -rf $t
done
awk -F'\t' '{e=($2~/e2e::/)} {k[e]++;s[e]+=$4} $4>=.01{m[e]++} $4>=.1{h[e]++;hs[e]+=$4} END{for(i=0;i<2;i++)printf "%s: %d tests, %.1f s; 10 ms or more %d; 100 ms or more %d, %.1f s\n",i?"in e2e modules":"outside them",k[i],s[i],m[i],h[i],hs[i]}' "$out/times.tsv"
