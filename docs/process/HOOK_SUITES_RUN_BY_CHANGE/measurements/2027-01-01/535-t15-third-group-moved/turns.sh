# Counts the guard and jq starts of the old and new suites by bash's trace, and times them by turns in processor seconds.
cd "$(git rev-parse --show-toplevel)/tests/hooks" || exit 1
before=${1:?the commit before the change}; at=$(mktemp -d); trap 'rm -rf ./t15old-*.sh "$at"' EXIT
for s in measure builder-brief builder-confine discard review-round idle-tests; do
  git show "$before":tests/hooks/test-$s-hooks.sh > t15old-$s.sh
  for v in old new; do f=t15old-$s.sh; [ $v = new ] && f=test-$s-hooks.sh
    exec 9> $at/x-$v-$s; BASH_XTRACEFD=9 bash -x $f > $at/o-$v-$s 2>&1; rc=$?; exec 9>&-
    echo "$s $v rc=$rc guard=$(grep -c "^+* [^ ]*/$s-hooks.sh\( \|\$\)" $at/x-$v-$s) jq=$(grep -c '^+* jq ' $at/x-$v-$s) $(tail -1 $at/o-$v-$s)"; done
  for turn in 1 2 3; do for v in old new; do f=t15old-$s.sh; [ $v = new ] && f=test-$s-hooks.sh
    [ $s = idle-tests ] && [ $turn = 3 ] && continue
    /usr/bin/time -f "%e %U %S" -o $at/tm bash $f >/dev/null 2>&1; echo "  $v $(tail -1 $at/tm)"; done; done
done
