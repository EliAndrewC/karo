# times meets-staging asks by turns, kept build against this tree's, counting git starts
cd /karo/.worktrees/b7 || exit 1
NEW=$HOME/.cache/l7r-cargo-target/b7/cheap/karo-gate-land; K=$HOME/.cache/l7r-tools/running; [ -e $K/commit ] || K=$HOME/.cache/l7r-tools/good
export GIT_OPTIONAL_LOCKS=0; d=$(mktemp -d); h=$PWD/docs/process/CONFLICT_ASKED_BEFORE_COMPILE/measurements/2027-01-01/S3572-ask-git
echo probe > rust/s3572-probe.rs
run() { n=$1; shift; : > "$d/$n"; s=$( { TIMEFORMAT='%R %U %S'; time env GIT_TRACE2_EVENT="$d/$n" "$@" meets-staging asks >"$d/$n.out" 2>&1; } 2>&1 ); echo "$n real/user/sys $s: $(python3 -I $h/trace.py "$d/$n" | tail -1)"; }
for i in 1 2 3; do run old$i $K/karo-gate; run new$i $NEW; run handed$i env KARO_TREE_READ="$(scripts/gates/builder-green.sh tree) $PWD" $NEW; done
for n in old1 new1 handed1; do echo "== $n"; python3 -I $h/trace.py $d/$n; done
diff $d/old1.out $d/new1.out && echo same-old-new; diff $d/new1.out $d/handed1.out && echo same-new-handed
command rm -f rust/s3572-probe.rs; uptime
