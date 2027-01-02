#!/bin/bash
# setup.sh <case> <parent commit>: a scratch clone at the commit, base refs set, no remote
set -e
d=/ext/builds/scratch/standalone-s2868-trial/s2868-$1; h=$(git -C /karo rev-parse "$2^{commit}")
mkdir -p "$d"; cd "$d"; [ -d .git ] || git init -q .
git fetch -q --depth 60 file:///karo "$h"; git switch -q --detach "$h"
for b in develop staging main; do git update-ref refs/heads/$b "$h"; done
git config user.name trial; git config user.email trial@example.invalid
git log --oneline -1
