#!/usr/bin/env bash
# Prints S3435's three figures: dead links in the four pages it mended, links read in them, task patterns of needs.rs that read a whole id.
at=docs/process/PROCESS_REVIEWED_DAILY/measurements/2026-12-31/f537-t03-first-estimates/estimate-prompts
dead=0 read=0
while IFS= read -r to; do
  read=$((read + 1))
  [ -e "$at/$to" ] || dead=$((dead + 1))
done < <(grep -ohE '\]\([^)#]+\)' "$at"/prompt-0[1-4].md | sed -E 's/^\]\((.*)\)$/\1/')
echo "dead links $dead"
echo "links read $read"
echo "task pattern $(grep -cF 'F?\d{3,}(?: |\.)T' rust/gate/crates/task_add/src/task_add/needs.rs)"
