# copies the repository state twice into scratch, then counts one status line of each binary on its own copy
P=/ext/builds/scratch/standalone-s3313-p
S=/ext/builds/scratch/standalone-s3313-snap
for s in old new; do
  r=$S/$s
  git clone -q --shared --no-checkout /karo "$r" || exit 1
  find /karo/.git -maxdepth 1 -type f ! -name index ! -name '*.lock' ! -name config ! -name HEAD -exec cp -p {} "$r/.git/" \;
  cp -a /karo/.git/karo-lane /karo/.git/refs /karo/.git/packed-refs "$r/.git/"
  mkdir -p "$r/.git/karo-cache"
  find /karo/.git/karo-cache -maxdepth 1 -type f -size -20M ! -name queued-count -exec cp -p {} "$r/.git/karo-cache/" \;
  git -C "$r" switch -q -f --detach refs/remotes/origin/develop 2>/dev/null || git -C "$r" switch -q -f --detach HEAD
  mkdir -p "$P/$s.d"
  cp "$P/$s" "$P/$s.d/karo-gate-lane"
done
for s in old new; do
  (cd "$S/$s" && valgrind --tool=callgrind --callgrind-out-file="$P/cg.$s" "$P/$s.d/karo-gate-lane" lane segment >"$P/$s.line" 2>"$P/$s.vg") &
done
wait
grep -H Collected "$P/old.vg" "$P/new.vg"
cat "$P/old.line" "$P/new.line"
for s in old new; do
  callgrind_annotate --inclusive=yes "$P/cg.$s" | grep -E 'PROGRAM TOTALS|segment::fields |count::queued |lane::stage_queues |active::count |early::standing |log::landed_given |held::held_and_subjects |designated::standing ' | sed -E 's/ \[\/.*//; s/\(.*%\) +[^:]*:/ /' | tr -d , | awk -v s=$s '{v=$1; $1=""; printf "%s %.2f %s\n", s, v/1e9, substr($0,1,90)}'
done
