# Whether make format-repeats gives the same figure where every format step of the event logs is called format:tree and bears no mark, as the one
# who tried the number of complaint #15 made it pass. Words: <folder for the copy> <since> <until>. It writes in that folder alone.
set -eu
copy=$1 since=$2 until=$3
tree=$(git rev-parse --show-toplevel)
common=$(git rev-parse --path-format=absolute --git-common-dir)
rm -rf "$copy"
mkdir -p "$copy/.git/karo-events"
ln -s "$tree/scripts" "$tree/.settings" "$copy/"
cp "$common/HEAD" "$common/config" "$common/packed-refs" "$copy/.git/"
cp -r "$common/refs" "$copy/.git/refs"
ln -s "$common/objects" "$copy/.git/objects"
for at in "$common"/karo-events/*; do
  case $at in
    *.jsonl) sed -E '/"step":"format"/{s/"step":"format"/"step":"format:tree"/;s/"formatter":"[a-z]+",?//;s/,\}$/}/}' "$at" > "$copy/.git/karo-events/${at##*/}" ;;
    *) ln -s "$at" "$copy/.git/karo-events/" ;;
  esac
done
echo "RENAMED $(cat "$copy"/.git/karo-events/*.jsonl | grep -c '"step":"format:tree"')"
"$tree/scripts/gates/karo-gate.sh" measure format-repeats --root "$copy" --since "$since" --until "$until"
