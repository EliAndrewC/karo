#!/usr/bin/env bash
# TOOL_RECORD: the `result` of each count, in the tools' folder `counts/<task>/`, which `make kept-counts` prints
# tool-counts.sh - WHAT A SPEED-UP OF THE TOOLS SAVED, COUNTED ON DEVELOP'S TWO KEPT BUILDS (S3793), the one before it and the one that holds it, so
# that no optimized copy is compiled to show it.
# A change lands a file named `kept-count` in a `measurements/` folder, a word and its value a line:
#   task S1234
#   program karo-gate                 (or karo-guard, karo-rust)
#   command measure pace --root .     its words; it must write nothing, and is run from the coordinating session's checkout
#   function karo_gate_pace::read     optional: this function's inclusive instructions, for the whole run's: what isolates the change from
#                                     the others that landed between the two builds
#                                     Its whole name, as `make callgrind` prints it in inclusive.txt
#   least 10                          the percent it must save, 1 with none
#   input call.json                   optional: a file beside this one, given on stdin, as a guard's call is
#
# INSTRUCTIONS ALONE: a gain in waits, the disk, locks or work side by side would read NO GAIN, so such a change lands no such file. Both sides read the
# data as it stands at their turn, so a command over logs that grow names a closed span of time.
#
# lay <clone> <before> <after>: by develop's refresh, as it makes <after> the good build. Each such file added between the two gets a folder with
#   both programs linked in, so no pruning takes them, and a run of its own is started for all that have no result yet.
# run: counts them one at a time under callgrind, at a low priority. One cut short has no result, and the next refresh starts it again.
# show [<task>]: a line each, then how many saved, gained nothing and could not be counted.
# PROCESS: HOOK_AND_GUARD_BRANCH.kept_builds_counted
set -uo pipefail
{
TOOLS=${KARO_TOOLS_DIR:-${KARO_TOOLS_HOME:-$HOME}/.cache/l7r-tools}
COUNTS=$TOOLS/counts

lay() {
  local clone=$1 before=$2 after=$3 path text task program input at b owed=
  while IFS= read -r path; do
    text=$(git -C "$clone" show "$after:$path") || continue
    words task program input
    [[ $task =~ ^[SF][0-9]+(\.T[0-9]+)?$ ]] || { echo "l7r-tools: $path names no task, so nothing is counted"; continue; }
    at=$COUNTS/$task
    [ ! -e "$at" ] || continue
    [ ! -e "$at.new" ] || rm -rf "$at.new"
    mkdir -p "$at.new"/{before,after}
    printf '%s\n' "$text" > "$at.new/kept-count"; printf '%s\n' "$clone" > "$at.new/clone"
    case $program in karo-gate | karo-guard | karo-rust)
      for b in before after; do
        ln "$TOOLS/good.${!b}/$program" "$at.new/$b/" && { [ ! -e "$TOOLS/good.${!b}/$program.build.json" ] || cp "$TOOLS/good.${!b}/$program.build.json" "$at.new/$b/"; }
      done ;;
    esac
    [ -z "$input" ] || git -C "$clone" show "$after:${path%/*}/$input" > "$at.new/input"
    mv -T "$at.new" "$at"
  done < <(git -C "$clone" diff --name-only --no-renames --diff-filter=A "$before" "$after" -- ':(glob)**/measurements/**/kept-count')
  for at in "$COUNTS"/*/; do [ ! -e "$at/kept-count" ] || [ -e "$at/result" ] || owed=1; done
  [ -z "$owed" ] || ( cd / && exec setsid nice -n 10 bash "${BASH_SOURCE[0]}" run ) < /dev/null >> "$COUNTS/run.log" 2>&1 9>&- &
}

# words <name>...: each set to its value in `text`, the first where it has two, empty where it has none
words() {
  local key value
  for key in "$@"; do printf -v "$key" %s ''; done
  while read -r key value; do
    [[ " $* " != *" $key "* ]] || [ -n "${!key}" ] || printf -v "$key" %s "$value"
  done <<< "$text"
}

# function_count: of callgrind_annotate's lines, `<n> (<share>)  <file>:<function> [<object>]`, the count of the one whose whole name is `function`, a
# recursive call's mark ('2) apart: the list stands by count, where `cli_os` comes before `cli`
function_count() {
  F=$function awk '{ line = $0; sub(/ \[[^][]*\]$/, "", line); sub(/\x27[0-9]+$/, "", line); at = length(line) - length(ENVIRON["F"])
    if (at > 1 && substr(line, at + 1) == ENVIRON["F"] && substr(line, at, 1) == ":" && substr(line, at - 1, 1) != ":") { gsub(/,/, "", $1); print $1; exit } }'
}

# counted <before|after>: that program's instructions in the whole run, or in the function named; empty where none could be read
counted() {
  local bin=$at/$1/$program input=/dev/null
  [ ! -e "$at/input" ] || input=$at/input
  local ask=(env KARO_GATE_TREE="$clone" KARO_GATE_FRESH="$bin")
  # a guard's call counted is nobody's: its logs and its state are the run's own
  [ "$program" != karo-guard ] || { mkdir -p "$at/state"; ask=(env GUARD_LOG_DIR="$at/state" KARO_EVENTS_DIR="$at/state" MEASURE_STATE_DIR="$at/state" KARO_SELF_CHECK=1); }
  # PROCESS: GUESS - half an hour for one side, ten times and more what the command takes by itself
  # (once without the count: what a first call keeps for the next is made there)
  timeout 1800 "${ask[@]}" "$bin" "${command[@]}" < "$input" > /dev/null 2>&1
  timeout 1800 "${ask[@]}" valgrind --tool=callgrind --callgrind-out-file="$at/$1.prof" "$bin" "${command[@]}" < "$input" > /dev/null 2> "$at/$1.err"
  [ -s "$at/$1.prof" ] || return 0
  if [ -z "$function" ]; then sed -n '/^\(summary\|totals\): */{s///p;q}' "$at/$1.prof"
  else callgrind_annotate --inclusive=yes --threshold=100 "$at/$1.prof" 2>/dev/null | function_count; fi
}

count() {
  local at=$1 text clone task program function least command before after left said
  text=$(< "$at/kept-count") clone=$(< "$at/clone")
  words task program function least command; least=${least:-1}
  read -ra command <<< "$command"
  if [ ! -x "$at/before/$program" ] || [ ! -x "$at/after/$program" ]; then said="UNREAD: no kept build of ${program:-a program it does not name}"
  elif cmp -s "$at/before/$program" "$at/after/$program"; then said="UNREAD: the two builds hold the same $program"
  elif ! [[ $least =~ ^[0-9]+$ ]]; then said="UNREAD: least $least is no number of percent"
  elif ! cd "$clone"; then said="UNREAD: $clone is gone"
  else
    before=$(counted before) after=$(counted after)
    if [ -z "$before" ] || [ -z "$after" ] || [ "$before" = 0 ]; then
      said="UNREAD: no instructions of ${function:-the run} in $([ -n "$before" ] && [ "$before" != 0 ] && echo "the build after" || echo "the build before"): $(tail -n 1 "$at/before.err" 2>/dev/null)"
    else
      read -r left said < <(awk -v a="$after" -v b="$before" -v m="$least" 'BEGIN { l = sprintf("%.1f", 100 * a / b); print l, (100 - l >= m ? "SAVED" : "NO GAIN") }')
      said="$said: $left% of the instructions of ${function:-the whole run} left, $before before, $after after (at least $least% was to go)"
    fi
  fi
  TZ=UTC0 printf '%s %s; %s %s; %(%FT%TZ)T\n' "$task" "$said" "$program" "${command[*]}" -1 > "$at/result.new" && mv "$at/result.new" "$at/result"
  rm -rf "${at:?}"/{before,after,state,input,*.prof}
}

run() {
  local at lock
  exec {lock}> "$COUNTS/lock" && flock "$lock" || return 1
  for at in "$COUNTS"/*/; do [ ! -e "$at/kept-count" ] || [ -e "$at/result" ] || ( count "${at%/}" ); done
}

show() {
  local at line task saved=0 none=0 unread=0 owed=0
  for at in "$COUNTS"/*/; do
    task=${at%/} task=${task##*/}
    [ -e "$at/kept-count" ] && { [ -z "${1:-}" ] || [ "$task" = "$1" ]; } || continue
    if [ -e "$at/result" ]; then line=$(< "$at/result"); else line="$task NOT YET COUNTED"; fi
    echo "$line"
    case ${line#* } in SAVED*) saved=$((saved + 1)) ;; 'NO GAIN'*) none=$((none + 1)) ;; UNREAD*) unread=$((unread + 1)) ;; *) owed=$((owed + 1)) ;; esac
  done
  echo "KEPT COUNTS: $saved saved, $none with no gain (each is taken out again), $unread unread, $owed not yet counted"
}

case ${1:-} in lay | run | show) "$@"; exit ;; *) echo "usage: tool-counts.sh lay <clone> <before> <after> | run | show [<task>]" >&2; exit 2 ;; esac
}
