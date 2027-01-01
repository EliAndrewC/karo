# Asks writer-alive.sh, from under a command whose text holds a wait loop, about a live run's quiet file and a dead one.
set -u
d=$(mktemp -d); : > "$d/live"; : > "$d/dead"
cat > "$d/ask.sh" <<'A'
bash -c "sleep 20; echo x >> '$1/live'" </dev/null >/dev/null 2>&1 & w=$!
sleep 0.5; touch -d "2 hours ago" "$1/live" "$1/dead"
"$2" "$1/live" >/dev/null 2>&1; echo "live runs read gone under a loop: $?"
"$2" "$1/dead" >/dev/null 2>&1; [ $? = 1 ]; echo "quiet files misread: $?"
k=$(pgrep -P $w); kill $w $k 2>/dev/null
A
bash -c ': "until grep -q done x; do sleep 10; done"; bash "$0/ask.sh" "$0" "$1"; :' "$d" "$PWD/scripts/hooks/lib/writer-alive.sh"
rm -rf "$d"
