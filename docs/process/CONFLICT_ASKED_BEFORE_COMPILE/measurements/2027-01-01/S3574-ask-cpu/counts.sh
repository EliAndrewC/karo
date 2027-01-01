# counts the instructions of `meets-staging asks`, an old optimized build against a new one
# run from the tree asked: bash counts.sh <old karo-gate-land> <new karo-gate-land>
d=$(mktemp -d)
export GIT_OPTIONAL_LOCKS=0 KARO_GATE_TREE=$PWD KARO_TREE_READ="$(scripts/gates/builder-green.sh tree) $PWD"
n=old
for b in "$1" "$2"; do
  valgrind --tool=callgrind --log-file=/dev/null --callgrind-out-file=$d/$n.cg $b meets-staging asks > $d/$n.out 2>&1  # the answer is said on stderr
  echo "$n instructions: $(callgrind_annotate $d/$n.cg | grep 'PROGRAM TOTALS' | head -1 | cut -d' ' -f1)"
  n=new
done
cmp -s $d/old.out $d/new.out && echo same-answer || { echo answers-differ; diff $d/old.out $d/new.out | head; }
uptime
