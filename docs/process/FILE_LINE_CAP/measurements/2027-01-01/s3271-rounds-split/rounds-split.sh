# rounds-split.sh [<date or time>]: what a look at S3271's split counts - files of check_rounds past 1,000 lines, its tests, commits on the new parts since then.
crate=rust/guard/shared/check_rounds/src
over=0
while read -r file; do
  [ "$(wc -l <"$file")" -gt 1000 ] && over=$((over + 1))
done < <(git ls-files -- "$crate")
echo "FILES PAST THE BAR $over"
echo "TESTS $(git ls-files -- "$crate" | xargs grep -hE '^ *#\[test\]' | wc -l)"
echo "COMMITS ON THE PARTS $(git log --oneline ${1:+--since="$1"} -- "$crate/checks/rounds/wave.rs" "$crate/checks/rounds/returned.rs" | wc -l)"
