#!/usr/bin/env bash
# Times again, three times in a row and alone, each test that new-tests.sh found at 10 ms to 1 s, as the check does, and prints for each
# limit how many of those under 100 ms in the first reading are at it by one time and by the least of three.
# least-of-three.sh <the scratch directory of new-tests.sh, its times.tsv in it>, from the top of a tree
set -u
root=$PWD; out=$1; : >"$out/three.tsv"
for c in $(awk -F'\t' '$2!~/e2e::/&&$4>=.01&&$4<1{print $1}' "$out/times.tsv" | sort -u); do
  n=$(sed -n 's/^name = "\(.*\)"/\1/p' "$root/$c/Cargo.toml" | head -1 | tr - _)
  names=$(awk -F'\t' -v c="$c" '$1==c&&$2!~/e2e::/&&$4>=.01&&$4<1{print $2}' "$out/times.tsv")
  first=$(head -1 <<<"$names")
  for exe in $(ls -t ~/.cache/l7r-cargo-target/{check,b?,lintall}/debug/deps/"$n"-* 2>/dev/null | grep -v '[.][a-z]*$' | head -14); do
    (cd "$root/$c" && timeout 10 "$exe" --list 2>/dev/null) | grep -qxF "$first: test" && break
  done
  t=$(mktemp -d "$out/tmp-XXXX")
  for i in 1 2 3; do
    (cd "$root/$c" && TMPDIR=$t RUSTC_BOOTSTRAP=1 CARGO=cargo CARGO_MANIFEST_DIR=$root/$c timeout 60 "$exe" -Z unstable-options --report-time --test-threads=1 --exact $names 2>/dev/null) |
      sed -n "s#^test \(.*\) \.\.\. ok <\(.*\)s>#$c\t\1\t$i\t\2#p" >>"$out/three.tsv"
  done
  rm -rf "$t"
done
awk -F'\t' 'NR==FNR{a[$1 FS $2]=$4;next}{k=$1 FS $2; n[k]++; if($3==1)one[k]=$4; if(!(k in l)||$4<l[k])l[k]=$4}
END{split("0.1 0.15 0.2 0.25 0.3 0.4 0.5 1",b," "); for(k in l)if(n[k]==3){if(a[k]<.1)fast++;else slow++}
print fast" tests under 100 ms at first, "slow" at it or over"; for(i=1;i<=8;i++){o=t=s=0; for(k in l)if(n[k]==3){if(a[k]<.1){o+=one[k]>=b[i];t+=l[k]>=b[i]}else s+=l[k]>=b[i]} print "limit "b[i]": of the fast "o" by one time, "t" by the least of three; of the slow "s}}' "$out/times.tsv" "$out/three.tsv"
