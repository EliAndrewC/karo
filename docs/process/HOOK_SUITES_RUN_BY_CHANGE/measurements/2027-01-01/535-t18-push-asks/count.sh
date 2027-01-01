# counts the launcher's starts, and every program started, in one push of a plain fixture, with the old scripts and the new
set -u
H=/karo/.worktrees/b3; W=$(mktemp -d /tmp/535-t18-count.XXXX); cd "$W"
for side in old new; do
  rm -rf "$W/s-$side"; mkdir "$W/s-$side"
  if [ $side = old ]; then git -C $H archive HEAD scripts .settings | tar -x -C "$W/s-$side" 2>/dev/null; else (cd $H && tar -cf - scripts .settings) | tar -x -C "$W/s-$side" 2>/dev/null; fi
  d=$W/$side; git init -q --bare -b main $d.git; git init -q -b main $d.main; cd $d.main; git config user.email t@t; git config user.name t
  cp -r "$W/s-$side/scripts" "$W/s-$side/.settings" .; rm -rf scripts/gates/{entry,claims,cohort}-gate.sh; mkdir -p specs/open/features/140-x .tooling/logs/review-ledger; echo x > .tooling/logs/review-ledger/k; printf '.worktrees/\n' > .gitignore
  L=$d.launch; cat > scripts/gates/karo-gate.sh <<S
#!/bin/sh
echo "\$*" >> $d.starts
exec $H/scripts/gates/karo-gate.sh "\$@"
S
  if [ $side = old ]; then sed -i "s#$H/scripts/gates/karo-gate.sh#$W/old-launcher#" scripts/gates/karo-gate.sh; ln -sf $H/scripts/gates/karo-gate.sh $W/old-launcher; sed -i "s#$W/old-launcher#$H/scripts/gates/karo-gate.sh#" scripts/gates/karo-gate.sh; fi
  git add -A; git commit -qm base; git remote add origin $d.git; git push -q origin main; git worktree add -q --detach .worktrees/c
  printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": "t"}]}\n' $PWD/.worktrees/c > .git/builder-pool.json
  cd .worktrees/c; scripts/gates/karo-gate.sh stamp --write hooks >/dev/null 2>&1; scripts/gates/karo-gate.sh stamp --write karo >/dev/null 2>&1; scripts/gates/karo-gate.sh push-checks $PWD >/dev/null 2>&1
  n=1
  for n in 1 2 3; do
  echo "- n$n" > note.md; echo t > specs/open/features/140-x/n$n.md; git add -A; git commit -qm docs$n; : > $d.starts
  export CLONE_MAIN=$d.main CLONE_GITHUB=$d.git GITHUB_TOKEN=unused CI_ROUTE=DIRECT CI_MERGE=false GUARD_LOG_DIR=$W/gl SYNC_BACKUP=off
  bash -c "time REVIEW_GATE_OK='the fixture has no spec verdict' PLAN_REVIEW_OK= ./scripts/sync-with-main.sh push" > $d.out 2> $d.err; echo "$side rc=$? launches=$(wc -l < $d.starts) $(grep -E 'real|user|sys' $d.err | tr '\n\t' '  ') load=$(cut -d' ' -f1 /proc/loadavg)"
  done
  cat $d.starts | cut -c1-60; tail -3 $d.err
done
rm -rf "$W"
