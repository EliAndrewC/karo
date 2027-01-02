## Piece 13 is handed in with what its tests reach, and the rest filed as a task of its own (2027-01-02, 538 T13, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T12, not enough because left by plan (a step of a job cut into steps): piece 13 of 13 holds `process_checks`,
  `questions`, `land_filing`, `guard`, `upkeep` and `check_rounds`. **The cause**: failure branches and closures that no test gave or called.
- **Taken**: the lines of `guard` and `upkeep` and most of `questions` and `land_filing` are run by a test of their crate; closures no test could call
  became named functions (`named`, `wall`, `slept`) or plain code. `check_rounds` ran clean unchanged. The rest is F538.T51.
- **Rejected**: holding the hand-in for `process_checks`: its 72 lines need their own fixtures, and the done part would wait on them.
- **Reopens**: the next validation lists more than 10 lines of these crates that neither F538.T51 nor a later task holds.

## The lines four crates gained after a piece's list was read are tested by values their tests already reach (2027-01-01, 538 T31, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T08, not enough because left by plan (a step of a job cut into steps): it filed as `F538.T31`
  the lines of `records`, `measure`, `project` and `tree_rules` that came in after its list was read. **The cause**: these lines landed
  before each crate was held to its own tests.
- **Taken**: a test of its own crate for the listed lines, and two test helpers made so that no line of theirs waits on a failure (`line` in
  `task_origins/tests.rs`, `verdict` in `main_tree_hooks/tests.rs`). No code outside tests changes.
- **Rejected**: testing here lines these crates gain after `F538.T31`'s list: the next validation lists them, and this task would not end.
- **Reopens**: the next validation lists more than 10 lines of these four crates that no later task brought in.

## The lines of `lane_watch` and `measure_usage` that landed after a piece's list was read are tested as a task of their own (2027-01-01, 538 T46, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T04, not enough because left by plan (a step of a job cut into steps): its list was read before
  `queued_shown`, `ttt/repeats.rs`, `yaml_errors.rs` and others landed. **The cause**: new code lands in crates whose pieces are done, and only the batch
  gate's coverage asks its lines.
- **Taken**: each line `make rust-recheck STEP=cover` listed on 2027-01-02 for the two crates is run by a test of its crate. Closures no test
  could call gave way to functions (`given` in `yaml_errors.rs`, `unread` in `validations.rs`) or, in tests, to functions of the standard library.
- **Rejected**: a change to the gate that asks a builder for coverage: the GM ruled it the landing's alone (489 T69).
- **Reopens**: the next validation lists more than 10 lines of these two crates that no later task brought in.

## The lines that came into three crates after piece 5's list was read are tested (2027-01-01, 538 T47, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T05, not enough because left by plan (a step of a job cut into steps): lines landed in `karo_queue`,
  `karo_gate_checks` and `task_tick` after its list was read. **The cause**: a branch or closure that only a failure or an unusual state runs.
- **Taken**: each line is run by a test of its crate; a branch no test could reach became plain code, as `after_under_way` of `clear_way.rs` is.
- **Rejected**: leaving the unreachable `continue` lines and closures: the floor has no escape but to test or delete them.
- **Reopens**: the next validation lists more than 5 of the lines `F538.T47.md` names.

## A failure closure gives way to a named function or a decision made on values as the lines of pace, land_carry and plan are tested (2027-01-01, 538 T48, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T06, not enough because left by plan (a step of a job cut into steps): T06 handed in what its tests
  reached and left `pace`, `land_carry` and 21 lines of `plan`. **The cause**: failure closures and branches that no test brought about.
- **Weighed**: every case: 109 listed by the coverage runs of 2027-01-01, 98 mended, 11 filed as F538.T52.
- **Taken**: each is run by a test of its crate, or gone: closures no test could call became named functions (`unstarted`, `unfiled`, `write_at`,
  `named`), and a decision on git's exit became one on values (`stopping`).
- **Rejected**: laying in git the moved-features scenarios that the last 11 lines need: they are filed as F538.T52, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these three crates that neither F538.T52 nor a later task holds.

## The lines that came into three crates after piece 11's list was read are tested (2027-01-02, 538 T50, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T11, not enough because left by plan (a step of a job cut into steps): lines landed in `tree_walk`,
  `task_tree` and `measure_session` after its list was read. **The cause**: branches and closures that only a failure or an unusual command runs.
- **Taken**: each line is run by a test of its crate; the `panic!` of a test's own `let`-`else`, which no passing run reaches, became
  `unwrap_or_default` before the assertion that already catches it.
- **Rejected**: new code to make `committed` or `based` fail: a directory where the note is written and an index lock bring both about.
- **Reopens**: the next validation lists more than 5 of the lines `F538.T50.md` names.

## The lines of piece 13 that its first hand-in left are tested, with closures no test could call made named functions (2027-01-02, 538 T51, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T13, not enough because left by plan (a step of a job cut into steps): it filed the lines of `process_checks`,
  the daily helper's reworder and a few filing lines as F538.T51. **The cause**: these lines stand in failure branches and closures that no test gave.
- **Taken**: each listed line of `process_checks`, `land_filing`, `questions` and `guard` is run by a test of its crate. Where a test could not call a
  closure it became a named function (`maker`, `filer`, `stood`, `settling`, `spanned`), and `foretold.rs`'s branch that nothing could miss became a plain line.
- **Rejected**: leaving `guard`'s and `questions`'s later lines to another task: they were few, in crates already open.
- **Reopens**: the next validation lists more than 10 lines of these four crates that no later task brought in.

## An arm no caller could reach goes as the last lines of land_carry that T48 left are tested (2027-01-01, 538 T52, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T48, not enough because left by plan (a step of a job cut into steps): T48 filed 11 lines of
  `land_carry` that need a history or a moved-features scenario laid in git. **The cause**: no test gave a base with ticked tasks already, a tip
  holding a task as a ticked line alone, or a history merged beside a part; the moved-file tests of `pick/tests/e2e.rs` do not reach
  line 153 of `pick.rs`, their commit being written again onto HEAD before the question is asked; and `standalone_id` read again a path `laid` had already read.
- **Taken**: `laid` hands `standalone_tasks` the id it read, so `standalone_id` is gone; the other lines are each run by a test of the crate.
- **Rejected**: a test of `standalone_id` alone for its feature arm: no caller could give it such a path.
- **Reopens**: the next validation lists more than 3 of the lines `F538.T52.md` names.

## A refused coverage run is not kept as the answer of its code, and the page says a one-line choice needs both sides (2027-01-01, 538 T45, `own_lines_own_tests`)

- **Weighed**: a first attempt at both troubles, seen in 538 T03: `look()` of `several.rs` folded into one line with a side untested, and a refusal
  of `lane_dispatch` printed again after `task_add` ran clean. **The cause**: a line counts as run by either side, and `last-run.sh` keeps any red
  by the code, while a refusal of 538 T27 or T33 turns on runs, not code.
- **Taken**: both refusals leave the state file empty (`held_off`, `cover/tries.rs`); `filling-coverage.md` asks a case for each side.
- **Rejected**: telling the page's reader to give `LAST_RUN_OK`: it leaves the wrong answer in place.
- **Measurements**: `measurements/2027-01-01/538-t45-refusals/results.md`.
- **Reopens**: a coverage refusal printed again after what freed it.

## The closing run of the coverage overhaul finds three listed lines reworded and still untested (2027-01-02, 538 T16, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T05 and 538 T48, not enough because of a plain bug: each turned a test's `panic!("..")` into a `panic!()` on a
  line of its own, which no passing run reaches. **The cause** of three red tests of `rustc` in the same run: they read `COVER_OK` from the process, so
  the words given to the coverage run passed the runs they expect to be held.
- **Taken**: the three are one assertion each; `escape` of `cover/tries.rs` reads by `karo_text::env::var`. None of the 2,924 listed lines is untested.
  The figures: `specs/open/features/538-coverage-overhaul/measurements/2027-01-01/closing-run/results.md`.
- **Rejected**: looking the run's lines up in the list by number alone, which calls a reworded line new.
- **Reopens**: the next validation names a line of that list.

## The 81 lines that came in after the coverage list was read are tested (2027-01-02, 538 T53, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T50, not enough because a case was left: code landed after the list of 2026-12-31 was read, and the
  closing run at eb34105af98 found 81 such lines of T53's in 11 crates. **The cause**: only the landing gate asks coverage, so a line landed by
  another route or after a list stands untested till a closing run.
- **Taken**: each line is run by a test of its own crate. `calm::piece` became `calm::timed(&calm::PIECE)` and the retry of `cpu::ended` became
  `interrupted`, so that tests on values reach them; a closure that no case could call in a test became a function of `std` (`str::is_empty`).
- **Rejected**: a test that times the whole piece of work of `calm`: 70 ms of shell for one line.
- **Reopens**: the next closing run lists more than 5 lines of these crates that code landed before 538 T53 brought in.

## The 8 lines of three crates that waited on a held tree are tested (2027-01-02, 538 T54, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T53, not enough because left by plan (a step of a job cut into steps): it split off the 8 lines of `core`,
  `measure` and `measure_time` while S1270 edited those crates. **The cause**: only the landing gate asks coverage.
- **Taken**: each line is run by a test of its own crate, mostly inside the test of its neighbor; no production line changes.
- **Rejected**: new tests with a repository of their own for `task_origins`: `the_report_is_read_from_the_repository` already builds one.
- **Reopens**: the next validation lists one of the lines `F538.T54.md` names.
