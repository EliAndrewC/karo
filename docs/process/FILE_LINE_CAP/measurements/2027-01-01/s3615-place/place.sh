# place.sh [<date or time>]: what a look at S3615 counts - bugs filed for a long file since then, source files past the bar now, commits since then that changed one.
since=${1:-2027-01-01}
long=$(git ls-files -- rust scripts tests | grep -E '\.(rs|sh|mk|js)$' | tr '\n' '\0' | xargs -0 wc -l | awk '$1 > 1000 && $2 != "total" {print $2}')
bugs=0
while read -r file; do
  [ -f "$file" ] && head -30 "$file" | grep -q '^bugfix:' \
    && head -30 "$file" | grep -qE '^title: .*(past the 1,000-line bar|check file-scale is red)|^rule: .*FILE_LINE_CAP\.split_into_directory' && bugs=$((bugs + 1))
done < <(git log --since="$since" --diff-filter=A --no-renames --name-only --format= -- 'specs/open/*.md' | sort -u \
  | while read -r f; do git ls-files -- "$f" ":(glob)specs/closed/**/${f##*/}"; done)
echo "BUGS FILED FOR A LONG FILE $bugs"
echo "FILES PAST THE BAR $(grep -c . <<< "$long")"
echo "COMMITS THAT CHANGED ONE $([ -z "$long" ] && echo 0 || xargs git log --oneline --no-merges --since="$since" -- <<< "$long" | wc -l)"
