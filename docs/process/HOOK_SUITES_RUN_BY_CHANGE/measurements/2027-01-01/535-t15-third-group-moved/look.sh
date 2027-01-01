# Counts the Rust tests that the `move` rows of T14's map name and that no longer stand in the row's own test files.
cd "$(git rev-parse --show-toplevel)" || exit 1
map=docs/process/HOOK_SUITES_RUN_BY_CHANGE/measurements/2027-01-01/535-t14-third-group/cases.tsv
missing=0 looked=0
while IFS=$'\t' read -r file name; do
  looked=$((looked + 1))
  grep -rqs "fn $name(" "$file" "${file%.rs}/" "$(dirname "$file")/" || { missing=$((missing + 1)); echo "gone: $name ($file)"; }
done < <(awk -F'\t' '$4 == "move" {n = split($6, t, /; */); for (i = 1; i <= n; i++) print $5 "\t" t[i]}' "$map" | sort -u)
echo "Rust tests naming a moved group: $looked looked for, missing: $missing"
