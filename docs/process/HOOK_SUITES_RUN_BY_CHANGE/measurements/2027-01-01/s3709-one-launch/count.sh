#!/usr/bin/env bash
# counts the launcher's starts of one sync-in (plain, and with an uncommitted tasks.md) and one push, on the suite's own fixture. ARGS: <folder holding scripts/ and tests/ of one side> <tree whose launcher runs> <the built karo-gate>
set -u
R=$1 L=$2; cd "$R"
W=$(mktemp -d /ext/builds/scratch/standalone-s3709-count/w.XXXX)
# the suite's fixture and helpers, without its cases or its runner
sed -n '1,/^source "\$HERE\/sync-with-main-cases.sync.sh"/p' "$R/tests/hooks/test-sync-with-main.sh" | sed "s#^HERE=.*#HERE=$R/tests/hooks#" > "$W/lib.sh"
sed -i "s#\$(dirname \"\${BASH_SOURCE\[0\]}\")#$R/tests/hooks#g" "$W/lib.sh"; source "$W/lib.sh"
export KARO_GATE_FRESH=$3 KARO_GATE_FRESH_ALL=1; echo "named: $KARO_GATE_FRESH"
TEMPLATE=$T/.template; template_build "$TEMPLATE"
log_starts() { # <topology>: every start by way of the tree's or the script's launcher is one line of $1/starts
  local c=$1/main/.worktrees/c
  printf '#!/usr/bin/env bash\necho "[${KARO_GATE_NAME_TO:+may-name}] $*" >> "%s/starts"\nexec "%s" "$@"\n' "$1" "$L/scripts/gates/karo-gate.sh" > "$c/scripts/gates/karo-gate.sh"
}
ask() { # <label> <topology> <args>
  local l=$1 d=$2; shift 2; : > "$d/starts"
  echo "== $l"
  TIMEFORMAT='wall %R user %U sys %S'
  time ( cd "$d/main/.worktrees/c" && CLONE_MAIN="$d/main" CLONE_GITHUB="$d/github.git" GITHUB_TOKEN=unused CI_ROUTE=DIRECT CI_MERGE=false SYNC_BACKUP=off REVIEW_GATE_OK="the fixture has none" ./scripts/sync-with-main.sh "$@" > "$d/out" 2>&1; echo "rc=$?" )
  echo "launches $(grep -c . "$d/starts")"; [ "$n" != 1 ] || cut -c1-50 "$d/starts"
}
for n in 1 2 3; do
D=$(topology "a$n" 2>/dev/null); c=$D/main/.worktrees/c
( cd "$D/seed" && mkdir -p specs/open/features/140-x && printf 'specs/**/tasks.md merge=tasks\n' > .gitattributes && printf -- '- [ ] T01 a\n- [ ] T02 b\n' > specs/open/features/140-x/tasks.md && git add -A && git commit -qm f && git push -q "$D/github.git" HEAD:main ); takes "$D"
log_starts "$D"; git -C "$c" commit -qam log
( cd "$D/seed" && printf -- '- [ ] T01 a\n- [ ] T02 b\n- [ ] T03 c\n' > specs/open/features/140-x/tasks.md && git add -A && git commit -qm g && git push -q "$D/github.git" HEAD:main )
ask "sync-in, a merge" "$D" sync-in
( cd "$D/seed" && printf -- '- [ ] T01 a\n- [ ] T02 b\n- [ ] T03 c\n- [ ] T04 d\n' > specs/open/features/140-x/tasks.md && git add -A && git commit -qm h && git push -q "$D/github.git" HEAD:main )
printf -- '- [ ] T01 a\n- [ ] T02 b\n- [ ] T03 c\n- [ ] T05 e\n' > "$c/specs/open/features/140-x/tasks.md"
ask "sync-in, tasks.md uncommitted" "$D" sync-in
git -C "$c" checkout -q -- . ; ( cd "$c" && printf -- '- [ ] T01 a\n- [ ] T02 b\n- [ ] T03 c\n- [ ] T06 e\n' > specs/open/features/140-x/tasks.md; git commit -qam mine; scripts/gates/karo-gate.sh stamp --write hooks; scripts/gates/karo-gate.sh stamp --write karo ) >/dev/null 2>&1
( cd "$D/seed" && printf -- '- [ ] T01 a\n- [ ] T02 b\n- [ ] T03 c\n- [ ] T04 d\n- [ ] T07 d\n' > specs/open/features/140-x/tasks.md && git add -A && git commit -qm h && git push -q "$D/github.git" HEAD:main )
ask "push, a merge" "$D" push
done
rm -rf "$W"
