# Counts open task files with an unfilled stub under Details whose text differs from the commit that added them.
cd /karo/.worktrees/b1
body() { awk 'n>=2{print} /^---$/{n++}' | grep -v '^      ' ; }
git log --no-renames --format='@%H' --diff-filter=A --name-only -- specs/open > /tmp/538-t37-added.txt
awk '/^@/{s=substr($0,2);next} NF{first[$0]=s} END{for(p in first) print p, first[p]}' /tmp/538-t37-added.txt > /tmp/538-t37-first.txt
total=0; edited=0
for f in $(grep -l '^- \*\*Approach\*\*: <what changes' specs/open/standalone-tasks/*.md specs/open/features/*/tasks/*.md); do
  grep -q '^\*\*Details\.\*\*' "$f" || continue
  sha=$(awk -v p="$f" '$1==p{print $2}' /tmp/538-t37-first.txt); [ -n "$sha" ] || continue
  total=$((total+1))
  [ "$(git show "$sha:$f" | body)" = "$(body < "$f")" ] && continue
  edited=$((edited+1)); echo "$f"
done
echo "unfilled_with_details=$total of_them_edited=$edited"
