#!/usr/bin/env bash
# Counts which steps of `make static` the running build fails in karo-sample, which holds none of our tools, for no fault of its own (S3635).
# Usage: look.sh [<time it counts kept logs from>]. It writes nothing of its own.
run=$HOME/.cache/l7r-tools/running home=${SAMPLE:-/host-l7r-repo/karo-sample}
tree=$home/.worktrees/coordinator
guard() { (cd "$1" && KARO_PROJECT_TREE=$1 "$run/scripts/hooks/karo-guard.sh" deps --check 2>&1); }
red=0
guard "$tree" > /dev/null || red=$((red + 1))
(cd "$tree" && KARO_PROJECT_TREE=$tree "$run/scripts/gates/karo-gate.sh" check tree-scans --root "$tree") > /dev/null 2>&1 || red=$((red + 1))
# a link to nothing, which ruff cannot read
[ -z "$(find "$tree/.claude" "$tree/docs" -xtype l)" ] || red=$((red + 1))
# a step whose launcher was not there, in a run since then
logs=$(find "$home/.git/karo-static-failed" -name '*.log' -newermt "${1:-2027-01-01}" -exec grep -lE 'scripts/(gates/karo-gate|hooks/karo-guard)\.sh: No such file' {} + 2>/dev/null | wc -l)
echo "RED STEPS $red"
echo "STEPS WITHOUT A LAUNCHER $logs"
# our own tree is asked, and not let off as another's
guard /karo/.worktrees/coordinator | grep -q "not the tools' own tree" && let_off=1 || let_off=0
echo "OURS LET OFF $let_off"
echo "LINKS MOVED $(grep -c 'linked or unlinked in' "$HOME/.cache/l7r-tools/running-lanes.log")"
