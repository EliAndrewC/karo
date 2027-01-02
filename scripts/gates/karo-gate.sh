#!/usr/bin/env bash
# TOOL_RECORD: a launcher only; each ported subcommand records its own run, as the Python it replaces does
# karo-gate.sh <subcommand> ... - run the gate's Rust tools from this tree (feature 449 T061): built here when the sources are newer, and unlike the guards' wrapper it fails closed. A gate that
# cannot build its tool must not pass, and a make recipe waits on the build, where a hook could not.
BEGAN=${EPOCHREALTIME/,/.}
set -uo pipefail
# a script of an agent's own that started this has a bound on its data, and our tools are not under it (scripts/gates/placed/own-script)
ulimit -S -d hard
# THE LAYOUT COMMAND RUNS THROUGH THIS WRAPPER (feature 463 T070): `karo-gate.sh layout <name>` is how every script asks where the
# repository's trees are (plan D2), so nothing here before the exec - nor a library it sources (`tool-source.sh`, `lld-path.sh`,
# `build-slot.sh`) - may ask it: each ask runs this wrapper again, which asks again (a scratch copy so edited ran 1,885 wrappers in
# 30 s). Where this wrapper needs a path it reads its own location (`TREE` below; the build cache is named by the tree's directory,
# plan D4). A `layout` asked while another layout call's wrapper has not yet exec'd is that loop: refused here, exit 2, at once. The
# marker is that wrapper's pid, read as the wrapper while its command line still is one: after its exec it is the binary, and once gone
# nothing, so a detached child it started (a tools refresh) asks freely later.
if [ "${1:-}" = layout ]; then
  [ -n "${KARO_GATE_IN_LAYOUT:-}" ] && [[ $(tr '\0' ' ' < "/proc/$KARO_GATE_IN_LAYOUT/cmdline" 2>/dev/null) == *karo-gate.sh\ layout* ]] && { echo "karo-gate layout: asked from inside a layout call's own wrapper (pid $KARO_GATE_IN_LAYOUT) before its exec - scripts/gates/karo-gate.sh and the libraries it sources must not ask layout: each ask runs the wrapper again (463 T070)" >&2; exit 2; }
  export KARO_GATE_IN_LAYOUT=$$
fi
HERE=${BASH_SOURCE[0]%/*}
case "$HERE" in */..*|[!/]*) HERE="$(cd "$HERE" && pwd)" ;; esac  # a hook reaches it through its own `../gates`
# a hook's query (489 T01, `KARO_GATE_HOOK`, set by the guards' `tool.rs`): read here and passed no further, so a command the binary
# runs in turn builds as it would
HOOK=${KARO_GATE_HOOK:-}; unset KARO_GATE_HOOK
# the file a caller with more to ask wants the program named in (`named`, below), which is told of no file
NAME_TO=${KARO_GATE_NAME_TO:-}; unset KARO_GATE_NAME_TO
TREE=${HERE%/scripts/gates}
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
# ANOTHER PROJECT'S ENGINE (S2843): the kept copy, asked for one, starts itself again as the launcher of that project's tree, which has none of ours
# (`engine_there`, below). From here on that tree is the one built and run, as a tree of ours builds its own; only the shell is this copy's (`HERE`)
ENGINE=; [ -z "${KARO_GATE_ENGINE_TREE:-}" ] || { TREE=$KARO_GATE_ENGINE_TREE ENGINE=${1:-}; unset KARO_GATE_ENGINE_TREE; }
# the account's own home, read in this shell (a fixture may set HOME): `getent passwd "$(id -u)" | cut` cost three processes,
# about 4.4 ms of every call (feature 449, observed 2026-11-12); getent stays the fallback for an account /etc/passwd does not hold
real=
while IFS=: read -r _ _ uid _ _ home _; do [ "$uid" = "$UID" ] && { real=$home; break; }; done < /etc/passwd
[ -n "$real" ] || real=$(getent passwd "$UID" | cut -d: -f6)
# PROCESS: WHO_MAY_WRITE_WHERE.builder_confined
# A BUILDER'S COPY OR BUILD IN /tmp IS REFUSED, and a copy in the large scratch builds beside itself (S2817): five builders' copies and target
# folders under /tmp took 11 GB of the laptop's disk in 26 minutes. Known by a task's scratch name (`/tmp/532-t92-copy`), so a fixture's
# `mktemp` place passes. The place named is the brief's (`large_scratch_home`, rust/guard/shared/lane_facts), read from the same setting.
# A hook's query, and `layout`, which only reads, are never refused.
if [ -z "$HOOK" ] && [ "${1:-}" != layout ]; then
  own='^/tmp/([0-9]+-t|standalone-s|main-r)[0-9]+[^0-9]'
  for at in "$TREE/" "${KARO_GATE_TARGET:-}/" "${CARGO_TARGET_DIR:-}/"; do
    [[ $at =~ $own ]] || continue
    at=${at%/} home= common=
    [[ $(cat "$TREE/.settings/knobs.json" 2>/dev/null) =~ \"builds-outside-at\":[^}]*\"default\":\ *\"([^\"]+)\" ]] && home=${BASH_REMATCH[1]}
    if [ -n "$home" ] && [ -f "$home/.karo-drive-present" ]; then home=$home/scratch
    else
      # a clone made with --shared names the repository it came of
      common=$(git -C "$TREE" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
      [ -r "$common/objects/info/alternates" ] && read -r common < "$common/objects/info/alternates" && common=${common%/objects}
      home=$common/karo-tmp-kept/builders
    fi
    echo "karo-gate: refused - $at is a copy of the repository or a build in /tmp, the laptop's small disk: make it as $home/${at#/tmp/} (your brief's Scratch line) and run this there" >&2
    exit 1
  done
  # its build folder, looked for in the cache under its name, is a link to one in the same scratch, which its task's landing clears
  place=
  case $TREE in
    */karo-tmp-kept/builders/*) place=${TREE%%/karo-tmp-kept/builders/*}/karo-tmp-kept/builders ;;
    */scratch/*) [ ! -f "${TREE%%/scratch/*}/.karo-drive-present" ] || place=${TREE%%/scratch/*}/scratch ;;
  esac
  cache=$real/.cache/l7r-cargo-target
  if [ -n "$place" ] && [ -z "${KARO_GATE_TARGET:-}" ] && . "$HERE/../hooks/lib/build-folder.sh" && build_name "$TREE" && [ ! -e "$cache/$BUILD_NAME" ]; then
    # the copy's own name opens the folder's, a worktree inside the copy too
    copy=${TREE#"$place"/}; to=$place/${copy%%/*}-target/${TREE##*/}-build
    find "$cache" -maxdepth 1 -xtype l \( -lname '*/scratch/*' -o -lname '*/karo-tmp-kept/builders/*' \) -delete 2>/dev/null
    mkdir -p "$to" "$cache" && ln -sfn "$to" "$cache/$BUILD_NAME"
  fi
fi
TARGET=${KARO_GATE_TARGET:-}
[ -n "$TARGET" ] || { . "$HERE/../hooks/lib/build-folder.sh"; build_name "$TREE"; TARGET=$real/.cache/l7r-cargo-target/$BUILD_NAME; }
# THE TOOL PROFILE (T95): incremental release, `[profile.tool]` in rust/Cargo.toml, shared with karo-rust and karo-guard, into `tool/`
BIN="$TARGET/tool/karo-gate"
# GUARD_EDIT_OK: 534 T31 - under the read recorder this launcher's own git is logged as no read of the suite's; no refusal changed
# It only asks which kept build answers, and the suite is tied to that program's sources by the program's own start (tests/hooks/suite-ties.sh).
# Logged, its look at `.git` made a suite one that cannot be traced, so nearly all of them stood on the key of all the Rust.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.read_when_green
[ -z "${KARO_TEST_DEP_LOG:-}" ] || git() { KARO_TEST_DEP_LOG='' command git "$@"; }
# THE RUST CHECKS ARE THEIR OWN PROGRAM (feature 449 T93): `rust <cmd>` runs `karo-rust`, built from
# crates/{core,comments,tree,rustc,rustc_base,memory} alone, so an edit of claims (say) no longer rebuilds the release `karo-gate` before
# `make rust-test` runs a test - 9.4 s of a claims edit's 15.5 s, 40 s of a core edit's 49 s (T92's after-figures, observed 2026-11-11).
PKG=(-p karo_gate --bin karo-gate)
# GUARD_EDIT_OK: S1845 - the files a program compiles in from outside its crates, listed; no refusal changed
# (`tools_outside`, ../hooks/lib/tool-command.sh: written out here and in the arms below, which source that file for nothing else)
# (what the gate's crates build on outside these two folders is added where no area's program is run, below: S2822)
SOURCES=("$TREE"/rust/gate "$TREE"/scripts/container/sccache.pin "$TREE"/scripts/hooks/lib/rustc-gives-way.sh "$TREE"/.settings/project/{built-in,push}.toml)
# the guard crates, which every binary builds on but those whose arm empties this; walked beside SOURCES
GUARD_SRC=("$TREE"/rust/guard)
if [ "${1:-}" = rust ]; then
  shift; BIN="$TARGET/tool/karo-rust"; PKG=(-p karo_gate_rustc --bin karo-rust)
  # rustc_base beside rustc, which it was cut out of (501 T98), and memory, cut out of the shared base (519 T34):
  # unnamed here, a tree that edited one alone ran a kept build without the edit
  SOURCES=("$TREE"/rust/gate/crates/core "$TREE"/rust/gate/crates/comments "$TREE"/rust/gate/crates/tree "$TREE"/rust/gate/crates/rustc "$TREE"/rust/gate/crates/rustc_base "$TREE"/rust/gate/crates/memory
    "$TREE"/scripts/container/sccache.pin "$TREE"/scripts/hooks/lib/rustc-gives-way.sh "$TREE"/.settings/project/built-in.toml)
fi
# A PROGRAM THE PROJECT LISTS BY A WORD (S3256; feature 449 T138, T146): `[kept-programs]` of `.settings/project/names.toml`, `<word> =
# "<folder> <package> <binary> <more>..."`, each of <more> a path it builds from beside its folder, or `<VARIABLE>=<folder>`, a place in the
# account's own home, whatever HOME a caller has, so that every tree's run meets the same one. It is built alone from what its row names, so no build of
# `karo-gate` or `karo-guard` compiles it, and kept with develop's tools (`tools_side_build`).
# KEPT and KEPT_FOLDER: its word and its folder, empty for any other call
# GUARD_EDIT_OK: S3256 - one launcher arm for the programs a project lists by a word, in place of an arm each; no refusal changed
. "$HERE/../hooks/lib/engines.sh"
KEPT= KEPT_FOLDER= TABLES_ONCE=1
if [ "$BIN" = "$TARGET/tool/karo-gate" ] && [[ ${1:-} =~ ^[a-z][a-z-]*$ ]] && project_row kept-programs "${KARO_PROJECT_TREE:-$TREE}" "$1" '([^" ]+) ([^" ]+) ([^" ]+)([^"]*)'; then
  KEPT=$1 KEPT_FOLDER=${BASH_REMATCH[1]}; shift
  BIN="$TARGET/tool/${BASH_REMATCH[3]}"; PKG=(-p "${BASH_REMATCH[2]}" --bin "${BASH_REMATCH[3]}")
  SOURCES=("$TREE/$KEPT_FOLDER"); read -ra more <<< "${BASH_REMATCH[4]}"
  for at in "${more[@]}"; do
    case $at in *=*) name=${at%%=*}; export "$name=${!name:-$real/${at#*=}}" ;; *) SOURCES+=("$TREE/$at") ;; esac
  done
  GUARD_SRC=()  # a guard crate it built on would stand in its row
fi
# A PROJECT'S OWN PROGRAM (F532.T24): `project rust/<folder>/<package> <word>...` runs `karo-<folder>-<package>`, built from that package and
# what it builds on. The lines of `.settings/project/` name it, so no program of a project's is named here. It is kept as the two above are
# GUARD_EDIT_OK: F532.T24 - a launcher arm for the programs a project lists; no refusal changed
FOLDER=
if [ "${1:-}" = project ]; then
  FOLDER=${2:-}
  if [[ ! $FOLDER =~ ^rust/[a-z]+/[a-z_]+$ ]]; then echo "karo-gate: usage: project rust/<folder>/<package> <word>..., as .settings/project/ lists it" >&2; exit 2; fi
  shift 2; name=karo-${FOLDER#rust/}; name=${name//[\/_]/-}; BIN="$TARGET/tool/$name"; PKG=(-p "${name//-/_}" --bin "$name")
  . "$HERE/../hooks/lib/tool-source.sh"
  tools_closure "$TREE" "$FOLDER"; tools_outside "$TREE"; SOURCES=("${TOOLS_PATHS[@]}" "${TOOLS_OUTSIDE[@]}")
  GUARD_SRC=()  # the guard crates it builds on are among them
fi
# GUARD_EDIT_OK: feature 511 T04 - adding an operation, the record's heavy commands' places
# GUARD_EDIT_OK: 519 T07 - the push checks named among them, no refusal changed
# THE RECORD'S HEAVY COMMANDS TAKE TURNS (511 T04, `rust/gate/crates/places/src/lib.rs`), the places in the account's own home
# (a page session's runner too, whose queue's end runs `record record-owed`: one of 983 MB once held no place; and
# the arbiter's, whose bundle is one of the heavy commands, 511 T93; and the push checks, which build the record in their own process, 519 T07;
# and the measurements, `measure agent-census` being one of the heavy commands, S2826)
case ${1:-} in record|measure|page-session|arbiter|push-checks) export KARO_RECORD_PLACES_DIR=${KARO_RECORD_PLACES_DIR:-$real/.cache/karo-record-places} ;; esac
# PROCESS: HOOK_AND_GUARD_BRANCH.shell_from_develop
# THE COPY KEPT WITH DEVELOP'S TOOLS BUILD (`tools_shell`, ../hooks/lib/tool-refresh.sh), which the hooks' guards ask: it runs the
# programs beside its `scripts/` and builds nothing. The tree it answers for is the one the build came from (`clone`), else the main
# checkout it serves, or the tree another project's Makefile names in KARO_PROJECT_TREE (F532.T33); an engine, of which no build is kept, is that tree's own launcher's; another project's is built in its tree by this copy.
if [ -r "$TREE/main-checkout" ] && [ -x "$TREE/karo-gate" ]; then
  at=; [ -r "$TREE/clone" ] && read -r at < "$TREE/clone"
  [ -n "$at" ] && [ -e "$at/.git" ] || read -r at < "$TREE/main-checkout"
  [ ! -e "${KARO_PROJECT_TREE:-/}/.git" ] || at=$KARO_PROJECT_TREE
  # another project has no launcher of ours to hand the search and browser programs and a project's own on to: the kept program itself, the running build's
  # first where the project's own develop holds none (`tools_project_use`)
  side= engine=exec mine=
  if [ "$at" = "${KARO_PROJECT_TREE:-}" ]; then
    # GUARD_EDIT_OK: S2843 - a project's drawing engine is built and run where it was refused; no other refusal changed
    engine_there() { shift; [ -z "$HOOK" ] || export KARO_GATE_HOOK=$HOOK; KARO_GATE_ENGINE_TREE=$at exec "$HERE/karo-gate.sh" "$@"; }
    engine=engine_there
    case $KEPT$FOLDER in ?*)
      . "$HERE/../hooks/lib/tool-source.sh"; TOOLS=${TREE%/*}
      # a builder's tree that changed the program builds and runs its own, as one of the tools' own project does (S2842), by the way below
      # GUARD_EDIT_OK: S2842 - which copy of a project's program runs in a builder's tree; no refusal changed
      # ESCAPE RECORDED ELSEWHERE: OWN_BUILD_OK
      ask=${KARO_GATE_OWN_BUILD:+${OWN_BUILD_OK:+own}}
      if [ -z "$HOOK${KARO_GATE_TOOLS:-}" ] && tools_project_mine "$at" "${BIN##*/}" "$ask"; then mine=1
      else
        [ -z "${KARO_GATE_OWN_BUILD:-}" ] || [ -n "$HOOK" ] || echo "karo-gate: KARO_GATE_OWN_BUILD is passed over: ${at##*/} is no builder's tree or has not changed the code of ${BIN##*/}, so a kept build runs" >&2
        unset KARO_GATE_OWN_BUILD
        TOOLS_HOOK=$HOOK tools_project_use "$at" "${BIN##*/}" "$@"; side=$TOOLS_BIN
      fi
      # GUARD_EDIT_OK: S2833 - a hook's query with no build kept is skipped, as in the tools' own project; it was refused
      if [ -z "$side$mine" ]; then
        tools_side_of "$TOOLS_CLONE"; [ -n "$SIDE_BASE" ] || SIDE_AT="$SIDE_AT: make running-build TO=newest names the build that a project's programs are built on"
        echo "karo-gate: refused - no ${BIN##*/} is kept in $SIDE_AT (what its build said: build.log there)" >&2
        [ -z "$HOOK" ] || exit 75
        exit 1
      fi ;;
    esac
  fi
  if [ -n "$mine" ]; then
    . "$HERE/../hooks/lib/build-folder.sh"; build_name "$at"
    TREE=$at TARGET=${KARO_GATE_TARGET:-$real/.cache/l7r-cargo-target/$BUILD_NAME}; BIN=$TARGET/tool/${BIN##*/}
    tools_closure "$TREE" "${SIDE_PATHS[0]}"; tools_outside "$TREE"; SOURCES=("${TOOLS_PATHS[@]}" "${TOOLS_OUTSIDE[@]}")
  else
    case ${side:+kept}${BIN##*/}:${1:-} in
      *) [ -z "$KEPT" ] || [ -n "$side" ] || exec "$at/scripts/gates/karo-gate.sh" "$KEPT" "$@" ;;&
      *) [ -z "$FOLDER" ] || [ -n "$side" ] || exec "$at/scripts/gates/karo-gate.sh" project "$FOLDER" "$@" ;;&
      karo-gate:*) ! engine_of "${1:-}" "$at" || $engine "$at/scripts/gates/karo-gate.sh" "$@" ;;
    esac
    BIN=${side:-$TREE/${BIN##*/}}
    [ -z "${KARO_GATE_PRINT_FRESH:-}" ] || { printf '%s\n' "$BIN"; exit 0; }
    KARO_GATE_BUILD=; [ -r "$BIN.build.json" ] && KARO_GATE_BUILD=$(< "$BIN.build.json")
    export KARO_GATE_BUILD KARO_GATE_TREE="$at" KARO_GATE_FRESH="$BIN" KARO_GATE_STARTED="$BIN"
    exec "$BIN" "$@"
  fi
fi
# A PROJECT'S DRAWING ENGINES ARE PROGRAMS OF THEIR OWN (feature 449 T168, T221): `<word> <args>`, a word of `[engines]` (`engine_of`,
# above), runs its binary, built from its folder and what that builds on, so no build of `karo-gate` or of the guard compiles an engine's
# crates; the generation cache asks by `KARO_GATE_PRINT_FRESH=1`, and the binary's GNU build id is the engine's id (470 T46).
# GUARD_EDIT_OK: S3266 - one launcher arm for the engines a project lists, in place of an arm each; no refusal changed
# (only as the first word: `rust <word> ...`, the Rust checks' counting runs, has shifted `rust` off above and is `karo-rust`'s)
if [ "$BIN" = "$TARGET/tool/karo-gate" ] && engine_of "${1:-}" "$TREE"; then
  shift; BIN="$TARGET/tool/$ENGINE_BIN"; PKG=(-p "$ENGINE_PKG" --bin "$ENGINE_BIN")
  # GUARD_EDIT_OK: S2822 - what it builds on is read from the manifests, as for a project's program: a list by hand missed a crate that moved
  # (a guard crate it does not name is none of its sources, 462 T591: a guard edit left every live drawing's legend not current)
  . "$HERE/../hooks/lib/tool-source.sh"
  tools_closure "$TREE" "$ENGINE_FOLDER"; tools_outside "$TREE"; SOURCES=("${TOOLS_PATHS[@]}" "${TOOLS_OUTSIDE[@]}")
  GUARD_SRC=()  # the guard crates it builds on are among them
fi
if [ -n "$ENGINE" ] && [ ! -e "$TREE/${ENGINE_FOLDER:-rust/$ENGINE}/Cargo.toml" ]; then echo "karo-gate: refused - $TREE has no ${ENGINE_FOLDER:-rust/$ENGINE}, so there is no engine '$ENGINE' to build" >&2; exit 1; fi
# PROCESS: CRATE_SPLIT_BY_ITS_USERS.program_per_area
# ONE PROGRAM PER AREA (499 T38, step 2 of the split 499 T31 measured; the GM 2026-12-20 approving 499#0): each area's verbs are a
# program of their own, `karo-gate-<area>` built from `rust/gate/programs/<area>` and that area's crates alone, so an edit of one area's
# crate rebuilds that area's program and no other (docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/results.md: 2,060 to 3,726 s
# of the day's 10,380 s of karo-gate builds); the lane's verbs (`lane`, and `lane-step`, which the task and land programs ask) are
# `karo-gate-lane`'s. A verb no area takes (`--version`) is karo-gate's, which answers every verb: the run's fresh karo-gate (hooks-test's,
# or the shared build handed on) runs an area's verb itself. The shared
# builds of develop, the coordinator's and the scratch trees' are karo-gate (`SHARED`): it answers an area's verb as its
# program would, so where the arms below run a kept build they run it, compared over the area's closure (`SOURCES`).
# gate_program <verb>: GATE_AREA, the area whose program answers <verb>; empty for a verb karo-gate alone answers; GATE_VERB, <verb>,
# which a function's own `$1` is not (`own_detached`'s detached build asks for it; repair r680). Each arm's verbs are its program's
# `VERBS` (`rust/gate/src/tests.rs` holds the two equal).
gate_program() {
  GATE_AREA= GATE_VERB=$1
  case $1 in
    check) GATE_AREA=checks ;;
    measure|preflight) GATE_AREA=measure ;;
    reviews) GATE_AREA=reviews ;;
    lane|lane-step) GATE_AREA=lane ;;
    land|tick|backup-push|meets-staging) GATE_AREA=land ;;
    task-start|task-unstart|task-withdraw|task-move|task-add|task-tag|set-down|phase-read|open-tasks) GATE_AREA=task ;;
    builder-tree|builder-brief|builder-done|queue|builder-next|own-split) GATE_AREA=task ;;
    pool-hold|feature-rank|labels|pool-pause|pool-resume|pool-run|pool-start|designate|goals|work-mode|prioritize|paperwork-tree|project-add|project-links|project-sample) GATE_AREA=task ;;
    stamp|delta|ci|cohort|switches|github-token|plan|rust|push-gate|push-checks|sync-plan|lock|own-make|state) GATE_AREA=rest ;;
    content-ids|log|escape|json-field|record|registry|arbiter|checks-close|gm-review) GATE_AREA=rest ;;
    open-features|close-check|impl-check|claims|tunables|research-backlog|claim) GATE_AREA=rest ;;
    patch|page-session|brief-load|coord|research-claims|diff-run|pool|make-docs|layout|find|word-origin|dispatch-dropped) GATE_AREA=rest ;;
  esac
}
SHARED=${BIN##*/} GATE_AREA= TAG=
# started: this launcher's own time, to its exec, added to the file the caller names (`KARO_STEP_SPANS`), which it hands to the event log's
# writer in one call; the program is told of no file, so every exec of a tool goes by here: handed on, the tests a builder's checks run
# wrote 800 of the 1,194 readings of the tree logged as the checks' own (S2286)
started() {
  if [ -n "${KARO_STEP_SPANS:-}" ]; then
    CPU_SAID=
    . "$HERE/../hooks/lib/cpu-spent.sh" && cpu_said 0
    printf 'tool-start:%s:%s:0:%s%s\n' "$BEGAN" "${EPOCHREALTIME/,/.}" "$SHARED" "${CPU_SAID:+:$CPU_SAID}" >> "$KARO_STEP_SPANS"
  fi
  unset KARO_STEP_SPANS
}
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# named <program>: the program run for this tree, and what it is told, written for the caller's later asks (`gate_ask`, ../hooks/lib/gate-ask.sh:
# 535 T18). Called only where the choice holds for every command: a builder's tree, or one that matches a kept build to its sources,
# chooses by the command's area, and names none
named() {
  [ -z "$NAME_TO" ] || [ "$SHARED" != karo-gate ] \
    || printf '%s\n' "$1" "$TREE" "${KARO_RECORD_PLACES_DIR:-$real/.cache/karo-record-places}" "${KARO_GATE_KEPT:-}" 2>/dev/null > "$NAME_TO"
}
# THE BUILD THERE IS, HANDED ON (S2225): `KARO_GATE_AS_BUILT=<path>` names what an earlier print-fresh call answered for this tree, and this
# call runs it unasked. Which build answers is told by a walk of the tree's sources, most of a start's time, and one make builder-checks
# asked it nine times for one answer. The program of the verb's area is the verb's too, as a builder's own build is; a hand-in names that
# one, which it knows by its sources' content (S1852). A path to another program, or to none, asks as a plain 1 does, and so does whatever
# the program starts, since that may be another tree's launcher.
# `KARO_GATE_RUN_AS_BUILT` is the same ask for this program alone, nothing it starts told of it: make builder-checks' test run, whose tests
# start launchers of their own (S2502).
[ -z "${KARO_GATE_RUN_AS_BUILT:-}" ] || { export -n KARO_GATE_AS_BUILT; KARO_GATE_AS_BUILT=$KARO_GATE_RUN_AS_BUILT; }
unset KARO_GATE_RUN_AS_BUILT
case ${KARO_GATE_AS_BUILT:-} in */*)
  handed=$KARO_GATE_AS_BUILT; KARO_GATE_AS_BUILT=1 area=
  [ "$SHARED" != karo-gate ] || { gate_program "${1:-}"; area=$GATE_AREA GATE_AREA=; }
  if { [ "${handed##*/}" = "$SHARED" ] || [ "${handed##*/}" = "$SHARED-${area:-none}" ]; } && [ -x "$handed" ] && [ -z "${KARO_GATE_PRINT_FRESH:-}" ]; then
    KARO_GATE_BUILD=; [ -r "$handed.build.json" ] && KARO_GATE_BUILD=$(< "$handed.build.json")
    export KARO_GATE_BUILD KARO_GATE_TREE="$TREE" KARO_GATE_STARTED="$handed"
    started; exec "$handed" "$@"
  fi ;;
esac
# gate_area <verb>: BIN, PKG, TAG and SOURCES made the program of <verb>'s area, where it has one
gate_area() {
  gate_program "$1"
  # a tree from before the split has no program to build: its karo-gate answers
  [ -e "$TREE/rust/gate/programs/$GATE_AREA/Cargo.toml" ] || GATE_AREA=
  [ -n "$GATE_AREA" ] || return 0
  BIN="$TARGET/tool/karo-gate-$GATE_AREA"; PKG=(-p "karo_gate_program_$GATE_AREA" --bin "karo-gate-$GATE_AREA") TAG=.$GATE_AREA
  SOURCES_OF=rust/gate/programs/$GATE_AREA
}
# sources_all: SOURCES made whole by the manifests, for karo-gate and its areas' programs, where a step is to read them. NOT ASKED OF A CALL
# THAT RUNS A KEPT BUILD, as most do: the walk of every gate crate's manifest was a sixth of its time (535 T09)
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
SOURCES_OF=
sources_all() {
  local of=$SOURCES_OF p
  [ -n "$of" ] || return 0
  SOURCES_OF=
  declare -F tools_closure > /dev/null || . "$HERE/../hooks/lib/tool-source.sh"
  tools_closure "$TREE" "$of"
  if [ "$of" != rust/gate ]; then tools_outside "$TREE"; SOURCES=("${TOOLS_PATHS[@]}" "${TOOLS_OUTSIDE[@]}"); return 0; fi
  for p in "${TOOLS_PATHS[@]}"; do case $p/ in "$TREE"/rust/gate/*|"$TREE"/rust/guard/*) ;; *) SOURCES+=("$p") ;; esac; done
}
if [ "$BIN" = "$TARGET/tool/karo-gate" ]; then
  whole=
  # the fresh karo-gate a run names answers every verb itself: hooks-test's (`KARO_GATE_FRESH_ALL`, the Makefile's), or a kept shared
  # build the arms below exported; a tree's own karo-gate a guard names after its first ask (`karo_os::tool`'s `GATE_FRESH`) does
  # not, since an area's program, not it, was what that ask built
  # A call that asked for the tree's own build is handed none: the lane's runner starts every builder with develop's karo-gate named
  # here, and an own build of one check compiled the whole gate, 70 crates, for it (S134)
  case ${KARO_GATE_FRESH:-} in
    "${KARO_TOOLS_DIR:-$real/.cache/l7r-tools}"/good*/karo-gate) [ -x "$KARO_GATE_FRESH" ] && [ -z "${KARO_GATE_OWN_BUILD:-}" ] && whole=1 ;;
    */karo-gate) [ -n "${KARO_GATE_FRESH_ALL:-}" ] && [ -x "$KARO_GATE_FRESH" ] && whole=1 ;;
  esac
  [ -n "$whole" ] || gate_area "${1:-}"
fi
# GUARD_EDIT_OK: S2822 - the packages outside rust/gate and rust/guard that the gate's crates build on, among its sources; no refusal changed
# (read from the manifests, some 10 ms: unnamed, an edit of one ran the binary there was)
[ "$BIN" != "$TARGET/tool/karo-gate" ] || SOURCES_OF=rust/gate
# the run's fresh binary (`KARO_GATE_FRESH`) in a builder's tree is its cheap one, below
[ "${KARO_GATE_FRESH:-}" != "$TARGET/cheap/${BIN##*/}" ] || BIN=$KARO_GATE_FRESH
# gate_like: true for karo-gate and its areas' programs
gate_like() { [ "$SHARED" = karo-gate ]; }
# run_shared <word>...: TOOLS_BIN run for this tree, or named for a print-fresh call
run_shared() {
  [ -n "${KARO_GATE_PRINT_FRESH:-}" ] && { printf '%s\n' "$TOOLS_BIN" ${TOOLS_OWED:+owed}; exit 0; }
  KARO_GATE_BUILD=; [ -r "$TOOLS_BIN.build.json" ] && KARO_GATE_BUILD=$(< "$TOOLS_BIN.build.json")
  export KARO_GATE_BUILD KARO_GATE_TREE="$TREE" KARO_GATE_STARTED="$TOOLS_BIN"
  [ -n "${match:-}" ] || named "$TOOLS_BIN"
  started; exec "$TOOLS_BIN" "$@"
}
# A SCRATCH TREE OF THE TOOLS NEVER COMPILES (494 T70): a tree named `karo-*` under a git directory (a filing's
# `.git/karo-file-staged-<pid>`, a landing's `<its git directory>/karo-rows-filed`) is made and removed inside one command, so it has no
# build and is owed none. Its `karo-gate` and `karo-rust` are the build that started the command (`KARO_GATE_STARTED`, named at every exec
# below), else the kept good build, run as they stand; with none the call is refused, and a merge driver
# so refused leaves git its conflict. WHY: on 2026-12-19 a filing's `git merge-tree` ran a merge driver there, which
# built the whole gate from nothing: 08:17Z to 08:31Z, a 2 GB target, a build slot six builders waited for.
case $TREE in */.git/*) case ${TREE##*/}:$SHARED in karo-*:karo-gate|karo-*:karo-rust)
  . "$HERE/../hooks/lib/tool-source.sh"
  name=$SHARED from=
  tools_at "$real"; tools_clone_of "$TREE"; tools_use "$TOOLS_CLONE" "$name"
  for b in "${KARO_GATE_STARTED:+${KARO_GATE_STARTED%/*}/$name}" "$TOOLS_BIN"; do
    [ -x "$b" ] && { from=$b; break; }
  done
  if [ -z "$from" ]; then
    echo "karo-gate: no build of $name to run in the scratch tree $TREE, which never compiles one (494 T70): $TOOLS_CLONE/scripts/gates/karo-gate.sh --version waits for develop's; then run the command again" >&2
    [ -n "$HOOK" ] && exit 75
    exit 1
  fi
  [ -n "${KARO_GATE_PRINT_FRESH:-}" ] && { printf '%s\n' "$from"; exit 0; }
  KARO_GATE_BUILD=; [ -r "$from.build.json" ] && KARO_GATE_BUILD=$(< "$from.build.json")
  export KARO_GATE_BUILD KARO_GATE_TREE="$TREE" KARO_GATE_STARTED="$from"
  exec "$from" "$@" ;;
esac ;; esac
# own_detached: this tree's own build of BIN started detached, where no compile holds the tool profile (cargo's `.cargo-lock`) and no
# detached build of it runs (489 T01); SAID, what it did
own_detached() {
  mkdir -p "$TARGET/tool" 2>/dev/null
  local kick="$TARGET/tool/.gate-detached.lock" log="$TARGET/tool/gate-detached.log"
  SAID="none started: a compile holds the tool profile"
  if flock -n "$TARGET/tool/.cargo-lock" true 2>/dev/null; then
    SAID="none started: a detached build of it runs"
    exec 8> "$kick"
    if flock -n 8; then
      # the build inherits fd 8 and so the lock, held to its end; its own launcher call, print-fresh, builds this tree's binary
      env -u KARO_GATE_STALE_OK -u KARO_GATE_NO_BUILD -u KARO_GATE_TOOLS -u KARO_GATE_FRESH KARO_GATE_PRINT_FRESH=1 \
        setsid bash "$HERE/${BASH_SOURCE[0]##*/}" ${FOLDER:+project "$FOLDER"} ${ENGINE:+"$ENGINE"} ${GATE_AREA:+"$GATE_VERB"} < /dev/null > /dev/null 2>> "$log" &
      SAID="a build of it started detached (pid $!, log $log)"
    fi
    exec 8>&-
  fi
}
# WHICH COPY RUNS: DEVELOP'S KEPT ONE (`tools_which`, ../hooks/lib/tool-source.sh, whose header says who still builds): `karo-gate` and
# `karo-rust` are compiled in one place, develop's refresh (464 T62), and a call in the coordinator's, promotion's check, a review, land, pages, light or
# paperwork tree or the main checkout, a hook's query (`KARO_GATE_HOOK`) and a runner's (`KARO_GATE_TOOLS=1`, set by the lane crate on its
# query, spawn and exec) in any tree run it, print-fresh among them. None of them compiles: with none kept a call waits for develop's
# refresh and with none after it is refused, and a hook's query is skipped (exit 75). KARO_GATE_OWN_BUILD=1 is the one way to
# the tree's own there, said and logged. KARO_GATE_STALE_OK and KARO_GATE_TOOLS are needed by no caller there and change nothing but the
# wait. The programs of `[kept-programs]` and a project's own are kept the same way, in a place of their own (`tools_side_build`). The drawing
# programs (`[engines]`) are engines: until S1416 each tree that runs them builds its own, an exception to the one place, and a
# light tree is refused them (497 T09, 501 T23). A call with the target or cargo seam and no `KARO_TOOLS_DIR` is a test's fixture.
# PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
# PROCESS: DECISION_RECORDED_WHERE_MADE.agreed_rule_carried_through
SEAM= TOOLS_OWED=; [ -n "${KARO_TOOLS_DIR:-}" ] || [ -z "${KARO_GATE_TARGET:-}${KARO_GATE_CARGO:-}" ] || SEAM=1
TOOLS_WHICH=own SIDE=; [ -z "$KEPT$FOLDER" ] || SIDE=1
if [ -z "$SEAM" ]; then
  declare -F tools_which > /dev/null || { [ -r "$HERE/../hooks/lib/tool-source.sh" ] && . "$HERE/../hooks/lib/tool-source.sh"; }
  case $SHARED in
    karo-gate|karo-rust|"${SIDE:+$SHARED}")
      ask=${KARO_GATE_OWN_BUILD:+own}; [ -z "${KARO_GATE_TOOLS:-}" ] || ask=tools; [ -z "$HOOK" ] || ask=hook
      wait=; [ -z "${KARO_GATE_PRINT_FRESH:-}" ] || [ "$ask" != tools ] || wait=wait
      [ -z "$SIDE" ] || wait=  # nothing waits for the refresh to run one it does not build
      [ -z "${KARO_GATE_TOOLS_AHEAD:-}" ] || [ -z "$wait" ] || wait=ahead  # promotion's query waits for no build
      tools_at "$real"; tools_which "$TREE" "$SHARED" "$ask" $wait ;;
    *) ! tools_light "$TREE" || { echo "karo-gate: refused - $SHARED is built in the tree that runs it, and ${TREE##*/} is a light tree, where nothing compiles; a Rust builder runs it - a task that needs it goes to one as docs/instructions/builder/light.md says (497 T09, 501 T23)" >&2; exit 1; } ;;
  esac
fi
# A BUILDER BUILDS NO TOOL ITS TASK DOES NOT CHANGE (`tools_spare_build`): the setting typed, exported or written in a script, and a
# print-fresh call, take a kept build as any call does, those of a suite told to judge this tree's code (KARO_SUITE_BUILD=own) too: it is
# told its programs are another code's and stamps nothing. OWN_BUILD_OK="<reason>" goes past it.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
SPARE=  # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
# ESCAPE RECORDED ELSEWHERE: OWN_BUILD_OK
if [ "$TOOLS_WHICH" = builder ] && [ -n "${KARO_GATE_OWN_BUILD:-}${KARO_GATE_PRINT_FRESH:-}" ] \
  && [ -z "${OWN_BUILD_OK:-}" ] && tools_spare_build "$TREE" "$SHARED" "$GATE_AREA" "$@"; then
  SPARE=1  # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
  [ -z "${KARO_GATE_OWN_BUILD:-}" ] || echo "karo-gate: KARO_GATE_OWN_BUILD is passed over: this task has not changed the code of ${BIN##*/}, so a kept build runs; make rust-test CRATE=<dir> tries a changed library" >&2
  unset KARO_GATE_OWN_BUILD
  # the search and browser programs are kept in a place of their own; where none is kept yet and develop holds the
  # program, its build is on its way and is waited for (S2470)
  if [ -n "$SIDE" ]; then
    tools_use "$TOOLS_CLONE" "$SHARED"; tools_develop "$TOOLS_CLONE"
    [ -n "$TOOLS_BIN$HOOK" ] || ! tools_side_owed "$TOOLS_CLONE" "$SHARED" "$TOOLS_WANT" || tools_kept_wait "$SHARED" || :
    [ -z "$TOOLS_BIN" ] || TOOLS_WHICH=kept
  fi
fi
if [ "$TOOLS_WHICH" = kept ]; then
  # a light tree and a paperwork one stand at older commits: the kept build their sources match goes first, the match kept in the
  # tree's target or, a paperwork tree having none, its own git directory
  match=
  tools_run
  if [ -n "$SIDE" ] || [ "$TOOLS_RUN" != "$TOOLS/good" ]; then :  # a build named as running is every such tree's
  elif tools_paper "$TREE"; then match="$TOOLS_PAPER/.tools-same.$SHARED$TAG"
  elif tools_light "$TREE"; then match="$TARGET/tool/.tools-same.$SHARED$TAG"; fi
  [ -z "$match" ] || sources_all
  use_kept() {
    [ -n "$match" ] && tools_same "$TREE" "$SHARED" "$match" "${SOURCES[@]}" "${GUARD_SRC[@]}" "$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml" \
      || { [ -z "$match" ] && [ -n "$TOOLS_BIN" ]; } || tools_use "$TOOLS_CLONE" "$SHARED"
    [ -n "$TOOLS_BIN" ]
  }
  if ! use_kept; then
    if [ -n "$HOOK" ]; then
      echo "karo-gate: no build of develop's $SHARED is kept, so this hook's query in ${TREE##*/} is skipped; develop's refresh makes it (489 T01)" >&2; exit 75
    fi
    # the binary there is, for a call that takes a stale one
    if [ -z "$match" ] && [ -n "${KARO_GATE_STALE_OK:-}" ] && [ -x "$BIN" ] && [ -z "${KARO_GATE_PRINT_FRESH:-}" ]; then TOOLS_BIN=$BIN
    elif [ -n "${KARO_GATE_NO_BUILD:-}" ]; then echo "karo-gate: not built, and KARO_GATE_NO_BUILD builds none" >&2; exit 1
    else tools_kept_wait "$SHARED" && use_kept || { tools_no_compile "$TREE" "$SHARED"; exit 1; }; fi
  fi
  # a run's first ask names the build by its own folder, which no later refresh rewrites, and the run's calls are handed it
  # (`make hooks-test`). AHEAD OF `tools_left`, which asks what the build that runs knows: a refresh that ended inside check-5229 was asked
  # in its place, knew `sync-plan`, and the older one handed on ran the sync suite red (r833)
  if [ -z "$match" ] && [ "$ask" != tools ] && [ "$TOOLS_BIN" != "$BIN" ]; then
    case ${KARO_GATE_FRESH:-} in "$TOOLS"/good*/"$SHARED") [ ! -x "$KARO_GATE_FRESH" ] || TOOLS_BIN=$KARO_GATE_FRESH ;; esac
    # GUARD_EDIT_OK: 534 T28 - a run's karo-rust is the one kept beside its karo-gate, the newest being other code than the run's; no refusal changed
    [ "$SHARED" != karo-rust ] || [ -z "${KARO_GATE_FRESH_ALL:-}" ] || case ${KARO_GATE_FRESH:-} in
      "$TOOLS"/good.*/karo-gate) [ ! -x "${KARO_GATE_FRESH%/*}/karo-rust" ] || TOOLS_BIN=${KARO_GATE_FRESH%/*}/karo-rust ;;
    esac
  fi
  # a command that copy does not know, in promotion's check tree, where nothing compiles: left to validation, no red
  [ -n "$HOOK$match${KARO_GATE_PRINT_FRESH:-}" ] || ! tools_left "$TREE" "$SHARED" "$@" || exit 0
  # GUARD_EDIT_OK: F532.T86 - a typed call of a verb the kept program lacks waits for the build that has it; no refusal changed
  [ -z "$FOLDER" ] || [ -n "$HOOK${KARO_GATE_PRINT_FRESH:-}${KARO_GATE_NO_BUILD:-}" ] || tools_side_verb "$TREE" "$SHARED" "$@"
  if [ -z "$match" ] && [ "$ask" != tools ] && [ "$TOOLS_BIN" != "$BIN" ]; then
    # a run's calls write the tree's sources as the read recorder's c-tree lines
    tools_first "${TOOLS_BIN%/*}/commit"; sha=$TOOLS_LINE
    [ -z "${KARO_GATE_PRINT_FRESH:-}" ] || [ ! -x "$TOOLS/good.$sha/$SHARED" ] || TOOLS_BIN=$TOOLS/good.$sha/$SHARED
    # said once a suite for each build and tree: every start wrote the same lines again
    said=; [ ! -d "${KARO_TEST_DEP_SAID:-}" ] || { said=$TREE/$SHARED$TAG; said=$KARO_TEST_DEP_SAID/${said//\//%}; }
    if [ -n "${KARO_TEST_DEP_LOG:-}" ] && [ -n "${KARO_GATE_FRESH:-}" ] && { [ -z "$said" ] || [ ! -e "$said" ]; }; then
      sources_all
      for p in "${SOURCES[@]}" "${GUARD_SRC[@]}" "$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml"; do
        printf '%s\tc-tree\t%s\n' "${KARO_TEST_DEP_FILE:-}" "$p"
      done >> "$KARO_TEST_DEP_LOG"
      [ -z "$said" ] || : > "$said"
    fi
    # hookrun.sh stamps no suite run on other code than the tree's (516)
    if tools_judging "$TREE" "$sha.$SHARED$TAG"; then
      sources_all
      if tools_unedited "$TREE" "$sha" "${SOURCES[@]}" "${GUARD_SRC[@]}"; then tools_same_said "$sha.$SHARED$TAG"; else tools_other "$TREE"; fi
    fi
    # DEVELOP'S COPY OLDER THAN THE DATA IT READS, where git can tell: said once a make, by no hook, runner or call that takes what there is
    case ${1:-} in layout|log|escape|json-field|--version) ;; *)
      [ -n "$SIDE$HOOK${KARO_GATE_STALE_OK:-}${KARO_GATE_NO_BUILD:-}${KARO_GATE_PRINT_FRESH:-}${KARO_GATE_KEPT_SAID:-}" ] || ! tools_behind "$TREE" "$SHARED" "${1:-}" "$TARGET/tool" \
        || echo "karo-gate: develop's $SHARED, ${sha:0:10}, runs this; ${TREE##*/} is ahead of it in $TOOLS_CRATE or what that builds on, so it may misread data written for the newer code, until develop takes that$(tools_never "$TREE" || echo "; KARO_GATE_OWN_BUILD=1 builds and runs the tree's own")" >&2 ;;
    esac
  fi
  if [ -z "$HOOK$match${KARO_GATE_PRINT_FRESH:-}" ]; then
    # the failed build's one line, said once by the next call that runs the tools (not by a runner's query, whose stderr is kept)
    [ ! -e "$TOOLS/notice" ] || { cat "$TOOLS/notice" >&2; rm -f "$TOOLS/notice"; }
    [ -n "$SIDE" ] || export KARO_GATE_FRESH="$TOOLS_BIN"
  fi
  run_shared "$@"
fi
# from here on the tree's own build is looked at, or made: each step that reads the sources asks for them (`sources_all`), and a call handed the run's build has none
if [ -n "${TOOLS_ASKED:-}" ]; then
  echo "karo-gate: KARO_GATE_OWN_BUILD=1: ${TREE##*/} builds and runs its own ${BIN##*/}, not develop's kept copy; logged as own-build in the guard log" >&2
  [ ! -r "$HERE/../hooks/lib/guardlog.sh" ] || ( unset KARO_GATE_OWN_BUILD KARO_GATE_PRINT_FRESH KARO_GATE_FRESH; INPUT=; . "$HERE/../hooks/lib/guardlog.sh"
    guard_log karo-gate own-build "KARO_GATE_OWN_BUILD=1 in $TREE: ${BIN##*/} $*" own-build )
fi
# this tree's own build from here on: a folder it does not have yet is made on the external drive (S2911)
# GUARD_EDIT_OK: S2911 - where a new build folder stands; no refusal changed
[ -d "$TARGET" ] || { [ -r "$HERE/../hooks/lib/build-folder.sh" ] && . "$HERE/../hooks/lib/build-folder.sh" && build_folder "$TREE" "$TARGET"; }
cargo=${KARO_GATE_CARGO:-}
[ -n "$cargo" ] || { [ -x "$real/.cargo/bin/cargo" ] && cargo="$real/.cargo/bin/cargo" || cargo=cargo; }
# THE BUILD'S ID (feature 451 T197): HEAD and each uncommitted file the binary is built from at its blob ("deleted" where gone),
# written beside it, so an answer it records says what judged it - this tree holds other builders' uncommitted code
build_id() {
  local p n=0 d line said head= sep= in=() dirty=() live=() ids=()
  # git asked of a path outside the tree answers for none: a project's program is built on crates of the running build too
  for p in "${SOURCES[@]}" "${GUARD_SRC[@]}"; do case $p in "$TREE"/*) in+=("$p") ;; esac; done
  # ONE ASK OF GIT FOR HEAD AND THE FILES, one for all their blobs, and the rest in this shell: a build's start ran ten programs here (535 T42)
  # PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
  while IFS= read -r line; do
    case $line in
      '# branch.oid '*) head=${line##* }; [ "$head" != '(initial)' ] || head=; continue ;;
      '1 '*) IFS=' ' read -r _ _ _ _ _ _ _ _ p <<< "$line" ;;
      '2 '*) IFS=' ' read -r _ _ _ _ _ _ _ _ _ p <<< "$line"; p=${p%%$'\t'*} ;;
      'u '*) IFS=' ' read -r _ _ _ _ _ _ _ _ _ _ p <<< "$line" ;;
      '? '*) p=${line#'? '} ;;
      *) continue ;;
    esac
    dirty+=("$p"); [ ! -f "$TREE/$p" ] || live+=("$TREE/$p")
  done < <(git -C "$TREE" -c core.quotePath=false status --porcelain=v2 --branch --no-ahead-behind -uall -- "${in[@]}" "$TREE/rust/Cargo.toml" \
    "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml" 2>/dev/null)
  [ "${#live[@]}" -eq 0 ] || mapfile -t ids < <(printf '%s\n' "${live[@]}" | git -C "$TREE" hash-object --stdin-paths)
  # one gone since git named it ended that answer early: each is asked alone
  [ "${#ids[@]}" -eq "${#live[@]}" ] || { ids=(); for p in "${live[@]}"; do ids+=("$(git -C "$TREE" hash-object -- "$p")"); done; }
  said="{\"commit\": \"$head\", \"dirty\": {"
  for p in "${dirty[@]}"; do
    d=deleted; [ "$TREE/$p" != "${live[n]:-}" ] || { d=${ids[n]}; n=$((n + 1)); }
    p=${p//\\/\\\\}; said+="$sep\"${p//\"/\\\"}\": \"$d\""; sep=', '
  done
  printf '%s}}' "$said" > "$BIN.build.json"
  # AN ID TOO LONG FOR THE ENVIRONMENT (477 T580): Linux holds one variable to 128 KiB, and `KARO_GATE_BUILD` past it fails every
  # run's exec ("Argument list too long"; the comment-form sweep's 2,905 uncommitted files wrote 252,149 bytes). Past 100,000 bytes
  # the files are named as one entry, their count and the full id's digest - a path no commit holds, so an answer this build
  # records is always read as mixed and owed again at a landing, never trusted (`KARO_GATE_BUILD_CAP`, the bytes, a suite's alone)
  local LC_ALL=C  # a length in bytes
  # PROCESS: GUESS
  if [ $((${#said} + 2)) -gt "${KARO_GATE_BUILD_CAP:-100000}" ]; then
    d=$(git hash-object -- "$BIN.build.json")
    printf '{"commit": "%s", "dirty": {"(%s uncommitted files, too many to name)": "%s"}}' "$head" "${#dirty[@]}" "$d" > "$BIN.build.json"
  fi
}
# every source the binary builds from: the guard crate's too, which most build on - before T93 a guard edit left `karo-gate` stale
# - one find, where a bash glob walk of the same 835 paths cost about 1.5 ms more a call (feature 449,
# observed 2026-11-12); it also sees dot files, which the glob skipped, so it errs toward a rebuild
# A FILE THE BINARY WAS NOT BUILT FROM OWES NO BUILD (489 T63): where the walk finds a path newer, cargo's own list of the binary's
# sources (`<binary>.d`) is asked against its last green build's start (`build_slot_tell`, which looks at the lockfile, the toolchain
# and what the manifests and cargo's configuration say too: a comment in one owes no build, S161). WHY: 70 of 251 builders' tool builds had nothing to compile - a test, a guide or a
# guard source outside the binary was newer - and stood 3,181 s in line for a build slot (docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-18/489-t62-tool-builds/results.md).
# The walk stays first: it is the cheaper look (21 ms against the list's 78, medians of 20 on a busy machine, 2026-12-19). A binary the
# list clears is given its id again and the time of this look, as cargo's empty build gave them, so the next call's walk is clean. A
# list that cannot tell, or that names another tree's sources (two trees of one name share a target), owes the build.
# `look`: whether a source moved since the build, one put back at a time from before it made new and seen (S1880, `lib/put-back.sh`)
look() {
  sources_all
  . "$HERE/../hooks/lib/put-back.sh"
  sources_moved "$TREE" "$BIN" "${SOURCES[@]}" "${GUARD_SRC[@]}" "$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml"
}
# WITH NO BINARY IT IS STALE, AND NOTHING IS LOOKED AT (S1975): the look's list of directories (S1889) is written where a build begins,
# below. A builder's tree runs a kept build and has none of its own, so each start of this launcher there walked the sources twice and
# wrote a list no build would read: 1,208 of them in one run of test-review-gate.sh.
stale() {
  local us line
  [ -x "$BIN" ] || return 0
  look; [ $? -eq 0 ] || return 1
  [ -r "$BIN.d" ] && read -r line < "$BIN.d" && [[ " ${line#*: }" == *" $TREE/"* ]] || return 0
  declare -F build_slot_take > /dev/null || . "$HERE/../hooks/lib/build-slot.sh"
  # a hundredth of a second early, as a build's start is stamped: a file written from here on reads newer
  us=$((${EPOCHREALTIME/[.,]/} - 10000))
  HOME=$real build_slot_tell "$BIN.began" "$TREE" "" "$BIN"
  [ "$BUILD_SLOT_TOLD" = none ] || return 0
  build_id
  touch -d "@$((us / 1000000)).$(printf %06d $((us % 1000000)))" "$BIN"
  return 1
}
# KARO_GATE_STALE_OK=1 runs a binary there is, stale or not (`as_it_stands`), and builds none (449 T129): the Makefile's parse-time goals line
# records a make's goals on every make, and a build there would put the release karo-gate's rebuild back in front of `make rust-test`
# after a gate-crate edit, which T93 took out of that loop; a stale binary writes the same line. With no binary it builds as before.
# KARO_GATE_NO_BUILD=1 builds none even where there is no binary, and exits 1 (feature 449 T143): `guard_log` runs `log guard` from
# `karo-guard.sh`'s no-binary path, inside a hook's timeout, where a build of the gate from nothing is the wait a hook must never take.
# GUARD_EDIT_OK: feature 449 T205 - THE RUN'S FRESH BINARY: `make hooks-test` asks once, before its fan-out, which binary is fresh
# (KARO_GATE_PRINT_FRESH=1 prints it, below) and exports it as KARO_GATE_FRESH; a call whose $BIN is that binary skips the walk of
# its sources. The walk was most of the suites' system time: sync-with-main's run called this launcher 689 times, each walk
# about 1,400 paths, every path a line of the read recorder's log (975,624 of its 1,260,877 lines, 2026-11-19). Under the
# recorder the walk is also what ties a suite to the Rust sources, so the call writes those roots to its log as `c-tree`
# lines, which tests/hooks/hookrun.sh expands to every path under them before `trace stamp`, as the walk recorded them.
# Another binary - a variant (rust, a program of `[kept-programs]`, an engine) or another target - walks as before.
# THE SHARED BUILD NAMED FRESH (feature 461 T215): where this tree's sources matched a kept good build at the run's start, print-fresh
# (below) names that build (`<tools>/good.<sha>/<name>`, a path a later refresh never rewrites) and a call handed it runs it the
# same way, unwalked, its roots written as c-tree lines - a lane's or check tree's make done built its own karo-gate here before
# (about 44 s, measured 2026-11-29).
# NOT FOR A SEAM'S CALL (461 T221): a call with the target or cargo seam and no `KARO_TOOLS_DIR` is a test's fixture, and the run's
# exported shared build reached it here - its own binary unbuilt, its fake cargo never called, its refusals answered by develop's
# gate (test-karo-gate.1.sh: 37 of 85 checks red under make hooks-test, 2026-11-30) - the one arm of the redirect without the seam
# rule the two above carry. A real call names no seam, so it is not touched.
RUN=$BIN
# run_it <word>...: RUN, the build chosen, run - or, for a print-fresh call, named
run_it() {
  KARO_GATE_BUILD=
  [ -r "$RUN.build.json" ] && KARO_GATE_BUILD=$(< "$RUN.build.json")
  export KARO_GATE_BUILD  # empty for a binary built before T197: it records no build
  # GUARD_EDIT_OK: feature 449 T205 - KARO_GATE_PRINT_FRESH=1: the binary, built above when stale, printed where it is now fresh
  # (exit 1 where it is not: a failed build, or STALE_OK's stale binary), for `make hooks-test` to export as KARO_GATE_FRESH
  # A build that `make hooks-test` named for its whole run is named again and not judged anew, as its other calls run it (r839): `rust-changed`, which
  # promotion-fix runs beside the suites, gives files a new time as it asks a red test again, and two suites were handed an empty name
  # GUARD_EDIT_OK: r839 - which build a suite run names; no refusal changed
  if [ -n "${KARO_GATE_PRINT_FRESH:-}" ]; then
    [ "$RUN" = "$BIN" ] && { [ -z "${KARO_GATE_FRESH_ALL:-}" ] || [ "${KARO_GATE_FRESH:-}" != "$RUN" ]; } && stale && exit 1
    printf '%s\n' "$RUN"; exit 0
  fi
  export KARO_GATE_TREE="$TREE"  # the gate's own tree (closing list, review state), which a fixture repository it runs in lacks
  export KARO_GATE_STARTED="$RUN"
  named "$RUN"
  started; exec "$RUN" "$@"
}
case ${KARO_GATE_FRESH:-} in
  "${KARO_TOOLS_DIR:-$real/.cache/l7r-tools}"/good.*/"${BIN##*/}")
    [ -z "${KARO_GATE_OWN_BUILD:-}${KARO_GATE_AS_BUILT:-}" ] && { [ "$BIN" = "$TARGET/tool/karo-gate" ] || [ "$SHARED" = karo-rust ]; } && [ -x "$KARO_GATE_FRESH" ] \
      && { [ -n "${KARO_TOOLS_DIR:-}" ] || [ -z "${KARO_GATE_TARGET:-}${KARO_GATE_CARGO:-}" ]; } && RUN=$KARO_GATE_FRESH ;;
esac
# KARO_GATE_AS_BUILT=1 runs a build there is, waiting for none and making none: the tree's own where it is current, else the newest kept
# build its HEAD holds, else develop's good build, else the tree's own, stale. Only a tree with none of them builds, as any call does.
# It is `make builder-checks`' ask for the checks that compile nothing. They stood minutes behind a shared build of the tools, or made
# the tree's own, to answer in seconds; a rule of theirs the tree itself edits is judged at promotion.
# So does KARO_GATE_STALE_OK in a tree with no binary: every make's first line in a new tree compiled one to log its goals (516). And in
# one whose own is stale and older than the kept build (S1974): b7's was four days old and looked for two ledgers where they had been, so a
# merge driver fell back to git's union, which wrote a row twice. An own build made since the kept one was laid (its `commit` file's time: a
# program linked from an older build keeps that one's) may hold the tree's edits, and runs as before, no source walked.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
as_it_stands() {
  [ -z "${KARO_GATE_AS_BUILT:-}" ] || return 0
  [ -n "${KARO_GATE_STALE_OK:-}" ] && [ -z "${KARO_GATE_PRINT_FRESH:-}" ] || return 1
  [ ! -x "$BIN" ] || [ "${KARO_TOOLS_DIR:-$real/.cache/l7r-tools}/good/commit" -nt "$BIN" ]
}
if as_it_stands && [ "$RUN" = "$BIN" ] && { gate_like || [ "$SHARED" = karo-rust ]; } \
  && { [ -n "${KARO_TOOLS_DIR:-}" ] || [ -z "${KARO_GATE_TARGET:-}${KARO_GATE_CARGO:-}" ]; } && stale; then
  . "$HERE/../hooks/lib/tool-source.sh"
  tools_at "$real"; tools_clone_of "$TREE"
  # a builder's own is its cheap one, of the verb's area (below), which a run that names develop's karo-gate has not asked for yet; in a
  # subshell, so that where it is not current this call goes on as it was
  TOOLS_BIN=$([ "$BIN" != "$TARGET/tool/karo-gate" ] || { gate_area "${1:-}"; sources_all; }
    BIN="$TARGET/cheap/${BIN##*/}"; [ ! -x "$BIN" ] || stale || printf '%s' "$BIN")
  if [ -n "$TOOLS_BIN" ]; then :
  elif [ -n "$TOOLS_CLONE" ]; then tools_newest "$TREE" "$SHARED" "$TOOLS_CLONE" || tools_use "$TOOLS_CLONE" "$SHARED"
    # the kept build nearest HEAD may be older than the tree's own, though develop's last is not
    [ -n "${KARO_GATE_AS_BUILT:-}" ] || [ ! -x "$BIN" ] || [ "${TOOLS_BIN%/*}/commit" -nt "$BIN" ] || TOOLS_BIN=
  fi
  if [ -n "$TOOLS_BIN" ]; then
    [ -n "${KARO_GATE_PRINT_FRESH:-}" ] && { printf '%s\n' "$TOOLS_BIN"; exit 0; }
    KARO_GATE_BUILD=$(cat "$TOOLS_BIN.build.json" 2>/dev/null)
    export KARO_GATE_BUILD KARO_GATE_TREE="$TREE" KARO_GATE_STARTED="$TOOLS_BIN"
    started; exec "$TOOLS_BIN" "$@"
  fi
  KARO_GATE_STALE_OK=1  # PROCESS: NONE - the arm below that runs a stale build, taken
fi
if [ -n "${KARO_GATE_FRESH:-}" ] && [ "$KARO_GATE_FRESH" = "$RUN" ] && [ -x "$RUN" ]; then
  if [ -n "${KARO_TEST_DEP_LOG:-}" ]; then
    sources_all
    for p in "${SOURCES[@]}" "${GUARD_SRC[@]}" "$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml"; do
      printf '%s\tc-tree\t%s\n' "${KARO_TEST_DEP_FILE:-}" "$p"
    done >> "$KARO_TEST_DEP_LOG"
  fi
elif [ -n "${KARO_GATE_STALE_OK:-}" ] && [ -x "$BIN" ]; then
  :
elif [ -n "${KARO_GATE_NO_BUILD:-}" ] && [ ! -x "$BIN" ] && [ -z "$HOOK" ]; then
  echo "karo-gate: not built, and KARO_GATE_NO_BUILD builds none" >&2; exit 1
elif stale; then
  sources_all
  # A SHELL SUITE'S CALL RUNS A KEPT BUILD (516, `../hooks/lib/suite-build.sh`), before any wait for a shared one below
  if [ -z "${KARO_GATE_OWN_BUILD:-}" ] && [ -r "$HERE/../hooks/lib/suite-build.sh" ]; then
    . "$HERE/../hooks/lib/suite-build.sh"
    SUITE_WORDS=("$@"); suite_kept "$TREE" "$SHARED" "$TARGET/tool/.suite.$SHARED$TAG" "${KARO_TOOLS_DIR:-}${KARO_GATE_TARGET:-}${KARO_GATE_CARGO:-}" \
      "${SOURCES[@]}" "${GUARD_SRC[@]}" "$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml" && { RUN=$SUITE_BIN; run_it "$@"; }
  fi
  # A TREE THAT DID NOT EDIT THE TOOLS RUNS THEIR SHARED BUILD (feature 461 T213): a builder's tree whose sources of
  # this binary (the walk's, above) equal a kept good build's commit - most trees, at each handout, carry and hand-in - would build
  # the same program again: those builds were 43.8% of the machine's compiler looks (T207's census, 2026-11-29). Asked only here,
  # where it would else build, and only where the tree-own rule above did not already send it to the tools; a tree that edits a tool
  # source differs, and still tests its own build. The seams build as before. The compare's price and its kept answer: `tools_same`
  # in `../hooks/lib/tool-source.sh`.
  # A PRINT-FRESH CALL (hooks-test's naming of the run's build) asks too and names the match (461 T215): its keys and the recorder's
  # c-tree lines are this tree's sources, whichever build of them runs.
  if { gate_like || [ "$SHARED" = karo-rust ]; } \
    && { [ -n "${KARO_TOOLS_DIR:-}" ] || [ -z "${KARO_GATE_TARGET:-}${KARO_GATE_CARGO:-}" ]; }; then
    . "$HERE/../hooks/lib/tool-source.sh"
    tools_at "$real"; tools_clone_of "$TREE"
    if [ -n "$TOOLS_CLONE" ] && [ "$TREE" != "$TOOLS_CLONE" ]; then
      tools_first "$TOOLS/on"
      from=("${SOURCES[@]}" "${GUARD_SRC[@]}" "$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml")
      same() { tools_same "$TREE" "$SHARED" "$TARGET/tool/.tools-same.$SHARED$TAG" "${from[@]}"; }
      # a tree standing at develop, its tools unedited, waits for the shared build where it is not made yet (489 T67); a hook's query
      # waits for none (489 T01, below). The last look is for a build made since the first, whose making the wait finds owed no more (489 T66)
      # A TREE AT STAGING BUILDS WHAT IT RUNS, at once: no build of that tip is made ahead of it, and the store hands its own on
      joined() { tools_develop_wait "$TOOLS_CLONE" "$TREE" "${from[@]}"; same; }
      # A BUILDER'S EDIT OF A CRATE karo-rust ONLY BUILDS ON (489 T66, `tools_beside`): its develop commit's kept karo-rust runs, and one
      # line says whose build judges - said once a make where the recipe sets `KARO_GATE_KEPT_SAID`, and handed to the program, which
      # repeats it under a refusal (`rust/gate/crates/core/src/own_tool.rs`). `KARO_GATE_OWN_BUILD=1` builds and runs the tree's own. A
      # print-fresh call names the tree's own: what a suite is to test. No KARO_GATE_FRESH is handed on: a later call asks again, so an
      # edit made meanwhile is seen.
      # NOR DOES ANY OTHER EDIT, OF ANY TOOL (`tools_kept_any`): the nearest kept build runs, its line saying so, but for a command or
      # flag the tool's own code adds. A suite is to test an edit of that code, so its call builds.
      # A COMMAND WHOSE CRATES THE BUILDER DID NOT EDIT (489 T64, `tools_command_same`) goes before it: a kept build that holds them
      # runs, nothing said, being the same code. Both kept answers are asked before any compare, or each call would hold every kept
      # build's sources against the tree again; no KARO_GATE_FRESH here either, another command's crates being perhaps the edited ones.
      # A PAPERWORK COMMAND (489 T65, `tools_paperwork`) takes the same rule for `karo-gate`: its own are the crates it lives in and the
      # dispatch; an edit beneath them no longer rebuilds the whole gate to answer it.
      own=("$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml") stamp=
      cmd=${1:-} how= own_way= words=("${@:2}")
      if [ "$SHARED" = karo-rust ]; then
        stamp="$TARGET/tool/.tools-same.beside-karo-rust"; own+=("${SOURCES[@]}")
        kept=("karo-rust is" "the crates it builds on (the checks it runs compile them)" T66)
      elif tools_paperwork "$@"; then
        stamp="$TARGET/tool/.tools-closure.karo-gate.beside-${TOOLS_OWN[0]##*/}"
        own+=("${TOOLS_OWN[@]/#/$TREE/}" "$TREE/rust/gate/src" "$TREE/rust/gate/Cargo.toml")
        kept=("this command runs" "the crates it builds on" T65)
      fi
      [ -z "${SUITE_RUN:-}" ] || stamp=  # a suite is to test those edits (516)
      # karo-rust's commands are all one crate's, made of fewer paths than `same` compares: a tree that fails `mine` fails `same`, so it is asked
      # `mine` alone. Both were asked of every edited tree, 0.6 s each at a load of 36 (S3235)
      narrower() { [ "$SHARED" = karo-rust ] && [ -n "$any" ] && [ -e "$TREE/rust/gate/crates/rustc/Cargo.toml" ]; }
      mine() { tools_command_same "$TREE" "$SHARED" "$cmd" "$TARGET/tool" "$@"; }
      # knows: true where the kept answer, `any`, was given of this command's words too: its fourth line is the key, or for karo-rust every word it has
      # been asked of, a new one asked of that build now (`tools_unknown`) and added at the answer's own time
      knows() {
        local sha had w new=
        { read -r sha; read -r had; read -r had; IFS= read -r had; } < "$any"
        narrower || { [ "$had" = "$key" ]; return; }
        for w in $key; do case "$had" in *" $w "*) ;; *) new+=" $w " ;; esac; done
        [ -n "$new" ] || return 0
        ! tools_unknown "$TREE" "$sha" "$SHARED" "$cmd" "${words[@]}" || return 1
        sed "4s/\$/$new/" "$any" > "$any.$$.w" && touch -r "$any" "$any.$$.w" && mv -f "$any.$$.w" "$any"
      }
      # mended: true where the tree holds work of its own on what karo-rust's crates are made of, tests and notes apart; `code`, whether on its own code
      code=
      mended() {
        if tools_code_edited "$TREE" "$SHARED"; then code=1; return 0; fi
        code=0; tools_own_work "$TREE" "${own[@]}" ':(exclude)*tests*' ':(exclude)*.md'
      }
      # WHY NO KEPT BUILD RAN (499 T84): the build's Phase line names it as `kept_why` - the tools off for this clone, the tree's own
      # build asked, a command with no kept-build rule, or `tools_beside`'s own TOOLS_BESIDE_WHY - so `make tool-builds` classes it
      TOOLS_BESIDE_WHY=; [ -n "$stamp" ] || TOOLS_BESIDE_WHY="no kept-build rule"
      fresh=${KARO_GATE_PRINT_FRESH:-}; [ -z "$SPARE" ] || fresh=
      [ -n "${KARO_GATE_OWN_BUILD:-}$fresh" ] && TOOLS_BESIDE_WHY="own build asked"
      [ "$TOOLS_LINE" = "$TOOLS_CLONE" ] || TOOLS_BESIDE_WHY="tools off"
      if [ "$TOOLS_LINE" = "$TOOLS_CLONE" ] && [ -z "${KARO_GATE_OWN_BUILD:-}$fresh" ]; then
        # THE LAST ANSWER OF ALL IS KEPT TOO, a stamp a command line: the compares before it took 0.8 to 1.6 s a call (load 60, 2026-12-23).
        # It stands while no source, HEAD or kept build moved. The key is what `tools_kept_any` reads of the words
        # karo-rust's commands are one crate's (`narrower`), so one stamp answers them all, of the paths it is built from alone: a stamp a command
        # line had `make rust-test` compare the tree again for each set of its flags, and for an edit of a guard (S3562)
        any= key= at=("${from[@]}")
        if [ -z "${SUITE_RUN:-}" ] && tools_builder_tree "$TREE"; then
          key="$cmd ${2:-}"; for w in "${@:3}"; do case $w in --*) key+=" ${w%%=*}" ;; esac; done
          any=${key//[!A-Za-z0-9]/_}; any="$TARGET/tool/.tools-any.$SHARED$TAG.${any:0:120}"
          if narrower; then
            any="$TARGET/tool/.tools-any.$SHARED" key= at=("${own[@]}" "$TREE/rust/guard/shared")
            # (the words `tools_unknown` looks for: every flag, and the first two words)
            n=0; for w in "$@"; do n=$((n + 1)); case $w in --*) w=${w%%=*} ;; *) [ "$n" -le 2 ] || continue ;; esac; [[ ! $w =~ ^[a-z-]+$ ]] || key+=" $w "; done
          fi
          if [ -r "$any" ] && ! [ "$TOOLS" -nt "$any" ] && knows && tools_beside_kept "$TREE" "$SHARED" "$any" "${at[@]}"; then how=any own_way=$(sed -n 5p "$any") any=
          else mkdir -p "$TARGET/tool" && : > "$any.$$"; fi
        fi
        if [ -n "$how" ]; then :
        elif mine kept; then how=mine
        elif [ -n "$stamp" ] && tools_beside_kept "$TREE" "$SHARED" "$stamp" "${own[@]}"; then how=beside
        # WORK OF THE TREE'S OWN ON karo-rust'S CODE IS IN NO KEPT BUILD, each being a commit of develop's: none is compared with the tree. The
        # compares were most of a start after an edit, 4 of its 5 s at a load of 55 (S3562)
        elif narrower && mended && tools_kept_any "$TREE" "$SHARED" "$TOOLS_CLONE" "$@"; then how=any
        elif ! narrower && same; then :
        elif mine; then how=mine
        elif [ -n "$stamp" ] && tools_beside "$TREE" "$SHARED" "$stamp" "${own[@]}" -- "${SOURCES[@]}" "${GUARD_SRC[@]}"; then how=beside
        elif { [ -z "${SUITE_RUN:-}" ] || { [ -z "${OWN_BUILD_OK:-}" ] && tools_spare_build "$TREE" "$SHARED" "$GATE_AREA" "$@"; }; } && tools_kept_any "$TREE" "$SHARED" "$TOOLS_CLONE" "$@"; then how=any; fi
        # the setting is named only to a task that changed the tool's code: to any other it is refused. A command whose own crates the task
        # left alone has no use for it
        [ "$how" != any ] || [ -z "${any:-${SUITE_RUN:-}}" ] || [ "$code" = 0 ] || { [ -z "$code" ] && ! tools_code_edited "$TREE" "$SHARED" "$GATE_AREA" "$@"; } || own_way="; KARO_GATE_OWN_BUILD=1 builds and runs the tree's own"
        if [ -n "$any" ]; then
          # (written into the file made before the compares, so an edit made during them is newer than its time)
          if [ "$how" = any ]; then
            touch -r "$any.$$" "$any.$$.t"; sha=${TOOLS_BIN%/*}
            printf '%s\n%s\n\n%s\n%s\n' "${sha##*/good.}" "$(git -C "$TREE" rev-parse HEAD)" "$key" "$own_way" > "$any.$$"; touch -r "$any.$$.t" "$any.$$"; mv -f "$any.$$" "$any"
          fi
          rm -f "$any.$$" "$any.$$.t"
        fi
      fi
      # a suite handed another code's program is to stamp nothing
      [ "$how" != any ] || ! tools_judging "$TREE" || [ -z "${SUITE_RUN:-}${KARO_GATE_PRINT_FRESH:-}" ] || { sha=${TOOLS_BIN%/*}; tools_first "$sha/commit"; tools_unedited "$TREE" "$TOOLS_LINE" "${from[@]}"; } || tools_other "$TREE"
      if [ -n "$how" ] && [ -n "${KARO_GATE_PRINT_FRESH:-}" ]; then printf '%s\n' "$TOOLS_BIN"; exit 0; fi
      if [ "$how" = mine ]; then
        KARO_GATE_BUILD=$(cat "$TOOLS_BIN.build.json" 2>/dev/null)
        export KARO_GATE_BUILD KARO_GATE_TREE="$TREE"
        export KARO_GATE_STARTED="$TOOLS_BIN"
        # (karo-rust's match is of all its commands, so a later call is handed it, as `same`'s is)
        [ "$SHARED" != karo-rust ] || export KARO_GATE_FRESH="$TOOLS_BIN"
        started; exec "$TOOLS_BIN" "$@"
      elif [ -n "$how" ]; then
        KARO_GATE_BUILD=$(cat "$TOOLS_BIN.build.json" 2>/dev/null); sha=${TOOLS_BIN%/*}; sha=${sha##*/good.}
        older=; [ -n "${TOOLS_OLDER:-}" ] && older=" (of an older commit than this tree's ${TOOLS_OLDER:0:10}, its own crates the same)"
        [ "$how" = any ] || KARO_GATE_KEPT="karo-gate: ${kept[0]} develop's kept build, ${sha:0:10}$older, without this tree's edits of ${kept[1]} (489 ${kept[2]})"
        [ "$how" = beside ] || KARO_GATE_KEPT="karo-gate: $SHARED is a kept build, ${sha:0:10}, without what this tree or its base changes in that program (its crates' own tests try the change)$own_way"
        [ -n "$HOOK${KARO_GATE_KEPT_SAID:-}" ] || printf '%s\n' "$KARO_GATE_KEPT" >&2
        export KARO_GATE_BUILD KARO_GATE_KEPT KARO_GATE_TREE="$TREE"
        export KARO_GATE_STARTED="$TOOLS_BIN"
        started; exec "$TOOLS_BIN" "$@"
      fi
      tools_first "$TOOLS/on"
      if [ "$TOOLS_LINE" = "$TOOLS_CLONE" ] \
        && { same || { [ -z "$HOOK" ] && joined; }; }; then
        [ -n "${KARO_GATE_PRINT_FRESH:-}" ] && { printf '%s\n' "$TOOLS_BIN"; exit 0; }
        KARO_GATE_BUILD=; [ -r "$TOOLS_BIN.build.json" ] && KARO_GATE_BUILD=$(cat "$TOOLS_BIN.build.json")
        export KARO_GATE_BUILD KARO_GATE_TREE="$TREE" KARO_GATE_FRESH="$TOOLS_BIN"
        export KARO_GATE_STARTED="$TOOLS_BIN"
        started; exec "$TOOLS_BIN" "$@"
      fi
    fi
  fi
  # A BUILD OF THE SAME CONTENT, WHICHEVER TREE MADE IT (497 T90, `../hooks/lib/tool-store.sh`): any of the six programs, copied into this
  # tree's own target, so it is this tree's build from here on. A test's fixture (a seam and no `KARO_TOOLS_DIR`) asks no store.
  # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.one_build_serves_all
  STORE_PLAIN=1  # PROCESS: NONE - the build below clears the compiler flags itself (`plain`)
  . "$HERE/../hooks/lib/tool-store.sh"
  ! tools_no_compile "$TREE" "$SHARED" || exit 1
  # no kept build answers and the tree is to build its own (a check it adds): its area's program, though a run named karo-gate (S134)
  if [ "$BIN" = "$TARGET/tool/karo-gate" ] && [ -z "${KARO_GATE_FRESH_ALL:-}" ]; then gate_area "${1:-}"; sources_all; RUN=$BIN; fi
  # A BUILDER'S OWN BUILD IS THE CHEAP ONE (the GM, 2026-12-23: "We should **definitely** not have builders use the same fast-running
  # slow-to-build version we all use for tools"): the dev profile, whose crates the tree's own test builds have mostly compiled
  # (`<target>/debug`), copied to `<target>/cheap/`, never `tool/`: so no store keeps it, and nothing that shares or adopts a build
  # looks there. The drawing programs keep the tool profile: a map's engine id is its binary's, and their run is the work.
  # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.builder_build_cheap
  CHEAP= PROFILE=tool OUT=tool
  # and so is that of a copy in a builder's scratch, a repository of its own or none, known by its task's name (S3793)
  if { gate_like || [ "$SHARED" = karo-rust ] || [ -n "$SIDE" ]; } \
    && { [[ $TREE/ =~ /([0-9]+-t|standalone-s|main-r)[0-9]+[^0-9] ]] || { [ -n "${TOOLS_CLONE:-}" ] && tools_builder_tree "$TREE"; }; }; then
    # THE TEST BUILD THAT STANDS IS WHAT IT IS MADE FROM (S134): `--examples`, of which no program has one, makes cargo count the
    # dev-dependencies' features (`testkit`), the set the tree's tests compiled every crate with. Without it each was compiled again:
    # 26 crates in 331 s for the checks' program, against 4 in 15 s. Which of the two runs, a test or a program: `rust/gate/crates/core/src/program.rs`
    [ -n "$SIDE" ] || PKG+=(--examples)
    CHEAP=1 PROFILE=dev OUT=debug BIN="$TARGET/cheap/${BIN##*/}"; RUN=$BIN; mkdir -p "$TARGET/cheap"
    stale || run_it "$@"
  fi
  if [ -z "$CHEAP" ] && { [ -n "${KARO_TOOLS_DIR:-}" ] || [ -z "${KARO_GATE_TARGET:-}${KARO_GATE_CARGO:-}" ]; }; then
    tools_at "$real"; tool_store_open "$TREE" "${BIN%/*}" "${BIN##*/}"
    tool_store_serve "${BIN##*/}" && { build_id; run_it "$@"; }
  else tool_store_none "$TREE" "${BIN%/*}" "${BIN##*/}"; fi
  # A HOOK'S QUERY NEVER COMPILES (489 T01; the GM 2026-12-17: "skip the hook if it's not compiled while then checking to see if a
  # compile is in process, and then if it's not, then we can kick one off"): a fresh container's PreToolUse hook on an Agent call
  # built /karo's karo-gate in the foreground from 18:27:57Z until it was cancelled at 18:33:50Z. With no binary of its own and no
  # kept good build matching its sources (above), a hook's query starts one detached build where no compile holds the tool profile
  # (cargo's `.cargo-lock`) and no detached build of this one runs, and exits 75 at once: the guard asking skips its check (`tool.rs`'
  # `UNBUILT`), and a call after the build ends runs what it built - the guard binary's own rule (451 T452, 467 T27)
  # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles
  if [ -n "$HOOK" ]; then
    own_detached
    echo "karo-gate: ${BIN##*/} is not built in ${TREE##*/}, so this hook's query is skipped; $SAID (489 T01)" >&2
    exit 75
  fi
  # THE LINKER (T96): the build runs from the tree's root, where cargo finds `.cargo/config.toml` (rust-lld) whatever directory called it,
  # and refuses with the fix when that file's lld is not this toolchain's
  . "$HERE/../hooks/lib/lld-path.sh"
  lld_missing "$TREE" && { echo "karo-gate: not built" >&2; exit 1; }
  # A NEIGHBOR'S UNCOMPILING FILE (feature 451 T41): builders share a clone, so one builder's guard or gate-crate edit that does not
  # compile failed every other builder's gate command - `make decide`, `make format`, `make open-features`, each check - in 0.2-2.7 s, with
  # a line telling them to fix it (measured 2026-11-20, a scratch clone with a broken rust/guard/src/shared.rs, then gate/crates/owed).
  # The refusal now names each file cargo points at, from the tree's root, and what to do when it is not yours. It does NOT fall back to
  # the binary built before: that binary is behind every source newer than it, and the gate links the guard's shared code (feature
  # parsing, regexes, logs, house style) into nearly every command, so its verdicts and records could come from code older than the code
  # they judge. The commands that render no verdict and write no record a gate trusts (`rust format` writing, a bare `open-features`
  # listing, `coord lines`) were 6% of the week's 12,700 make targets (`.git/tool-usage.jsonl`, 2026-11-13 to 20), too few for the risk.
  # A BUILD INSIDE A COVER RUN (feature 451 T247): a crate's coverage tests run with the cover's environment, and one that calls this
  # launcher after a gate source edit rebuilt the tool inside it - instrumented, so every later call dropped a default_*.profraw where it
  # ran (21 hook-suite tests failed on their fixture clones, 2026-11-25). The flag rides a compiler wrapper (`rustc/cover/instrument.rs`
  # moves it out of RUSTFLAGS), so clearing RUSTFLAGS alone keeps it (a toy workspace under that wrapper, 2026-11-25):
  # the build clears every variable `cargo llvm-cov show-env` sets and every flag or wrapper channel cargo reads, and the tool's own
  # flags come from `.cargo/config.toml`, as outside a cover run.
  plain=(RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS RUSTDOCFLAGS CARGO_ENCODED_RUSTDOCFLAGS RUSTC_WORKSPACE_WRAPPER
    RUSTC_WRAPPER LLVM_PROFILE_FILE CARGO_LLVM_COV CARGO_LLVM_COV_SHOW_ENV CARGO_LLVM_COV_TARGET_DIR CARGO_LLVM_COV_BUILD_DIR)
  # A BUILDER'S BUILD WRITES THE TESTS' LIBRARIES (S134), so it goes through their wrapper (`rustc/shared.rs`): one that held this tree's path
  # would be another library than every other tree's, and each crate built on it would be compiled again; and it reads the cache as they do (S1947, `shared_cache_on` below)
  SHARED_CACHE=()
  # cargo is asked why it compiles each crate, and its log goes from its words to the file of its messages (`cargo_log_apart`, S1750)
  build() { local rc; ( cd "$TREE" && unset "${plain[@]}" && export "${SHARED_CACHE[@]}" CARGO_LOG="$CARGO_WHY" RUSTUP_HOME="${RUSTUP_HOME:-$real/.rustup}" CARGO_HOME="${CARGO_HOME:-$real/.cargo}" CARGO_TARGET_DIR="$TARGET" && exec "$cargo" build --profile "$PROFILE" --quiet --message-format=json-render-diagnostics --manifest-path "$TREE/rust/Cargo.toml" "${PKG[@]}" ) 2> "$err" >> "$json"; rc=$?; cargo_log_apart "$err" "$json"; return "$rc"; }
  # A BUILD SLOT AND A PHASE LINE (feature 461 T207, `../hooks/lib/build-slot.sh`): the build holds a wide slot, as
  # a check's build does (its census peak 2.54 GiB, past the small lane's class), and is booked as `tool-build` - a test's stand-in cargo (`build_slot_cargo`) takes the machine's slots
  # and writes a line only where it names its own (`KARO_BUILD_SLOT_DIR`, `KARO_TOOL_PHASE_GATE`)
  declare -F build_slot_take > /dev/null || . "$HERE/../hooks/lib/build-slot.sh"
  build_slot_cargo "$cargo"
  take_slot() {
    # the coordinator's own build waits AHEAD of every other taker (477 T358, `build_slot_ahead_of`): the GM's message waits on its call
    if [ -z "$BUILD_SLOT_REAL${KARO_BUILD_SLOT_DIR:-}" ]; then BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_UNDER=; return 0; fi
    build_slot_ahead_of "$TREE"
    # a repair promotion waits for builds on the critical slot (494 T58)
    build_slot_critical_of "$TREE"
    # the express lane (489 T47): the crate whose edit alone is a short build; the engines' one crate is minutes, so never theirs
    case ${BIN##*/} in
      karo-gate) own=$TREE/rust/gate/src ;; karo-gate-*) own=$TREE/rust/gate/programs/${BIN##*/karo-gate-}/src ;;
      karo-rust) own=$TREE/rust/gate/crates/rustc/src ;;
      *) own=$KEPT_FOLDER$FOLDER; own=${own:+$TREE/$own/src} ;;
    esac
    # a binary the store served says nothing of how old cargo's own state here is, so its next build is told wide (497 T90)
    if [ -e "$BIN.served" ]; then BUILD_SLOT_TOLD= BUILD_SLOT_WHY="the last build was another tree's"
    else HOME=$real build_slot_tell "$BIN.began" "$TREE" "$own" "$BIN"; fi
    KARO_TOOL_BUILD_SLOT=${BUILD_SLOT_TOLD:-${KARO_TOOL_BUILD_SLOT:-}} KARO_BUILD_CRITICAL=$BUILD_SLOT_CRITICAL BUILD_SLOT_TARGET=$TARGET/$OUT HOME=$BUILD_SLOT_HOME build_slot_take "${TREE##*/} (pid $$): cargo build --profile $PROFILE ${PKG[*]}" "" "$TREE" "${BIN##*/}" tool-build "$BUILD_SLOT_AHEAD"
  }
  COMMAND=${1:-}
  [ -x "$BIN" ] || look  # the list of directories as this build, or the store's, begins (`stale` writes none)
  if tool_store_turn take_slot; then
    tool_store_serve "${BIN##*/}" && { build_id; run_it "$@"; }
    tool_store_turn take_slot  # kept, but not to be copied: the store is off now, and this call builds
  fi
  t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
  build_slot_began "$BIN.began" "$TREE"
  # PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
  [ -z "$CHEAP" ] || shared_cache_on "$TREE" "$TARGET" "$real"
  [ "${#SHARED_CACHE[@]}" -gt 0 ] || [ -z "${BUILD_SLOT_WAY:-}" ] || SHARED_CACHE=(RUSTC_WRAPPER="$BUILD_SLOT_WAY")
  err=$BIN.began.new.$$.err json=$BIN.began.new.$$.json; : > "$json"; build; rc=$?
  # A STALE INCREMENTAL UNIT (feature 451 T142): the tool profile is incremental release (T95), and rustc 1.87 can reuse one codegen unit's
  # post-ThinLTO object while the unit that defines a symbol it imports is rebuilt under a new `.llvm.<hash>` name: the crate's rlib then
  # holds an undefined hidden symbol no member defines, its fingerprint is fresh, and every incremental link fails on it until a source
  # of that crate moves (measured 2026-11-22: karo_gate_task's unit ads6op1mfn3gc3gvm7k1udw55, its object dated 11-21 12:01, reused into
  # the rebuilds of 23:53, 00:14 and 00:15, about eight failed gate commands; karo_shared's units failed karo-rust twice the same night).
  # A CARGO_INCREMENTAL=0 build is a separate artifact set (its own profile hash), so it linked once and left the bad rlib for the next
  # incremental build - "it came back". The fix drops exactly what the linker names - the session holding that unit and that crate's
  # fingerprint (cargo's own `.cargo-lock` held, so no build is mid-flight in them) - and rebuilds once incrementally: that crate is
  # compiled from nothing, 4.8 s in a scratch copy of this cache. A link error naming no unit retries once with CARGO_INCREMENTAL=0.
  if [ "$rc" -ne 0 ] && grep -q 'undefined hidden symbol' "$err"; then
    grep 'rust-lld: error' "$err" | sed 's/^ *= note: //' | head -5 >&2  # not the link line: thousands of words
    dropped=() units=()
    for u in $(grep -o '[A-Za-z0-9_]*-[0-9a-f]\{16\}\.[a-z0-9]\{1,\}\.rcgu\.o' "$err" | sort -u); do
      crate=${u%%-*} rest=${u#*-}; meta=${rest%%.*} cgu=${rest#*.}; cgu=${cgu%.rcgu.o}
      units+=("$crate's unit $cgu")
      for o in "$TARGET/$OUT"/incremental/"$crate"-*/s-*/"$cgu".o; do [ -e "$o" ] && dropped+=("${o%/*/*}"); done
      [ -d "$TARGET/$OUT/.fingerprint/$crate-$meta" ] && dropped+=("$TARGET/$OUT/.fingerprint/$crate-$meta")
    done
    if [ "${#units[@]}" -gt 0 ]; then
      mapfile -t dropped < <(printf '%s\n' "${dropped[@]}" | awk 'NF && !seen[$0]++')
      rm -f "$BIN.began"  # the dropped units are to compile again, whatever moved
      [ "${#dropped[@]}" -gt 0 ] && flock "$TARGET/$OUT/.cargo-lock" rm -rf "${dropped[@]}"
      what=$(printf '%s\n' "${dropped[@]}" | sed "s|^$TARGET/||" | awk 'NF' | paste -sd'\t' - | sed 's/\t/ and /g')
      echo "karo-gate: the link failed on stale incremental state (rust-lld: undefined hidden symbol, referenced from $(IFS=,; echo "${units[*]}" | sed 's/,/, /g')): dropped ${what:-nothing (no session holds that unit)}, rebuilding once (feature 451 T142)" >&2
      build; rc=$?
    else
      echo "karo-gate: the link failed on stale incremental state (rust-lld: undefined hidden symbol) but names no unit to drop, rebuilding once with CARGO_INCREMENTAL=0 (feature 451 T142)" >&2
      CARGO_INCREMENTAL=0 build; rc=$?
    fi
    if [ "$rc" -eq 0 ]; then echo "karo-gate: rebuilt and linked" >&2; else echo "karo-gate: the rebuild after dropping the stale state failed too:" >&2; fi
  fi
  # THE GREEN STAMP IS WRITTEN ONCE THE BINARY IS IN PLACE (S3233), below: here for a failed build alone. Written before the cheap
  # build'\''s copy, a launcher a timeout ended mid-copy left the old binary beside a new stamp, and `stale` took it for current
  [ "$rc" -eq 0 ] || build_slot_ended "$BIN.began" "$rc"
  build_slot_drop
  shared_cache_off "$TREE" "$TARGET" "$real"
  phase_gate=$(build_slot_writer "$TARGET" "${KARO_TOOLS_DIR:-$real/.cache/l7r-tools}")
  # what cargo compiled, its JSON lines on stdout (the
  # diagnostics still rendered to stderr), on the Phase line as `rebuilt` (499 T55)
  # (a build of a tool its task did not change says so there, with its builder's reason: `make tool-builds` and the watchdog read it)
  why=${TOOLS_BESIDE_WHY:-}
  # (a program of its own place that develop does not hold yet: no kept build could have been run)
  [ -z "$SIDE" ] || [ -z "${TOOLS_CLONE:-}" ] || tools_crate_at "$TOOLS_CLONE" "$TOOLS_WANT" "${SIDE_PATHS[0]}" || TOOLS_NOT_YET="develop has no $SHARED yet"
  ! declare -F tools_spare_build > /dev/null || [ -z "${TOOLS_CLONE:-}" ] || ! tools_spare_build "$TREE" "$SHARED" "$GATE_AREA" "$@" || why=$(tools_unchanged_why "${why:-no kept build}")
  BUILD_SLOT_KEPT_WHY=$why BUILD_SLOT_CARGO_JSON=$json build_slot_phase "$phase_gate" "$TREE" "$t0" "$rc" "${BIN##*/}"
  [ ! -s "$err" ] || cat "$err" >&2
  if [ "$rc" -ne 0 ]; then
    # cargo's `  --> guard/src/x.rs:36:18`: relative to the workspace, rust/; an absolute path (a registry crate's) is kept as it is
    files=$(sed -n 's/^ *--> \([^:]*\):[0-9].*/\1/p' "$err" | awk '!seen[$0]++ { print (substr($0, 1, 1) == "/" ? $0 : "rust/" $0) }' | paste -sd, - | sed 's/,/, /g')
    tool_store_fail "cargo exit $rc${files:+: ${files%%, *}}"  # the first file cargo named, for the store's log (499 T29)
    rm -f "$err" "$json"
    if [ -n "$files" ]; then
      case $files in *", "*) verb="do not compile" them=them ;; *) verb="does not compile" them=it ;; esac
      echo "karo-gate: $files $verb, so ${BIN##*/} is not built and no command runs on the one built before $them (a verdict must come from the code it judges)" >&2
      echo "karo-gate: yours? fix what cargo names above. Not yours? another builder in this tree is mid-edit: leave it alone and re-run once it compiles (\`git -C $TREE status --short\` lists the uncommitted edits)" >&2
    else
      echo "karo-gate: the build failed - fix what cargo names above" >&2
    fi
    exit 1
  fi
  rm -f "$err" "$json"
  # whole or not at all, and never cargo's own file: the stamp below moves this one's time
  if [ -n "$CHEAP" ]; then
    built=$TARGET/debug/${BIN##*/}
    [ ! -e "$built.d" ] || cp "$built.d" "$BIN.d"
    cp "$built" "$BIN.new.$$" && touch -r "$BIN.began.new.$BASHPID" "$BIN.new.$$" && mv -f "$BIN.new.$$" "$BIN" || exit 1
  fi
  # NEVER LEFT INSTRUMENTED (T247): a binary that carries LLVM's profile counters (`__llvm_prf_cnts`, a section only an instrumented build
  # has: 0 of the 19 tool binaries in every clone's target, 2026-11-25) is removed, not run, whatever put the flag in - read here, at a
  # build, never on a call
  if grep -qaF __llvm_prf_cnts "$BIN"; then
    rm -f "$BIN" "$BIN.build.json"
    echo "karo-gate: ${BIN##*/} came out instrumented for coverage, so it is removed and nothing runs on it (it would drop a default_*.profraw wherever it runs): find what adds -C instrument-coverage outside the cover run (\`.cargo/config.toml\`'s rustflags, a cargo config's rustc-wrapper) and re-run" >&2
    exit 1
  fi
  # cargo leaves an up-to-date binary's time alone, and a source newer than it would ask again on every call. The time is the build's
  # START: stamped at its end, a source edited while it ran read older than the binary and was never built (489 T63)
  touch -r "$BIN.began.new.$BASHPID" "$BIN" 2>/dev/null || touch "$BIN"
  build_slot_ended "$BIN.began" "$rc"
  build_id
  tool_store_put "${BIN##*/}"
fi
run_it "$@"
