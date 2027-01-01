Every guard has a suite that runs, and a change runs again only the suites it can affect, side by side

- `suite_on_no_roster_refused`: every guard has a suite, and every suite is on the roster of `make hooks-test`. A guard with no suite, or a
  suite that no name on the roster runs, fails the run, and the message names the fix. No escape. A guard whose cases are a table of the Rust
  tests (`case_tables.rs`) has its suite there, where `test-guard-log.sh` starts it for real: promotion runs the table where the guard or a
  shared module it reads changed (`tests_of` in `rust/guard/Cargo.toml`), and a builder by `make rust-test CRATE=rust/guard ONLY=guards::case_tables`.
- `affected_alone`: `make hooks-test` skips a suite that went green on the content it depends on now. A change that reaches no suite
  runs none, and a full gate then skips the whole target (`PUSH_NEEDS_GREEN_GATE.hooks_test_skipped`). `HOOKS_ALL=1` runs every
  suite; `SUITE=<guard>` runs that guard's. A lane's fix-up attempt also skips the suites `CHECKS_RERUN_ONLY_WHAT_CHANGED` keeps.
- `unread_variable_refused`: `make hooks-test` given a variable it does not read (`HOOKS_ONLY=`) runs nothing and names `SUITE=<guard>`.
  Under another make, only a `HOOKS_` name is judged. No escape.
- `derived_from_code`: what a suite depends on is worked out from code, through every helper it reaches, never listed by hand. A name
  in a comment or a docstring does not count.
- `doubt_runs_it`: a dependency that may be there counts as one. `sync-with-main.sh`'s suite is held to all of `scripts/` and the
  `Makefile`.
- `read_when_green`: a suite recorded as it went green is skipped while every file it read then is unchanged, whatever the derivation says.
- `derivation_tested`: `karo-guard deps --check`, a step of `make static`, holds the derivation, its shared helpers' reach too, to the real tree.
- `green_kept_by_content`: a suite's last 6 greens are kept (a GUESS), each by its content. One whose files changed before it ended
  keeps none.
- `pass_outlives_its_run`: in `make hooks-changed` each suite, and each shard, keeps its pass as it ends, older tools or not. A run started
  again in that tree, after a kill or a red, runs only what had not passed on the same content and the same tools. One that `HOOKS_NAMED`
  names runs all the same.
- `own_hook_at_tier`: `make hooks-changed`, the correctness tier's run, runs the suites of the hooks whose own sources changed since
  `develop`, and skips one of them only on a green of the tier's own. The `Makefile` counts only for a suite that can read the tree's
  own, by its name or by a make started there. The compiled code of other hooks that a suite starts is its own source too: each guard it
  starts by a computed name, and the gate's crates behind the words that it or its script hands `karo-gate.sh`. On tools older than the tree, a guard's change in Rust puts its suite off to the first
  promotion whose tools hold it, a suite changed with it too, where `develop` has both as well. `HOOKS_NAMED=<guard>,...` adds suites; one that passed on older tools is added by
  `CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion`.
- `suites_in_parallel`: up to 8 suites run at once, and the shards of a suite named by `SUITE=`; `SUITE=<guard>.<k>` runs one shard. One that fails only beside others is run alone, never retried.
- `long_suite_split`: a suite past its bar - over 3 times (a GUESS) its own expected time (`tests/hooks/expected-suites.tsv`) and at least 1 s (a GUESS) more - is
  refused (`long_suite_refused`) and may be split into shards, kept where the whole run gets shorter. No number of seconds holds for all.
- `long_suite_refused`: `make builder-checks` runs a suite where the change touches its `test-` file or shard, cases that it alone sources, its guard's
  script or its guard's own Rust module, and where it touches a file that the suite's opening comment says it tests: named there by its path from `scripts/`, or under a path of its
  line `# Reads every file of: <path> ...`; a suite that only runs over a shared file is owed none by it, and `karo-gate.sh` owes none. A red one is red there, or only shown where it ran on a kept guard older than the
  tree. One past its bar (`long_suite_split`) with the machine's load taken out is run again alone, twice at most, the shorter judged, and still past it is refused as a red one is, with both times and the usual causes: make it faster.
  A hand-in that goes on after a stop is refused for a suite edited since with no green run (`CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in`). A builder always runs the tests of the code it changed: a slow suite is made faster (F535), and its run is never
  put off or taken out for what it costs. Those are the tests of its own work; every other suite a shared file reaches is completeness, and promotion's. Of its time, a wait is measured and the load does not shorten it. A suite in `tests/hooks/slow-suites.txt` is held to its own time there and a quarter (a GUESS) more; one with neither that nor an expected time is said to have
  none and is not called slow. No escape.
