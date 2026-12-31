#!/usr/bin/env bash
# engines.sh - THE PROGRAMS AND NAMES THAT A PROJECT'S TABLES GIVE, for the shell (S3266, S3269, S3256): rows of
# `.settings/project/names.toml`, `[engines]` its drawing engines, `<word> = "<folder> <package> <binary>"`. Sourced by the gate's launcher,
# the review gate and the tool store's libraries. It starts no process: every call of the launcher asks it.
# TOOL_RECORD: a reader of names, run inside the scripts that ask it, which record their own runs

# project_row <table> <tree> <key> <value>: BASH_REMATCH of the first row `<key> = "<value>"` of the table, both regexes, the value's groups its
# own; false where none matches. The first table of that name met is the list: <tree>'s, else that of the tree this file stands in, else (a
# kept copy, which holds no settings) of the clone or checkout its build came from or that checkout's coordinator.
project_row() {
  local own=${BASH_SOURCE[0]%/*}/../../.. clone= main= at text row=$'\n'"$3 = \"$4\""
  [ ! -r "$own/clone" ] || read -r clone < "$own/clone"
  [ ! -r "$own/main-checkout" ] || read -r main < "$own/main-checkout"
  for at in "$2" "$own" "$clone" "$main" "${main:+$main/.worktrees/coordinator}"; do
    [ -n "$at" ] && [ -r "$at/.settings/project/names.toml" ] || continue
    text=$'\n'$(< "$at/.settings/project/names.toml")
    [[ $text == *$'\n['"$1"$']\n'* ]] || continue
    text=${text#*$'\n['"$1"$']'}; text=${text%%$'\n['*}
    [[ $text =~ $row ]]
    return
  done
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
