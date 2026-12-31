#!/usr/bin/env bash
# Counts, in the event logs since a time, the lint's findings of the style lints that S3321 allowed and of every other clippy lint, and how
# far the lint tables of the crates that keep their own stand from the workspace's.
# Usage: style.sh <since, YYYY-MM-DDTHH:MM:SSZ>, from any tree of the clone. Reads the logs and the manifests alone and writes nothing.
set -euo pipefail
since=${1:?the time to count from}
cd "$(git rev-parse --show-toplevel)"
logs=$(git rev-parse --path-format=absolute --git-common-dir)/karo-events
table() { awk -v h="$2" '$0==h{on=1;next} /^\[/{on=0} on&&/^[a-z_]+ *=/' "$1" | sort; }
ws=$(table rust/Cargo.toml '[workspace.lints.clippy]')
style=$(sed -n '/^# STYLE LINTS ALLOWED/,/^$/s/^\([a-z_]*\) = "allow"$/\1/p' rust/Cargo.toml | jq -Rsc 'split("\n") | map(select(. != ""))')
apart=0 own=0
while read -r f; do
  own=$((own + 1))
  [ "$(table "$f" '[lints.clippy]')" = "$ws" ] || { apart=$((apart + 1)); echo "apart: $f"; }
done < <(git grep -l '^\[lints\.clippy\]' -- 'rust/*Cargo.toml')
grep -ahE '"step": ?"lint"' "$logs"/*.jsonl | jq -Rrn --arg since "$since" --argjson style "$style" '
  [inputs | fromjson? | select(.ev == "Phase" and .step == "lint" and .code != 0 and (.lints | type) == "object" and (.t // "") >= $since)
    | .lints | to_entries[]] as $l
  | ([$l[] | select(.key as $k | $style | index($k)) | .value] | add // 0) as $s
  | "style lints allowed: \($style | length)",
    "findings of a style lint: \($s)",
    "findings of a kept lint: \(([$l[].value] | add // 0) - $s)"'
echo "crates with a lint table of their own: $own"
echo "of them apart from the workspace: $apart"
