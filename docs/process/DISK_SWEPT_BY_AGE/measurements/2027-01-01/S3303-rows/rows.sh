# Counts the sweep record's rows since $1 that name a disk, and those that reached no build folder at all.
f=/karo/.git/karo-lane/disk-sweep.jsonl
since() { awk -v s="${1:-}" -F'"' '$2=="utc" && $4>=s' "$f"; }
echo "rows naming a disk: $(since "$1" | grep -c '"disk":[0-9]')"
echo "new rows with no build folder: $(since "$1" | grep -c '"of":0[,}]')"
