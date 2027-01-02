#!/usr/bin/env bash
# look.sh <from, ISO UTC>: since then, the builds at an optimized setting that a placed cargo made, the landed speed-ups whose count on develop's
# two kept builds gave no number, and the calls refused for compiling a copy of the tools, with the counts taken (S3793).
set -euo pipefail
from=${1:?from, ISO UTC}; from=${from%%[.+Z]*}
events=${EVENTS:-$(git rev-parse --path-format=absolute --git-common-dir)/karo-events}
tools=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}
made=$({ grep -rhF '"placed-cargo-optimized"' "$events" || true; } | { grep -oE '"(ts|at|t|time)": ?"[0-9T:-]{16,19}' || true; } | sed 's/.*"//' | awk -v f="$from" '$0 >= f' | wc -l)
echo "OPTIMIZED $made"
echo "UNREAD $(find "$tools/counts" -name result -newermt "${from}Z" -exec grep -l '^[^ ]* UNREAD' {} + 2> /dev/null | wc -l || true)"
refused=$({ cat "$tools/refused-compiles.log" 2> /dev/null || true; } | awk -v f="$from" '$1 >= f' | wc -l)
counted=$(find "$tools/counts" -name result -newermt "${from}Z" 2> /dev/null | wc -l || true)
echo "MET $((refused + counted))"
