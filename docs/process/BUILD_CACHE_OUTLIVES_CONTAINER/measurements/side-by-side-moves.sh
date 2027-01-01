#!/usr/bin/env bash
# side-by-side-moves.sh <from>: of promotion's attempt logs written since <from> (an ISO UTC time), how many ran checks side by side, how
# many of all found the external drive not there, and how many found a build folder that could not be moved (S3563).
set -euo pipefail
from=${1:?from, ISO UTC}
logs=${ATTEMPTS:-$(git rev-parse --path-format=absolute --git-common-dir)/karo-lane/attempts}
# a check that ran beside another may still have a file of its own: only the attempt's whole file is counted
count() { find "$logs" -maxdepth 1 -name 'check-*.log' ! -name 'check-*-*.log' -newermt "$from" -exec grep -l -- "$1" {} + 2> /dev/null | wc -l || true; }
echo "side by side $(count 'runs beside what follows')"
echo "drive not there $(count 'the external drive is not there')"
echo "folder not moved $(count 'could not be moved')"
