#!/usr/bin/env bash
# look.sh <from, ISO UTC>: since then, in the lane's attempt logs, the hook suite runs on other code than their tree's (which stamp nothing)
# and the gates that found no tools to run by (534 T37).
set -euo pipefail
from=${1:?from, ISO UTC}
logs=$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/attempts
# said <words>: the logs written since <from> that hold them
said() { { find "$logs" -name '*.log' -newermt "$from" -exec grep -l -- "$1" {} + 2>/dev/null || true; } | wc -l; }
echo "NO STAMP $(said 'leave no stamp for the push')"
echo "NO TOOLS $(said 'gate-tools: no karo-gate and karo-guard')"
