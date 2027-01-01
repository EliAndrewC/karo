#!/usr/bin/env bash
# engines.sh - THE PROGRAMS AND NAMES THAT A PROJECT'S TABLES GIVE, for the shell (S3266, S3269, S3256): rows of
# `.settings/project/names.toml`, `[engines]` its drawing engines, `<word> = "<folder> <package> <binary>"`, and `[kept-programs]` those kept
# with develop's tools. Sourced by the gate's launcher, the review gate and the tool store's libraries, and by the push and the hook suites'
# run for the lists of `[lists]` (S3273). It starts no process: every call of the launcher asks it.
# TOOL_RECORD: a reader of names, run inside the scripts that ask it, which record their own runs

# project_trees <tree>: PROJECT_TREES, where a name is looked for, in order
project_trees() {
  local own=${BASH_SOURCE[0]%/*}/../../.. clone= main=
  [ ! -r "$own/clone" ] || read -r clone < "$own/clone"
  [ ! -r "$own/main-checkout" ] || read -r main < "$own/main-checkout"
  PROJECT_TREES=("$1" "$own" "$clone" "$main" "${main:+$main/.worktrees/coordinator}")
}

# table_rows <file> <table>: TABLE_TEXT, the lines under `[<table>]` of the file up to the next that opens with `[`, a newline before each;
# false where the file or the table is not there. READ A LINE AT A TIME: bash cuts a text at a pattern (`${text#*<header>}`) in time that
# grows with the square of its length, 0.26 s for a names.toml of 16 KB (r804, 2026-12-31), and every call of the launcher asks here
# With TABLES_ONCE set, as the gate's launcher sets it, whose call ends with its program's start, a file is walked once for all its tables, where a
# call walked it four times and `branch_names` once more, a fifth of the call (535 T09). Any other caller may outlive an edit of the file and reads it anew
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
declare -gA TABLES_READ=()
table_rows() {
  local lines line in=
  TABLE_TEXT=
  if [ -n "${TABLES_ONCE:-}" ]; then tables_once "$1"; in="$1|[$2]"; TABLE_TEXT=${TABLES_READ[$in]:-}; [ -n "${TABLES_READ[$in]+x}" ]; return; fi
  [ -r "$1" ] && mapfile -t lines < "$1" || return 1
  for line in "${lines[@]}"; do
    if [ -z "$in" ]; then [ "$line" != "[$2]" ] || in=1
    elif [[ $line == '['* ]]; then break
    else TABLE_TEXT+=$'\n'$line; fi
  done
  [ -n "$in" ]
}

# tables_once <file>: TABLES_READ, each table's rows as `table_rows` gives them under `<file>|[<table>]`, the first of a name; `<file>|<` is set where the file holds
# a merge's conflict marks. Read a `[` at a time, some 50 pieces where the file has 360 lines. No text is cut at a pattern but a header's own line (`table_rows`)
tables_once() {
  local parts=() part head at= text= last=x first=1
  [ -z "${TABLES_READ[$1]+x}" ] || return 0
  TABLES_READ[$1]=
  [ ! -r "$1" ] || mapfile -t -d '[' parts < "$1"
  for part in "${parts[@]}"; do
    [[ $part != *$'\n<<<<<<<'* ]] || TABLES_READ["$1|<"]=1
    # the `[` before this piece opened a line: the table before it is whole, and a new one begins
    if [[ $last == $'\n' ]]; then
      [ -z "$at" ] || [ -n "${TABLES_READ[$at]+x}" ] || TABLES_READ[$at]=${text:0:-1}
      head=${part%%$'\n'*} at="$1|[${part%%$'\n'*}" text=${part:${#head}}
    else text+=[$part; fi
    last=${part: -1}; [ -n "$part" ] || [ -z "$first" ] || last=$'\n'
    first=
  done
  [[ $last != $'\n' || -z $text ]] || text=${text:0:-1}
  [ -z "$at" ] || [ -n "${TABLES_READ[$at]+x}" ] || TABLES_READ[$at]=$text
}

# project_list <tree> <key>: PROJECT_LIST, the quoted names of the list `<key> = [...]` of `[lists]`, on one line or several, comments left
# out. It is that of the first of the trees that HAS THE KEY, so a project that gives none has the tools' own, as `list_or_own` reads it.
# False where none has it, or the first that does never closes it: a caller that asks gates by it stops there, never reading it as empty.
# PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
project_list() {
  local at line in=
  PROJECT_LIST=()
  project_trees "$1"
  for at in "${PROJECT_TREES[@]}"; do
    [ -n "$at" ] && table_rows "$at/.settings/project/names.toml" lists || continue
    while IFS= read -r line; do
      if [ -z "$in" ]; then [[ $line == "$2 = ["* ]] || continue; in=1 line=${line#"$2 = ["}; fi
      line=${line%%#*}
      while [[ $line =~ ^[^]\"]*\"([^\"]*)\"(.*)$ ]]; do PROJECT_LIST+=("${BASH_REMATCH[1]}"); line=${BASH_REMATCH[2]}; done
      [[ $line != *']'* ]] || return 0
    done <<< "$TABLE_TEXT"
    [ -z "$in" ] || return 1
  done
  return 1
}

# project_row <table> <tree> <key> <value>: BASH_REMATCH of the first row `<key> = "<value>"` of the table, both regexes, the value's groups its
# own; false where none matches. The first table of that name met is the list: <tree>'s, else that of the tree this file stands in, else (a
# kept copy, which holds no settings) of the clone or checkout its build came from or that checkout's coordinator.
project_row() {
  local row=$'\n'"$3 = \"$4\""
  project_table "$1" "$2" && [[ $TABLE_TEXT =~ $row ]]
}

# project_table <table> <tree>: TABLE_TEXT, the rows of that list, each on a line of its own; false where no tree names the table
project_table() {
  local at
  project_trees "$2"
  for at in "${PROJECT_TREES[@]}"; do
    [ -z "$at" ] || ! table_rows "$at/.settings/project/names.toml" "$1" || return 0
  done
  TABLE_TEXT=
  return 1
}

# engine_of <word> <tree>: ENGINE_FOLDER, ENGINE_PKG and ENGINE_BIN, false where <word> is none
engine_of() {
  ENGINE_FOLDER= ENGINE_PKG= ENGINE_BIN=
  [[ $1 =~ ^[a-z][a-z-]*$ ]] && project_row engines "$2" "$1" '([^" ]+) ([^" ]+) ([^" ]+)' || return 1
  ENGINE_FOLDER=${BASH_REMATCH[1]} ENGINE_PKG=${BASH_REMATCH[2]} ENGINE_BIN=${BASH_REMATCH[3]}
}

# engine_by_bin <binary> <tree>: ENGINE_FOLDER of the engine whose program <binary> is, false where it is none
engine_by_bin() {
  ENGINE_FOLDER=
  [[ $1 =~ ^[A-Za-z0-9_-]+$ ]] && project_row engines "$2" '[a-z-]+' '([^" ]+) [^" ]+ '"$1" || return 1
  ENGINE_FOLDER=${BASH_REMATCH[1]}
}

# kept_all <tree>: KEPT_BINS and KEPT_FOLDERS, the programs of `[kept-programs]` in the table's order (S3280)
kept_all() {
  local line row='^[a-z-]+ = "([^" ]+) [^" ]+ ([^" ]+)'
  KEPT_BINS=() KEPT_FOLDERS=()
  project_table kept-programs "$1" || return 0
  while IFS= read -r line; do
    [[ $line =~ $row ]] && KEPT_FOLDERS+=("${BASH_REMATCH[1]}") KEPT_BINS+=("${BASH_REMATCH[2]}")
  done <<< "$TABLE_TEXT"
}

# kept_by_bin <binary> <tree>: KEPT_PATHS, what the kept program <binary> is built from: its folder, then each file its row names beside it
# (a `<VARIABLE>=<folder>` is a place, not a source); false where it is none
kept_by_bin() {
  local word more
  KEPT_PATHS=()
  [[ $1 =~ ^[A-Za-z0-9_-]+$ ]] && project_row kept-programs "$2" '[a-z-]+' '([^" ]+) [^" ]+ '"$1"'( [^"]*)?' || return 1
  KEPT_PATHS=("${BASH_REMATCH[1]}"); read -ra more <<< "${BASH_REMATCH[2]}"
  for word in "${more[@]}"; do [[ $word == *=* ]] || KEPT_PATHS+=("$word"); done
}
