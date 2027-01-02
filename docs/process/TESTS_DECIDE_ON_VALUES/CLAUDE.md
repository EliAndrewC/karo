A test costs no more than its proof needs: a unit test of the Rust tooling hands its code values and starts no process

- `no_process_started`: a unit test starts no `git`, `make` or other program. The code reads the repository, the files and the clock in
  one place and decides on what was read, and the test hands those values in. Where the code asks git as it goes, the test's git is
  held in memory (`rust/guard/shared/held_git/`), and a launcher or another program is answered by a stand-in. A described world
  (`rust/gate/crates/task_tree/src/told.rs`) stops the test at a program that it neither answers nor names, `make` on a real Makefile apart.
- `unknown_git_stops_test`: the git in memory stops the test at an option it does not know, never answers by guess. What it does
  answer is held to the real git by scripts run on both. Instead: teach it the command, with its step in those scripts.
- `real_git_tests_kept_few`: a test that only a real program can answer stands in its module's own `e2e` test module, at most 5 a module
  (a GUESS), with a comment saying why nothing stands in for it. `make rust-test` and `make builder-checks` count the tests of each module
  that start the real git, in an `e2e` or not, and refuse a crate that the change touches where one holds more. Promotion is not red for
  it: it files the crate as one task. The modules past the cap on 2026-12-28 keep their own number, which only goes down
  (`rust/gate/crates/rustc/src/rustc/git_starts_standing.txt`, its rows from `make test-times CRATE="<dir> ..." GIT=1`).
- `slow_test_rewritten`: most unit tests take under 1 ms, a norm asked of whoever writes one (question 5 of `docs/process/rust-code.md`) and refused by no run. A unit test of 100 ms or more is rewritten. One of 10 ms or more is too, unless a reason stands with it. A
  slow test is not moved to a later stage instead, and one taken out is mapped to the test that now checks its decision. A NEW test past either bar turns its
  builder's own run red, as a failing one does, `make rust-test` as `make builder-checks`, and no green of the crate is kept. A comment directly above it lets it by: `// SLOW: <why>` under
  100 ms, and at any time the checklist `// SLOW, SIGNED:`, the seven lines of `rust/gate/crates/rustc/src/rustc/new_slow/checklist.txt`, which the refusal prints. A line left out, or a yes to one of the
  first four, passes nothing. The seventh is the time the test should take and the counts that give it, worked out from what it proves and not from its time
  (`docs/process/question-lists/expected-times.md`): a signed test over 3 times that (a GUESS), and 10 ms or more, is refused all the same. A test that a change alters is only named; one only moved is neither. The rows of `F491/kept-slow/` pass no new test and take no new row.
  - A test slow in that run is timed again alone, at most three times, each between two runs of a fixed loop that shows the load, which is divided out, but never below the test's own
    processor time; it is past a bar where every run was. Where the loop waited for other work past three times over, its processor's own slowness taken out, it must be twice past its bar, or past it by its processor time, and with the load not known ten times past: one between is named as unsure.
- `cheaper_form_sought`: of any slow test it is asked what takes its time, and whether a cheaper form gives nearly all its value: one case
  and not a sweep, two directions and not four, one axis of a table and not the product.
- `property_still_proved`: the smaller form drops size and repetition, never what the test asserts.
- `heavy_test_one_off`: a test that needs gigabytes of memory is no unit test. An integration test that heavy is a one-off, run by hand on
  purpose, and never part of a builder's checks, promotion or validation. No bar in bytes is set: none is measured.
- `shell_suite_real`: a guard's shell suite, unlike a unit test, runs the real `make`, git and shell in a scratch directory, not a mock of
  them, and only when what it tests changed (`HOOK_SUITES_RUN_BY_CHANGE`).

A test is never given the running program to start again (`karo_os::own_program`; `check tree-scans` refuses a bare read of its path), and one run of tests has at most 512 processes and threads (a GUESS). No other check holds the first rule outside a described world, `slow_test_rewritten` for a test that stood before or is changed, or those from `cheaper_form_sought` on; whoever writes or reviews the test does. No escape for any rule but the two comments.
