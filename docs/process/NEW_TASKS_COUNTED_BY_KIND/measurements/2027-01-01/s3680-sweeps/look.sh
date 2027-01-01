#!/usr/bin/env bash
# Of make bug-origins: how many days the last finished catch-up is behind, the share of the mends kept since the day $1 with no commit named and no other answer, and how many of them were read by part of their files.
# PROCESS: NEW_TASKS_COUNTED_BY_KIND.origins_backfilled
set -euo pipefail
home="$(git rev-parse --path-format=absolute --git-common-dir)/karo-bug-origins"
since="${1:-}"
echo "days behind: $(( ($(date +%s) - $(date -d "$(jq -r .utc "$home/last.json")" +%s)) / 86400 ))"
find "$home" -mindepth 2 -name '*.json' -print0 | xargs -0r jq -c '[.day, (if .instead then 1 else (.brought_by | length) end), (.files_not_read // 0)]' |
  jq -rs --arg since "${since:0:10}" 'map(select(.[0] >= $since))
    | "mends with no commit named, percent: \(if length == 0 then 0 else (map(select(.[1] == 0)) | length) * 100 / length | floor end)\nmends read by part of their files: \(map(select(.[2] > 0)) | length)"'
