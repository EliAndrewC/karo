# Counts the coverage-bundle folders made since a day (YYYY-MM-DD), and those of them left with no bundle. Writes nothing.
since="${1:0:10}"; since="${since//-/}"
made=0 empty=0
for d in "$(git rev-parse --git-common-dir)"/karo-coverage/[0-9]*/; do
    [ -d "$d" ] || continue
    name="$(basename "$d")"
    [[ "${name:0:8}" < "$since" ]] && continue
    made=$((made + 1))
    [ -f "$d/bundle-01.md" ] || empty=$((empty + 1))
done
echo "FOLDERS $made"
echo "EMPTY $empty"
