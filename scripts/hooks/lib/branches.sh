#!/usr/bin/env bash
# branches.sh - THE PROJECT'S OWN NAMES OF ITS BRANCHES, for the shell (S3253): sourced by each script that acts on one, and run by the make
# files as `branches.sh <key>`, which prints one name for the tree the command works in.
# It reads `[branches]` of `.settings/project/names.toml` as `rust/guard/shared/project` does, from the same trees in the same order, and
# a branch that a project does not name is the tools' own; `src/text/tests/shell.rs` there holds the two readers to one answer. It starts no process,
# since every hook and every call of the gate's launcher asks it. Of TOML it reads what the file is written in: a table's name at the start of its line, a key a line, its text in quotes.
# TOOL_RECORD: a reader of names, run inside the scripts that ask it, which record their own runs
# NAMES MAIN: the name itself, for the scripts that say why they ask it

BRANCHES_OF=  # the place last asked of, so the same one is read once
# branch_names [<directory>]: BRANCH_STAGING, BRANCH_DEVELOP, BRANCH_MAIN and BRANCH_TASK, what a task's own begins with, of the project whose tree
# <directory> is in, the working directory where none is given
branch_names() {
  local at=${1:-$PWD} tree line here lines trees key='^[[:space:]]*(staging|develop|main|task)[[:space:]]*=[[:space:]]*("([^"]+)"|'"'([^']+)')"
  [ "$at" != "$BRANCHES_OF" ] || return 0
  BRANCHES_OF=$at BRANCH_STAGING=staging BRANCH_DEVELOP=develop BRANCH_MAIN=main BRANCH_TASK=task
  while [ ! -e "$at/.git" ]; do case $at in */*) at=${at%/*} ;; *) return 0 ;; esac; done
  trees=("$at")
  # a linked tree whose base is older than the file: its checkout's, then that checkout's coordinator's
  if [ -f "$at/.git" ] && read -r line < "$at/.git" && [[ $line == *"/.git/"* ]]; then line=${line#gitdir:}; at=${line# }; at=${at%%/.git/*}; trees+=("$at"); fi
  trees+=("$at/.worktrees/coordinator")
  for tree in "${trees[@]}"; do
    # (the launcher's walk of the file, `tables_once` in engines.sh, where it made one)
    line=$tree/.settings/project/names.toml
    if [ -n "${TABLES_ONCE:-}" ] && table_rows "$line" branches && [ -z "${TABLES_READ["$line|<"]:-}" ]; then
      while IFS= read -r line; do
        if [[ $line =~ $key ]]; then printf -v "BRANCH_${BASH_REMATCH[1]^^}" %s "${BASH_REMATCH[3]}${BASH_REMATCH[4]}"; fi
      done <<< "$TABLE_TEXT"
      return 0
    fi
    [ -r "$tree/.settings/project/names.toml" ] && mapfile -t lines < "$tree/.settings/project/names.toml" || continue
    # a merge's conflict marks: passed over, as a file that does not parse
    printf -v line '\n%s' "${lines[@]}"
    [[ $line != *$'\n<<<<<<<'* ]] || continue
    here=
    for line in "${lines[@]}"; do
      case $line in '[branches]'*) here=1; continue ;; '['*) [ -z "$here" ] || break; continue ;; esac
      if [ -n "$here" ] && [[ $line =~ $key ]]; then printf -v "BRANCH_${BASH_REMATCH[1]^^}" %s "${BASH_REMATCH[3]}${BASH_REMATCH[4]}"; fi
    done
    return 0
  done
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  branch_names
  case ${1:-} in
    staging) echo "$BRANCH_STAGING" ;; develop) echo "$BRANCH_DEVELOP" ;; main) echo "$BRANCH_MAIN" ;; task) echo "$BRANCH_TASK" ;;
    *) echo "usage: branches.sh staging | develop | main | task" >&2; exit 2 ;;
  esac
fi
