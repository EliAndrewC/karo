#!/bin/sh
# Counts, under rust/gate, lint attributes with no reason, and reverts of S3326 since the time given.
printf 'BARE %s\n' "$(git grep -hE '^[[:space:]]*#!?\[(allow|expect)\([^="]*\)\]' -- rust/gate | wc -l)"
printf 'REVERTS %s\n' "$(git log --since="@${1:-0}" --oneline --grep='^Revert.*S3326' | wc -l)"
