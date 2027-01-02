## Only a crate's test program is built for coverage, so its dependencies come from the shared cache (2027-01-01, 538 T41, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T33, not enough because a case was left: it found that new numbers, and no sweep, made `measure`'s
  coverage run compile 27 crates, and mended nothing there. Trial 5 met it again: 24 crates, 562 s. **The cause**: coverage's flags were on every
  library of ours, though only a crate's own test program is counted, so no library was the one the shared compiler cache holds.
- **Taken**: the flags go to a compile of tests alone (`cover/instrument.rs`), and a coverage build asks the cache as any other. 43 crates in 564
  processor seconds became 67 in 145, 65 of them served, with the same answer.
- **Rejected**: instrumented libraries compiled by promotion into the cache: a second compile of every library at each promotion, for a count nobody reads.
- **Rejected**: coverage in the tree's ordinary folder: cargo cannot tell an instrumented test program from a plain one.
- **Measurements**: `measurements/2027-01-01/538-t41-first-build/results.md`.
- **Reopens**: under 60 of 100 libraries served in coverage builds (a GUESS), or a coverage red that lists a library line its crate's tests ran.

## A closure no test could call gives way to a named function as the lines of five more crates are tested (2027-01-01, 538 T10, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T09, not enough because left by plan (a step of a job cut into steps): this is piece 10 of 13,
  the 204 lines of `lane_facts`, `lane_snapshot`, `lane`, `rustc_base` and `lane_base`. **The cause**: the lines landed before each crate
  was held to its own tests.
- **Taken**: a test for each line that can be reached, the lines added since the list too where small. A closure run only as a write, a
  link or a spawn fails went to a plain function a test calls (`put_back`, `read_back`, `wrote`, `cloned`, `started`).
- **Rejected**: the closure of `eject_twice` in `lane_snapshot`'s `red.rs`, added since the list, tested here too: it is filed, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these five crates that no later task brought in.

## The one closure of `eject_twice` that no test reached is run by a test of a task pinned twice (2027-01-01, 538 T43, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because a case was left: the `ask` closure of `eject_twice` was added after that
  piece's list was read. **The cause**: a list holds the lines of one commit, and code landing after it brings its own.
- **Taken**: `a_task_pinned_before_is_asked_of_the_round_arbiter` hands a task in twice, with an earlier `eject` line, and reads the
  round arbiter's ask on the owed line.
- **Rejected**: lifting the closure to a named function: a test of the whole ejection reaches it, in a world that was already there.
- **Reopens**: `red.rs` of `lane_snapshot` is listed for these lines again.

## A failure closure at several sites is made by one named function as the lines of three more crates are tested (2027-01-01, 538 T03, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because left by plan (a step of a job cut into steps): piece 3 holds three other
  crates. **The cause**: a closure in `map_err` or `or_else` that runs only on a failure or in the gate's own program is a function no test calls.
- **Taken**: in `lane_dispatch` the failures' words are made by `said`, `shown` and `at` of `failed.rs`, each tested once for all its sites, as
  `at_path`, `named` and `said_of` are in `task_add`; the `gate::exe()` closures are one choice on values, `in_program`, tested in the gate's program and out of it. Every line of the three crates is run.
- **Rejected**: a fixture for each failing write: most need a filing driven to a failing system call.
- **Rejected**: filing the lines whose sweeps run on threads as a task of their own: a run at an hour's poll tells them by what it does.
- **Reopens**: the next validation lists more than 10 lines of these three crates that no later task brought in.

## A branch or a closure that no test could reach gives way to plain code as the lines of four crates are tested (2027-01-02, 538 T04, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because left by plan (a step of a job cut into steps): piece 4 of 13, 249 lines of `lane_watch`,
  `measure_usage`, `review_ledger` and `event_log`. **The cause**: these lines stand in branches of a failed write, a torn line or an empty list, and no test gave one.
- **Taken**: each line of the list is run by a test of its crate. What no test could reach went: two dead branches of `make ttt` (`ttt.rs`, `why.rs`)
  with the word `make-tried`, the refusal in `fate` where git lists no worktrees, now one condition, and closures of a failed read or of the live watch,
  which are made by functions a test calls (`not_read`, `outrunning`).
- **Rejected**: testing here the lines that came into `lane_watch` and `measure_usage` after the list was read: F538.T46 holds them, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these four crates that neither F538.T46 nor a later task holds.

## A failure closure that no test could reach shares a named function with one a test does as the lines of four more crates are tested (2027-01-02, 538 T05, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T04, not enough because left by plan (a step of a job cut into steps): piece 5 of 13, 231 lines of `karo_queue`,
  `karo_gate_checks`, `trials` and `task_tick`. **The cause**: these lines stand in closures of a failed read, write or thread and in branches of a file
  that is gone or malformed, and no test gave one.
- **Taken**: each line of the list is run by a test of its crate. Where a test cannot bring the failure about, its closure became a function that a test
  calls or that a reached failure shares (`joined` in `checks.rs` and in `late.rs`, `told` in `outside_sets.rs`, `or_raised` in `tick.rs`, `unfiled` in `opened.rs`).
- **Rejected**: testing here the lines that came into `karo_queue`, `karo_gate_checks` and `task_tick` after the list was read: F538.T47 holds them, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these four crates that neither F538.T47 nor a later task holds.

## Piece 6 is handed in with what its tests reach, and the rest filed as a task of its own (2027-01-01, 538 T06, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T03, not enough because left by plan (a step of a job cut into steps): piece 6 holds five other
  crates. **The cause**: a closure that runs only on a failure, and code landed after a list was read (`brought` of `after_script.rs`).
- **Taken**: the lines of `hooks`, `programs/common` and most of `plan` are tested; `pace`, `land_carry` and the rest of `plan` are F538.T48.
- **Rejected**: one hand-in for all five crates: its size fills a builder's context.
- **Reopens**: the next validation lists more than 10 lines of `hooks` or `programs/common` that no later task brought in.

## The library of a crate whose tests reach it through another crate is built for coverage too, as the lines of five crates are tested (2027-01-02, 538 T07, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T41, not enough because a case was left: it built for coverage the test programs alone, and the end-to-end
  tests of `lane_batch` (`whole_run` in its `src/tests.rs`) drive its run through `lane_snapshot`, which is built on its library. **The cause**: that
  library was plain, so 435 lines in 24 files that those tests run were listed as reached by none (this task's coverage run of 2027-01-02).
- **Weighed**: a further attempt after 538 T05, not enough because left by plan (a step of a job cut into steps): piece 7 of 13, 243 lines of
  `lane_batch`, `rustc`, `reviews`, `measure` and `run_state`.
- **Taken**: `THROUGH` in `cover/instrument.rs` names `karo_gate_lane_batch`, whose library the wrapper compiles with coverage's flags. Each line of
  the list, and those `lane_batch` and `rustc` gained since, is run by a test of its crate; closures no test could call became named functions.
- **Rejected**: finding such crates from the manifests at each build: one crate of the workspace is so tested, and a search would stand for it alone.
- **Rejected**: `lane_snapshot`'s sources compiled into `lane_batch`'s tests: its 20 files name every module by `crate::`, which there is another crate.
- **Rejected**: new tests in `lane_batch` for lines its tests already run.
- **Reopens**: a coverage red that lists a library line its crate's tests ran, or the next validation listing more than 10 lines of these five crates
  that no later task brought in.

## A closure no test could call gives way to a named function as the lines of four last crates of piece 11 are tested (2027-01-02, 538 T11, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because left by plan (a step of a job cut into steps): piece 11 of 13 holds `land_run`,
  `task_tree`, `tree_walk` and `measure_session`. **The cause**: closures of a failed read or start, which no test brought about.
- **Taken**: each line of the list is run by a test of its crate; where a test cannot bring the failure about, the closure became a function a
  test calls (`unpooled`, `unstarted`, `freed_or_why`) or one path that a reached failure shares (`resumed`).
- **Rejected**: testing here the lines these crates gained after the list was read: a task of their own holds them, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these four crates that no later task holds.

## A closure of a failed read, write or spawn gives way to a named function as the lines of five more crates are tested (2027-01-02, 538 T12, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T10, not enough because left by plan (a step of a job cut into steps): this is piece 12 of 13,
  the 212 lines of `measure_where`, `karo_base`, `task_base`, `arbiter` and the session guard. **The cause**: the lines landed before each
  crate was held to its own tests.
- **Taken**: a test of its own crate for each listed line, and for those `log_starts` and `origin_of` gained since. Closures no test could
  call became `failed` of `box_log.rs` and `stored.rs`, `overflow` and `unrun`.
- **Rejected**: leaving the later lines of `task_base` and `measure_where` to a task of their own: they were a few, in crates already open.
- **Reopens**: the next validation lists more than 10 lines of these five crates that no later task brought in.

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
