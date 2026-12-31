#!/usr/bin/env bash
# What the lane's runs of the hook suites show since $1 (UTC): the most suites a whole run kept, the runs, and reds of the mark's own case. 535 T03.
set -euo pipefail
logs="$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/attempts"
all() { find "$logs" -name '*.log' -newermt "$1" -exec cat {} + 2>/dev/null || true; }
whole() { all "$1" | grep -a '^hooks-test: [0-9]* guard suites green' | grep -av ' [1-9][0-9]* not run' || true; }
echo "KEPT $(whole "$1" | sed -n 's/.* \([0-9]*\) unchanged since.*/\1/p' | sort -n | tail -1 | grep . || echo 0)"
echo "RUNS $(whole "$1" | grep -c . || true)"
echo "REDS $(all "$1" | grep -ac "^FAIL  the run's own tree on older tools: marked" || true)"
