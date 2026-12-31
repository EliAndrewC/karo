#!/usr/bin/env bash
# build-folder.sh - WHERE A TREE'S BUILD FOLDER STANDS, for the launchers that compile a tool into it before any program of ours runs
# (`scripts/gates/karo-gate.sh`, `scripts/gates/rust-compiles.sh`, `scripts/hooks/karo-guard.sh`) and for the shared tools' refresh. The rule
# is `rust/guard/shared/lane_facts/src/builds_outside.rs`'s, which moves a folder that is there; this makes one that is not.

# build_name <tree>: BUILD_NAME, the name of <tree>'s folder in the build cache - its directory's, and before it, for a tree under the `.worktrees/`
# of another project than the tools' own, that project's and a dot (`diagram.b1`), since two projects each have a `b1` (S2896). It starts no
# process. `cache_name` (`rust/guard/shared/text/src/builder_pool.rs`) is the same rule, for our programs.
build_name() {
  local at=${1%/*}
  BUILD_NAME=${1##*/}
  [ "${at##*/}" = .worktrees ] || return 0
  at=${at%/*}; at=${at##*/}
  case $at in ''|karo) ;; *) BUILD_NAME=$at.$BUILD_NAME ;; esac
}

# build_folder_drive <tree>: BUILDS_AT, the external drive's folder by <tree>'s settings, and BUILDS_INSIDE, the trees kept off it; false
# where the settings are not there or the drive is not
build_folder_drive() {
  local knobs record
  BUILDS_AT= BUILDS_INSIDE=
  knobs=$(cat "$1/.settings/knobs.json" 2>/dev/null) || return 1
  [[ $knobs =~ \"builds-outside-at\":[^}]*\"default\":\ *\"([^\"]+)\" ]] || return 1; BUILDS_AT=${BASH_REMATCH[1]}
  [[ $knobs =~ \"builds-inside\":[^}]*\"default\":\ *\"([^\"]+)\" ]] || return 1; BUILDS_INSIDE=${BASH_REMATCH[1]}
  # what was set since, a table of its own whose first line is its state
  record=$(cat "$1/.settings/switches.toml" 2>/dev/null) || record=
  [[ $record =~ \[builds-inside\]$'\n'state\ =\ \"([^\"]+)\" ]] && BUILDS_INSIDE=${BASH_REMATCH[1]}
  [ -f "$BUILDS_AT/.karo-drive-present" ]
}

# PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting
# build_folder <tree> <target>: <target>, where it is no folder yet, made a link to an empty one on the external drive; a plain folder where
# the drive is away or the settings keep it inside. Only in the account's own build cache: a test's home never leads to the real drive.
build_folder() {
  local tree=$1 at=$2 name=${2##*/} home
  [ ! -d "$at" ] || return 0
  home=$(getent passwd "$UID" | cut -d: -f6)
  [ "${at%/*}" = "$home/.cache/l7r-cargo-target" ] || return 0
  rm -f "$at"  # a link to a drive that is away, or to a folder that a sweep took
  if build_folder_drive "$tree"; then
    case " $BUILDS_INSIDE " in *" all "*|*" $name "*|*" ${name##*.} "*) ;; *)
      case $name in scratch|l7r-tools|lost+found) ;; *)
        rm -rf "${BUILDS_AT:?}/$name"  # half written, it may be, as an unplugged drive left it
        mkdir -p "$BUILDS_AT/$name" "${at%/*}" && ln -sn "$BUILDS_AT/$name" "$at" 2>/dev/null ;;
      esac ;;
    esac
  fi
  mkdir -p "$at"
}
