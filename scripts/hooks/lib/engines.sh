#!/usr/bin/env bash
# engines.sh - THE PROJECT'S DRAWING ENGINES, for the shell (S3266, S3269): `[engines]` of `.settings/project/names.toml`,
# `<word> = "<folder> <package> <binary>"`, sourced by the gate's launcher and the tool store's libraries. It starts no process: every
# call of the launcher asks it.
# TOOL_RECORD: a reader of names, run inside the scripts that ask it, which record their own runs

# engine_row <tree> <line's regex>: BASH_REMATCH of the row of the table that matches, false where none does. The first table met is the
# list: <tree>'s, else that of the tree this file stands in, else (a kept copy, which holds no settings) of the clone or checkout its build
# came from or that checkout's coordinator.
engine_row() {
  local own=${BASH_SOURCE[0]%/*}/../../.. clone= main= at text
  [ ! -r "$own/clone" ] || read -r clone < "$own/clone"
  [ ! -r "$own/main-checkout" ] || read -r main < "$own/main-checkout"
  for at in "$1" "$own" "$clone" "$main" "${main:+$main/.worktrees/coordinator}"; do
    [ -n "$at" ] && [ -r "$at/.settings/project/names.toml" ] || continue
    text=$'\n'$(< "$at/.settings/project/names.toml")
    [[ $text == *$'\n[engines]\n'* ]] || continue
    text=${text#*$'\n[engines]'}; text=${text%%$'\n['*}
    [[ $text =~ $2 ]]
    return
  done
  return 1
}

# engine_of <word> <tree>: ENGINE_FOLDER, ENGINE_PKG and ENGINE_BIN, false where <word> is none
engine_of() {
  ENGINE_FOLDER= ENGINE_PKG= ENGINE_BIN=
  [[ $1 =~ ^[a-z][a-z-]*$ ]] && engine_row "$2" $'\n'$1' = "([^" ]+) ([^" ]+) ([^" ]+)"' || return 1
  ENGINE_FOLDER=${BASH_REMATCH[1]} ENGINE_PKG=${BASH_REMATCH[2]} ENGINE_BIN=${BASH_REMATCH[3]}
}

# engine_by_bin <binary> <tree>: ENGINE_FOLDER of the engine whose program <binary> is, false where it is none
engine_by_bin() {
  ENGINE_FOLDER=
  [[ $1 =~ ^[A-Za-z0-9_-]+$ ]] && engine_row "$2" $'\n''[a-z-]+ = "([^" ]+) [^" ]+ '$1'"' || return 1
  ENGINE_FOLDER=${BASH_REMATCH[1]}
}
