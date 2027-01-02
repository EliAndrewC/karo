#!/usr/bin/env bash
# look.sh <from, ISO UTC>: since then, validation's gate runs that ended up on other tools than their own code's, whether hooks or commands run a
# batch's own build, and the builds of a batch's tools that were made (534 T36). It writes nothing.
set -euo pipefail
from=${1:?from, ISO UTC}; from=${from%%[.+Z]*}
attempts=${ATTEMPTS:-$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/attempts}
tools=${KARO_TOOLS_DIR:-$HOME/.cache/l7r-tools}
echo "REFUSED $({ find "$attempts" -name '*.log' -newermt "${from}Z" -exec grep -l 'leave no stamp for the push' {} + 2> /dev/null || true; } | wc -l)"
in_use=0; for l in good running; do [ ! -e "$tools/$l/batch" ] || in_use=$((in_use + 1)); done
echo "IN USE $in_use"
echo "MADE $({ sed -nE "s/^l7r-tools: building the batch's [0-9a-f]+ from .* \(([0-9T:-]+)Z\).*/\1/p" "$tools/build.log" 2> /dev/null || true; } | awk -v f="$from" '$0 >= f' | wc -l)"
