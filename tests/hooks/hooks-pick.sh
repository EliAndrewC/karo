# hooks-pick.sh - WHAT `make hooks-test` DECIDES, as functions (535 T35): which suites a tier run picks, what becomes of each name on the roster,
# and for whom the hooks stamp is written. Sourced by the recipe (scripts/make/hooks-test.mk), whose shell is sh, so nothing here is bash's own;
# and by test-parts.3.sh, which asks the functions with no make and no suite run. They read the recipe's variables:
#   root, gitdir, work    the tree, the common git directory, the run's own directory
#   tools                 where the tools stand
#   all, own, named       HOOKS_ALL, HOOKS_OWN and HOOKS_NAMED
#   roster, traced, keys  the names; the tables of them that `trace fresh` and `deps --keys` print
#   reached               the names that a fix-up's paths select, for hookrun.sh --across
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split

deps_own() { "$tools/scripts/hooks/karo-guard.sh" deps --own "$@" || { echo "hooks-test: karo-guard deps --own failed" >&2; return 1; }; }

# tier_pick <folder of the guard that answers>: the suites picked, into `picked`; those owed a second run, into `again`; and in <work> the lists
# `again`, `rust-picked` and `put-off`, which hookrun.sh --judged reads. Exit 1 where a list cannot be made.
# ONLY THE CHANGED HOOKS' SUITES WITH HOOKS_OWN (feature 461 T182): the freshness key holds a suite to the guard and gate binaries' whole sources, so
# a promotion re-ran 34 to 136 suites (2026-11-29, the Phase lines under make=check-tier); here a suite runs where its hook's own sources changed
# since the merge base, the rest held at their last renderings.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion
tier_pick() {
  picked='' again='' holds=HEAD
  : > "$work/rust-picked"; : > "$work/again"; [ ! -e "$work/other-build" ] || : > "$work/older"
  if [ -n "$own" ]; then
    mb=$(git -C "$root" merge-base "$own" HEAD) || { echo "hooks-test: HOOKS_OWN=$own has no merge base with HEAD - name a commit or branch of this repository (the correctness tier's is develop)" >&2; return 1; }
    git -C "$root" diff --name-only --no-renames "$mb" > "$work/changed" || return 1
    KARO_OWN_RUST="$([ ! -e "$work/other-build" ] || echo text)"; export KARO_OWN_RUST
    deps_own "$work/changed" $roster > "$work/picked" || return 1
    unset KARO_OWN_RUST; picked=" $(tr '\n' ' ' < "$work/picked")"
    # A SUITE GREEN ON OLDER TOOLS IS RUN AGAIN ONCE THE TOOLS HOLD THE CHANGE (S2882): promotion compiles no tool, so the suite of a guard changed
    # in Rust passes there on the guard of before the change; check-5029 (2026-12-30) let S3099's new wording by, red three and a half hours later in
    # check-5045, in another's batch. hookrun.sh --judged writes such a green down and --owed names those whose change the guard that answers now
    # holds; a run told which suites to run adds none
    if [ -e "$work/older" ]; then
      holds=$(cat "$1/commit" 2>/dev/null)
      if grep '^rust/' "$work/changed" > "$work/changed-rust"; then deps_own "$work/changed-rust" $roster > "$work/rust-picked" || return 1; fi
    fi
    "$root/tests/hooks/hookrun.sh" --owed "$gitdir" "$root" "$holds" > "$work/again"
    if [ -z "$named" ] && [ -s "$work/again" ]; then
      again=$(cut -d' ' -f1 "$work/again" | sort -u | tr '\n' ' '); picked="$picked $again"
      echo "hooks-test: run again, the tools now holding the change these passed without: $again"
    fi
    # A SUITE CHANGED WITH ITS GUARD IS PUT OFF TOO (r805): check-5120 (2026-12-31) ran finished-run-hooks and escalation-hooks, whose suites S3339 had
    # changed with their guards, on the tools of before S3339, red though develop held both. What moved is counted from the tools' commit, for they may
    # lag develop; only a guard in Rust, <name>-hooks.sh, for a shell script's suite judges the tree's own
    if [ -e "$work/older" ] && [ -n "$holds" ] && git -C "$root" diff --name-only --no-renames "$holds" > "$work/since-tools" 2>/dev/null \
      && grep '^rust/' "$work/since-tools" > "$work/since-rust"; then
      for b in $picked; do
        case $b in *-hooks.sh) ! grep -qE "^tests/hooks/test-${b%.sh}([.][0-9]+)?[.]sh$" "$work/since-tools" || echo "$b" ;; esac
      done | sort -u > "$work/suite-moved"
      if [ -s "$work/suite-moved" ]; then
        deps_own "$work/since-rust" $(cat "$work/suite-moved") > "$work/ahead" || return 1
        picked=" $(printf '%s\n' $picked | grep -vxF -f "$work/ahead" | tr '\n' ' ')"; sort -u -o "$work/rust-picked" "$work/rust-picked" "$work/ahead"
      fi
    fi
  fi
  # A SUITE NAMED RUNS WHETHER OR NOT ITS HOOK CHANGED (499 T04): HOOKS_NAMED=<guard>[,<guard>...] adds each to the HOOKS_OWN pick - the correctness
  # tier's prefix runs name the suites its snapshot was red in, since check-3378 (2026-12-20) ran sync-with-main.sh's suite only where 496 T20 changed
  # that script, blind to the stale list an earlier close-out had written, and ejected T20
  [ -z "$named" ] || picked="$picked $(printf '%s' "$named" | tr ',' ' ') "
  # A GUARD'S CHANGE IN RUST IS PUT OFF WHILE THE TOOLS LACK IT (535 T02): a suite run for it now would judge the guard of before the change, and run
  # again once the tools hold it (S2882), so it runs then alone; one picked for another reason runs now as well
  while read -r b; do case "$picked " in *" $b "*) ;; *) echo "$b" ;; esac; done < "$work/rust-picked" > "$work/put-off"
  [ ! -s "$work/put-off" ] || echo "hooks-test: put off until the tools hold their guard's change in Rust: $(tr '\n' ' ' < "$work/put-off")"
}

# A NAME'S ROW IS FOUND BY THE SHELL ITSELF (535 T23): awk, basename, tee and mkdir were started some ten times for each of the names.
# row <name> <table>: the words after the name in a table of a row a line, into `row`, empty where it has none
nl='
'
row() { case "$nl$2" in *"$nl$1 "*) row="$nl$2"; row=${row#*"$nl$1 "}; row=${row%%"$nl"*} ;; *) row='' ;; esac; }
# key_in <key> <stamp file>: whether the file holds the key
key_in() { [ -f "$2" ] || return 1; while read -r kin _; do [ "$kin" != "$1" ] || return 0; done < "$2"; return 1; }

# kept_at <guard> <key>: whether the guard's suite left its renderings at the key, each copied into this run's own directory.
# A HELD SUITE'S RENDERING IS TAKEN WHEN ITS SKIP IS DECIDED (repair r599, batch lane-567): read from the shared directory after the fan-out, minutes
# on, it was gone where another tree's green run of that suite had meanwhile removed the oldest past the bound (hookrun.sh, stamp_keep), and messages
# gather failed the run (shell-check-hooks, source-block-hooks, lane-567-2). The suite is held only where one copy landed, and gather reads the copies
kept_at() {
  [ -n "$2" ] || return 1
  k=1
  for f in "$gitdir/hooks-test/rendered/$1@$2.jsonl" "$gitdir/hooks-test/rendered/$1".[0-9]*"@$2.jsonl"; do
    [ -f "$f" ] && cp "$f" "$work/rendered/" 2>/dev/null && k=0
  done
  return $k
}

# tier_at <guard> <key>: whether this run may stand on a green at the key.
# A TIER RUN SKIPS ONLY ON ITS OWN GREEN (477 T84): from check-1595 the tier held test-karo-guard.sh green on a key a pool tree had stamped, red at
# every tier run of it since check-1591 (477 T73); with HOOKS_OWN a suite the run picks (its hook changed) is skipped only at a key a HOOKS_OWN run
# stamped (hookrun.sh, <guard>.tier, written where HOOKS_TIER is 1); a suite it does not pick is never run here, so it is held on any stamp as before,
# or the tier would never write the hooks stamp (464 T65); every other run counts any stamp.
# A SUITE NAMED STANDS ON NO STAMP (501 T60): a prefix run names the suites its snapshot was red in to ask whether they are red there now, and a stamp
# is keyed by the tree alone, never by the host state a suite may read (the stall watchdog's read of /proc, 2026-12-21)
tier_at() {
  case ",$named, $again " in *",$1,"* | *" $1 "*) return 1 ;; esac
  [ -z "$own" ] || case "$picked " in *" $1 "*) key_in "$2" "$gitdir/hooks-test/$1.tier" ;; esac
}

# traced_at <guard> <its suite's file> <its jobs>: into `at`, the key at which every file the suite read is unchanged, or nothing. Of a split suite it
# is the key that all its shards share, each having a trace of its own (534 T31); one shard with none, or another, and the suite is run, where
# hookrun.sh holds each shard by itself
traced_at() {
  if [ "$3" = "$2" ]; then row "$1" "$traced"; at=${row%% *}; return 0; fi
  at=
  for j in $3; do
    j=${j%.sh}; row "$1.${j##*.}" "$traced"
    if [ -z "$row" ] || { [ -n "$at" ] && [ "$at" != "${row%% *}" ]; }; then at=; return 0; fi
    at=${row%% *}
  done
}

# suite_way <guard> <its suite's file> <its jobs>: what becomes of the suite, into `way`, and the key it is held or run at, into `at`:
#   held    green at this content, with its renderings kept       across  kept unrun across a fix-up, `ak` holding hookrun.sh --across's answer
#   left    its key moved, but this tier run did not pick it      run     it runs
# A SUITE IS SKIPPED ONLY WITH ITS MESSAGES KEPT (feature 451 T170): the budget check reads each suite's last green renderings, so a suite with none
# reruns; AND KEPT AT THE KEY ITS STAMP HOLDS (feature 451 T281): the stamps are every worktree's, the store of renderings each tree's own (one store
# in the common git directory let a tree's run replace another's renderings, and judged a tree on a guard only another holds), so a skipped suite's
# renderings are the ones a green job left beside the stamp, named by its key (hookrun.sh), which messages gather copies into this tree's store.
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.affected_alone
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.read_when_green
suite_way() {
  stf="$gitdir/hooks-test/$1"; way=held
  traced_at "$1" "$2" "$3"
  if [ -n "$at" ] && kept_at "$1" "$at" && tier_at "$1" "$at" \
    && { [ "$3" = "$2" ] || [ "$(awk -v k="$at" '$1 == k { $1 = ""; print substr($0, 2); exit }' "$stf" 2>/dev/null)" = "$3" ]; }; then return 0; fi
  # (a suite with no key gets one of this run's alone, so that no later run is held on it)
  row "$1" "$keys"; at=${row%% *}; [ -n "$at" ] || at=unkeyed-$$-$(date +%s%N)
  if [ "$3" != "$2" ]; then at=$({ echo "$at"; for j in $3; do row "$j" "$keys"; [ -z "$row" ] || echo "${row%% *}"; done; } | sha256sum | cut -c1-16); fi
  if [ -z "$all" ] && kept_at "$1" "$at" && tier_at "$1" "$at" && key_in "$at" "$stf"; then return 0; fi
  # A SUITE PASSED STAYS PASSED ACROSS A LINT OR FORMAT FIX-UP (468 T24; the GM 2026-12-01: "if all of our unit tests have passed, but there were
  # linting errors, and then we fix the linting errors, then I don't think it's necessary to rerun the unit tests"): a fix-up's attempt the lane tells
  # to keep hooks (KARO_KEPT_ACROSS, its class table KEEPS) holds a suite green at its red attempt (hookrun.sh --across) at the key it was marked at,
  # its rendering read for the messages check; the suite's own key is not kept for the fixed code, so its next run runs it (stamp_for; repair r259,
  # 526 T03); HOOKS_ALL stands on nothing
  if [ -z "$all" ] && [ -n "${KARO_KEPT_ACROSS:-}" ] && ak=$(HOOKS_REACHED="$reached" "$root/tests/hooks/hookrun.sh" --across "$gitdir" "$1") \
    && kept_at "$1" "${ak%% *}"; then way=across; return 0; fi
  # A HELD SUITE ASKED AT ITS KEY FIRST (464 T65 part 2): with HOOKS_OWN a suite whose hook did not change is not run, but one unchanged at its own
  # key is counted as the full run counts it, so the run can tell whether every suite is green or unchanged - the one case it writes the hooks stamp
  way=run; [ -z "$own" ] || case "$picked " in *" $1 "*) ;; *) way=left ;; esac
}

# rust_cases <guard file>: whether the guard's cases are all in the Rust tests' case tables, which the check of the Rust crates runs, and the guard
# is started for real by test-guard-log.sh: such a guard owes no suite of its own (S3436)
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused
rust_cases() {
  grep -qsF "\"${1%.sh}\"" "$root/rust/guard/src/guards/case_tables.rs" && grep -qs "^fires ${1%.sh} " "$root/tests/hooks/test-guard-log.sh"
}

# stamp_for: for whom a green run writes the hooks stamp, into `stamp`: all, attempt (its own lane attempt) or none, and then `why`. It reads `unpicked`
# and `across`, the suites left and kept across a fix-up, `moved`, the words for a path changed meanwhile, and asks `messages_green` of a tier run.
# THE CORRECTNESS TIER'S STAMP (464 T65 part 2; the session's ruling, the record silent: the algorithmically safe route): a HOOKS_OWN run writes the
# hooks stamp only where every suite ran green here or is unchanged at its own key, never with a changed suite unrun, and only where the guard-messages
# check is green too, asked without failing the run (462 T603 keeps that red to the full run); the stamp skips the full run at make done and the batch
# gate, the area's key naming each file by its path in the tree so the lane's tree reads the stamp the tier's tree wrote.
# BESIDE A SUITE KEPT ACROSS A FIX-UP THE FULL RUN STAMPS FOR ITS OWN ATTEMPT ALONE (repair r259, batch lane-216; 526 T03): the kept suite did not run
# on the fixed code, so the landing this run is part of reads the stamp and no later gate does, which runs hooks-test and that suite, its own key left
# unmarked; with no stamp at all, the landing's own make land refused the push it had just gated (35 suites kept across fix-up 5871c8ef87, 2026-12-05 20:38Z)
# PROCESS: PUSH_NEEDS_GREEN_GATE.stamped_on_green
stamp_for() {
  stamp=all why=''
  if [ -n "$own" ]; then
    [ "$unpicked" = 0 ] || why="$unpicked suite(s) whose key moved but whose hook did not change since $own not run"
    [ "$across" = 0 ] || why="$across suite(s) kept across a fix-up, not run on the fixed code"
    [ -n "$why" ] || messages_green || why="the guard-messages check is red here - the full make hooks-test names it"
  elif [ "$across" != 0 ]; then
    if [ -n "${KARO_LANE_ATTEMPT:-}" ]; then stamp=attempt
    else why="$across kept across a fix-up and not run on the fixed code, and no lane attempt named to stamp for"; fi
  fi
  [ ! -e "$work/moved" ] || why="$moved"
  [ ! -e "$work/other-build" ] || why="run on develop's kept tools, other code than this tree's"
  [ -z "$why" ] || stamp=none
}

# stamp_said: what the run's last line says of the stamp, into `said`
stamp_said() {
  case $stamp in
    none) said="no hooks stamp written: $why" ;;
    attempt) said="hooks area stamped for attempt $KARO_LANE_ATTEMPT alone, $across kept across a fix-up and not run on the fixed code" ;;
    *) said="hooks area stamped"; [ -z "$own" ] || said="$said: every suite green here or unchanged at its key, the guard-messages check green" ;;
  esac
}
