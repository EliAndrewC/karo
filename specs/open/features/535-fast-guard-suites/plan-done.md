# 535-fast-guard-suites - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-31 -->
### D1. The reach is narrowed in promotion's pick, by a rule of the derivation (T01, T02; FR-014 to FR-016)

Promotion picks suites in `make hooks-changed`: by `karo-guard deps --own` (`rust/guard/src/suite_tools/deps/own.rs`), and by the list of suites that passed on
older tools (`hookrun.sh --owed`, S2882). T01 says which of the two woke each suite before it changes either. A file leaves the pick by a rule read from code, never by a list of names
(`HOOK_SUITES_RUN_BY_CHANGE.derived_from_code`). The key that validation goes by stays as it is, so what promotion leaves out still runs there once validation is on.

- Followed: a shared module wakes its direct readers alone (467 T38), and `doubt_runs_it`. S2882's second run stays for a suite whose guard's Rust did change.
- Each narrowing is held to a replay: the 20 promotions of that night, and the reds S3317 names (r785 to r801). A suite truly red there that the old pick ran is still picked.
- Turned down: picking by what a suite read when it was last green. That record is what counts a file read in passing.

<!-- plan-archive: archived 2027-01-01 -->
### D2. Over the bar, a suite is judged by a run alone, with the machine's load taken out (T07, T08; FR-009)

The run beside others comes first, and one within the bar ends there. A suite past it runs again alone, up to twice (GUESS), and its least time counts. A fixed piece of
work is timed just before and after; where it runs slower than on a calm machine, the bar rises by that ratio. 536 needs the same piece of work (its FR-008): whichever feature
lands first puts it in a shared crate, and the other calls it.

- Turned down: processor seconds. Load moves them little, but they do not see a sleep or a wait that runs out, two of FR-008's four usual causes.

<!-- plan-archive: archived 2027-01-01 -->
### D4. The builder's run of a suite comes back, for three kinds of change (T07, T08; FR-008)

S2462 took that run out of builders on 2026-12-30: it had cost them 496 minutes over 354 runs on 2026-12-28 (measured 2026-12-30 (`make builder-steps-cost DAY=`, S2462's entry in `docs/process/GUARD_MESSAGE_TERSE/history.md`)). FR-008 changes that
decision, and T08 enters it in that history. What is different now:

- **When it is owed**: only where the change touches the suite's own files (its `test-` file or shard, and any file of cases that this suite alone sources, as `sync-with-main-cases.*.sh`), the
  guard's script or the guard's own Rust module. A helper that several suites share, a shared module or the harness owes nothing; promotion runs those suites, and S2050 sees them grow.
- **How**: `make builder-checks` runs it, on the guard built from the tree where its Rust changed and on the kept one where not, and writes its green and its time beside the
  crates' greens. The hand-in runs nothing and refuses where that green is missing (`CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in`).
- **Its row**: both commands are marked `out` in `builder-steps.json`, and a step that is out returns only with the GM's words, dated
  (`BUILDER_STEP_WEIGHED.taken_out_stays_out`). They are, for its `returned`: `the GM 2026-12-31: "..."`, with these words whole: "making it so that our mechanical checks kind of detect when these kinds of things get really long and stop
  that from happening". T07 puts the row back with S2462's figures,
  and T08 puts in what T07's days as a note have shown.
- **Since then**: the step's reader refused T07's run and S3368 took it out. The GM brought it back on 2026-12-31, and S3407 holds that work and their words. It judges each suite
  by D7, in place of the flat `suite-bar-s` that a revert brings back, and puts that in the rule `long_suite_split`. T08 weighs what the lone runs
  add to a builder's wait before it refuses anything.
- T07 only names a slow suite; T08 makes it a refusal, once the bar and the step are weighed. Where the step's reader refuses it, the task
  stops and the session asks the GM.
- Turned down: refusing at promotion, which the spec rules out.

<!-- plan-archive: archived 2027-01-01 -->
### D5. One list holds every suite past the bar (T07, T08, T10 to T15; FR-010)

`tests/hooks/slow-suites.txt`: a line a suite, with its time and either `standing` or its reason answered against the four usual causes. A `standing` time only goes down;
the other is raised only with a new reason. A task that makes a suite fast takes its line out. It follows `git_starts_standing.txt`, which does this for tests that start git.
Whichever task first needs the list makes it; T07 added the `standing` lines it has, by the flat bar of that day.

T21 makes the lines again from the expected times: a suite past its bar gets a `standing` line at its least green time, and a suite on it that is within its bar loses its line unless the line holds a reason answered against the four usual causes: such a line stays. A suite within its bar is never named or refused for its line. S3407 adds no line.

