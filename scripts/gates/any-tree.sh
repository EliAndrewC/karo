#!/usr/bin/env bash
# any-tree.sh - says `listed` where the working directory is in a repository that the container's list of projects names, by its path or by its
# folder under the shared one (`Projects::read`, rust/guard/shared/project/src/projects.rs); nothing elsewhere. `any-tree.mk` asks it, once
# a make, in a tree that has no Makefile. The list is read from `develop` of the tools' own repository: `main-checkout` beside this kept
# build's scripts names it, or it is this tree's.
# TOOL_RECORD: a question of the make that starts it, which records its own run
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
set -uo pipefail
at=$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd) || exit 0
main=$at
[ ! -r "$at/main-checkout" ] || read -r main < "$at/main-checkout"
common=$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || exit 0
. "$at/scripts/hooks/lib/branches.sh"; branch_names "$main"
list=$(git -C "$main" show "refs/heads/$BRANCH_DEVELOP:.settings/project/projects.toml" 2>/dev/null) || exit 0
awk -F'"' -v place="${common%/.git}" '
  /^shared[ \t]*=/ { shared = $2 }
  /^path[ \t]*=/ && $2 == place { found = 1 }
  /^folder[ \t]*=/ && shared "/" $2 == place { found = 1 }
  END { if (found) print "listed" }
' <<< "$list"
