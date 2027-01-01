#!/usr/bin/env bash
# gate-ask.sh - MANY ASKS OF THE GATE FOR ONE START OF ITS LAUNCHER (535 T18), sourced by a sync-in, a push and the gates it runs, and run as
# `bash gate-ask.sh <launcher> <word>...` by what cannot source it: a merge driver, which git starts in a shell of its own, and take-tip's Python (S3709).
# The launcher (scripts/gates/karo-gate.sh) finds which build of the program answers a tree, which takes 5 to 9 times what the answer does.
# A push asked some fifteen questions one after another, each by a launch of its own, and the answer to "which build" was the same each time.
# So the first ask has the launcher write down what it ran (KARO_GATE_NAME_TO), and each later ask starts that program itself.
# The launcher names a program only where its choice holds for every command; where it names none, or the program has gone since,
# each ask is a launch as before.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split

# gate_asks_open: the folder the names are kept in, a file a launcher, made where no caller handed one down in KARO_GATE_ASKS
gate_asks_open() {
  GATE_ASKS_OWN=
  [ -z "${KARO_GATE_ASKS:-}" ] || [ ! -d "$KARO_GATE_ASKS" ] || return 0
  KARO_GATE_ASKS=$(mktemp -d) || return 0
  GATE_ASKS_OWN=$KARO_GATE_ASKS; export KARO_GATE_ASKS
}
# gate_asks_close: the folder removed by the one that made it
gate_asks_close() { [ -z "${GATE_ASKS_OWN:-}" ] || rm -rf "$GATE_ASKS_OWN"; }

# gate_ask <launcher> <word>...: the gate's answer to <word>..., its output and its exit
gate_ask() {
  local launcher=$1 at program='' tree='' places='' kept=''; shift
  case $launcher in [!/]*|*/./*|*/../*) at=$(cd "${launcher%/*}" && pwd) && launcher=$at/${launcher##*/} ;; esac
  at=${KARO_GATE_ASKS:+$KARO_GATE_ASKS/${launcher//\//%}}
  [ ! -s "$at" ] || { read -r program; read -r tree; read -r places; read -r kept; } < "$at"
  if [ "${program##*/}" != karo-gate ] || [ ! -x "$program" ]; then KARO_GATE_NAME_TO=$at "$launcher" "$@"; return; fi
  (
    ulimit -S -d hard
    KARO_GATE_BUILD=; [ ! -r "$program.build.json" ] || KARO_GATE_BUILD=$(< "$program.build.json")
    export KARO_GATE_BUILD KARO_GATE_TREE="$tree" KARO_GATE_STARTED="$program" KARO_RECORD_PLACES_DIR="$places"
    [ -z "$kept" ] || export KARO_GATE_KEPT="$kept"
    exec "$program" "$@"
  )
}
[ "${BASH_SOURCE[0]}" != "$0" ] || gate_ask "$@"
