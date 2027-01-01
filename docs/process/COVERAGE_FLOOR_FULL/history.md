## 2026-12-28: an `assert!`'s condition is bound to a local, so its message shares a line (S2734)

- **Weighed**: a further attempt after S2700, S2221, S2309, S2312 and S2397, not enough because S2700 moved only words alone, 11 of 173
  refused runs, and the others took away other causes of a second run. The choices: the condition bound by the tool; the
  message formatted ahead of the assert too, so that a long one also fits; `assert_eq!` as well.
- **Taken**: the first (`unrun_message_named`). Tried on the tree's own code it mends 798 of 807 `assert!` messages, and 136 files so
  rewritten compile and pass (`measurements/2026-12-28/s2734-bound-conditions/results.md`). At most 147 more of the 173 runs are spared.
- **Rejected**: the message formatted ahead - a passing run would pay for it, and a value that panics unless the assert failed would
  break a passing test. `assert_eq!` - a `let` could move its values or drop what they borrow, for 15 of 255 messages.
- **Reopens**: a bound condition is found that does not compile, or that changed what its test asserts.

## 2026-12-30: the hand-in finds the messages, not the checks before it (S3103)

- **Weighed**: a further attempt after S2700 and S2734, not enough because S2904 left their mend to a command the builder ran, a run of the checks
  each: 20 of a day's 376 runs. Where the message is found: in every `make builder-checks`, or once, by the hand-in's format.
- **Taken**: the hand-in (`unrun_message_named`), which mends what it can and refuses the rest. The rule's `RUST_FORMATTED_ON_COMMIT` entry of this
  day says why.
- **Rejected**: leaving the rest to the landing's coverage - one builder's line would hold up a whole batch.
- **Reopens**: a coverage red at promotion for an assert's message that a hand-in passed, once.

## 2026-12-31: the lines no test reaches are tested a tenth at a time, and the reader skips a generic's unused copy (S3324)

- **Weighed**: a first attempt at this trouble: 2,957 lines in 73 crates that no test of their own crate runs, found by the practice run of
  validation (F534.T04). **The cause**: only the landing tier asks coverage (`landing_tier_only`), and changes reached main without it.
  Beside it the reader listed lines that do run: a crate built into its own tests' dependencies names a generic it never instantiates,
  and that copy's zero calls were read as an unrun line.
- **Taken**: whole crates to about a tenth of the lines, for the price of the rest, each line reached by a test on values, or deleted where
  nothing calls it; the rest filed by whole crates, about 200 lines a task. `lcov_missed` drops a generic's zero-call copy where an
  instantiation of it on that line ran; one that nothing ran is still listed.
- **Rejected**: the falsely listed lines marked out of the count - `nothing_marked_out` stands. A test that starts a child process to reach
  `started()` of `core/src/program.rs` - the task asks for tests that start no program.
- **Measurements**: `specs/open/standalone-tasks/measurements/2026-12-31/S3324-uncovered/results.md`.
- **Reopens**: a line that no test runs is found that the reader no longer lists.

## 2026-12-31: a builder's checks measure coverage on no setting (S3422)

- **Weighed**: a further attempt after 489 T69, not enough because nothing enforced the rule: it left `BUILDER_COVER=1` as an opt-in, and S3328, no coverage
  task, used it for 7 minutes on 2026-12-31. **The cause**: the recipe offered by a setting what the rule gives to the landing tier.
- **Taken**: by `landing_tier_only`, unchanged: the setting leaves `make builder-checks`. A coverage red's repair runs `make crate-checks`, as before.
- **Rejected**: the setting refused but for a coverage task: such a task has `make crate-checks`, so nobody is left whom it would serve.
- **Measurements**: `docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-31/s3422-steps-without-a-row/results.md`.
- **Reopens**: a `cover-run` line of `make builder-checks` in the log, or a builder of no coverage task that runs `make crate-checks` for its coverage.

## A function generic over its caller's types keeps its body in a plain one, so that its lines are run as its own tests run them (2027-01-01, F538.T01, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T15, not enough because a case was left: its list of 2026-12-31 held lines that
  existing tests already drove, as `tiers.rs` line 228 in `an_attempt_keeps_its_gate_spans`. **The cause**: a closure inside a
  generic function is compiled once for each type or closure a caller hands in, and a copy that only other crates' callers use is
  never run by the crate's own tests.
- **Taken**: the generic function only converts what it is given and hands it to a plain one (`batches_of`, `of_lines`,
  `windows_of`, `within_seconds`, `Held::lent`), or names no closure (`held::made`).
- **Rejected**: a test per instantiation: it breaks again with the next caller's type.
- **Reopens**: a line run by a test of its crate still listed in a function that is not generic.

## Lines no test runs are filled with coverage runs alone, the lowest crate first (2027-01-01, F538.T22, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T15, not enough because a case was left: in F538 trial 2 (78 minutes, 2026-12-31) two ordinary test
  runs, 11.0 minutes, ran what the coverage run after them ran again, and the crates built on `karo_os` were built anew in 4 runs of 13.
  **The cause**: `docs/process/filling-coverage.md` asked for an ordinary run first and the checks beside the coverage, and did not say how
  many crates are built on one.
- **Taken**: the page's order: coverage with no run before it, the low crate finished first and alone, the others once, then the checks, which a
  clean coverage run already answers for (`keep_green`). The tool needed no change.
- **Rejected**: `make crate-checks` without its test step: a batch's fix-up gets its quick red there, and a crate with a `tests/` folder needs it.
- **Rejected**: coverage over every crate built on a low one: validation runs them all.
- **Reopens**: the next trial's minutes show an ordinary run that a coverage run repeats, or a low crate's users built anew more than once.

## A piece of coverage work files what the coverage page lacks and does not edit the page (2027-01-01, 538 T24, `own_lines_own_tests`)

- **Weighed**: a first attempt at this trouble: `docs/process/filling-coverage.md` (T15 of 538) asked its reader to mend it, and F538.T01
  did, which made its hand-in that of a change to our process. **The cause**: the page carries a `PROCESS:` line, so any edit of it owes
  what a process change owes.
- **Taken**: the page asks for a task by `make task-add` instead. The run's other two refusals are already told by `make builder-checks`
  since S3518 (`the_hand_ins_own_questions_are_asked_ahead`), which landed after that run.
- **Rejected**: a line in the builder's report: it wakes the coordinating session or is read by no one.
- **Measurements**: `measurements/2027-01-01/538-t24-page/results.md`.
- **Reopens**: a coverage piece whose commit edits the page.

## A binary past a thin main, and a test under `tests/`, are refused (2027-01-01, S1066, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T01, not enough because nothing enforced the rule: it wrote on the coverage page that a test under
  `tests/` counts for nothing. For the binaries' half, filed by 500 T84, a first attempt. **The cause**: the coverage run builds the library's tests alone, so a binary's lines and the
  tests under `tests/` stood outside the count with nobody told. The binaries and `tests/` counted too, against both refused.
- **Taken**: refused, before anything compiles, in a run of a crate's tests, of its compile or of its coverage. `hamlet.rs`, the one
  program it was filed for, left with the map project (F532.T40); of the 89 crates, none was refused on 2027-01-01.
- **Rejected**: counting them. Each `main` ends its process, so each of its lines would need a test that starts the program, and every
  coverage build would link every binary once more.
- **Rejected**: a line said and the run let go on: whoever waits on the run reads it when the run has ended, which is the wait complained of.
- **Measurements**: `measurements/2027-01-01/s1066-uncounted/results.md`.
- **Reopens**: a binary refused whose logic cannot stand in a library, or a test that only `tests/` can hold.

## A branch nothing can reach is taken out as its crate's lines are tested (2027-01-01, 538 T02, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T01, not enough because left by plan (a step of a job cut into steps): this is piece 2 of 13,
  the 211 lines of `task_brief`, `command_rules`, `round_marks` and `process_claims`. **The cause**: the lines landed before each crate was
  held to its own tests.
- **Taken**: a test for each line that can be reached. Where a pattern's group is always there, its dead `else` went (`matched_parts`), and
  the generic `each` hands a thread's panic to a plain function (`raised`), as F538.T01 did with its generic functions.
- **Rejected**: a dead branch kept with a test that forces it: nothing outside the test would ever take it.
- **Reopens**: the next validation lists more than 10 lines of these four crates that no later task brought in.

## A test that counts twice under one lock frees it for every copy before the second count (2027-01-01, S3394, `whole_gate_full`)

- **Weighed**: a first attempt at this trouble. **The cause**: `changed_lines_for` lets its lock go by closing the file, and a child
  another test thread forks keeps the copy till it execs; under load that outlasts the next count's 0.05 s, which then counts nothing.
- **Taken**: `count_lock_freed` in `cascade_tests.rs` before each later count; the hook process counts once, so the product stands. The
  crate's four lines no test reached are tested or, for a closure that could not run, written without one.
- **Rejected**: a longer `COUNT_WAIT_S`: it changes what a dispatch waits for, and load has no bound.
- **Reopens**: `a_wave_s_cascade_question_runs_one_diff_and_none_under_the_state_s_lock` failing again.

## The coverage page tells of a test's rule, of a closure never called, and of numbers that have moved (2027-01-01, 538 T26, `own_lines_own_tests`)

- **Weighed**: a further attempt after 538 T22, not enough because a case was left: F538.T02 followed the page and still lost two red `make builder-checks`
  (22 tests that named no rule), a probe test in the wrong branch (`make_only_hooks/interp.rs` 429) and a first coverage run. **The cause**: the
  page is written from what each piece met, and the earlier pieces met none of these three.
- **Taken**: each on the page where the work meets it. An old list is read at its own commit by `git show`, which needs no run.
- **Rejected**: a first coverage run to renew the list: step 4's run tells what the list lacks, once the tests are written.
- **Measurements**: `measurements/2027-01-01/538-t26-page/results.md`.
- **Taken**: of the notes judged again (S3625): Answers RN-096 with `direct_route_unasked`. Answers RN-096 with `landing_tier_only`.
- **Reopens**: a later piece's report names one of the three again.

## A generic function that ran for one type is not listed for its build for another (2027-01-01, S3395, `own_lines_own_tests`)

- **Weighed**: a further attempt after S3324, not enough because a case was left: `lcov_missed` skipped the copy built for no type (`p`),
  and a copy built for a second type was still listed, as `kept` in `tier_counts.rs`. **The cause**: the report names a generic once for
  each type it is built for, and the reader counted each name as a function.
- **Taken**: each symbol is read by `rustc_demangle` and its generic arguments left out (`names.rs`); a function is listed where no name
  of it ran. A closure keeps its number, so one nothing ran is still listed.
- **Rejected**: counting a line as run where any symbol on it ran: a closure nothing ran would pass on a line that runs.
- **Rejected**: a parser of our own for the symbols: `rustc_demangle` is the compiler's own reading of them.
- **Measurements**: `measurements/2027-01-01/s3395-generics/results.md`.
- **Reopens**: a function a test of its crate runs still listed for its types, or a closure or method nothing ran passed over.

## One coverage run tells failing tests and unreached lines together, and a repeat that can tell nothing new is refused (2027-01-01, 538 T27, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T22, not enough because nothing enforced the rule: `docs/process/filling-coverage.md` told
  trial 3's builder the order and F538.T02 took 19 runs all the same. **The cause**: the command skipped the report of a crate whose
  tests failed, cut what they printed, and left the order to the reader.
- **Taken**: a red test run is reported over the profiles it wrote, every failing test is shown with its output, and in a held tree a
  run that follows one with failing tests, with nothing but their files changed and none passed since, is refused with their
  `make rust-test` line (`cover/tries.rs`), which `COVER_OK` passes.
- **Rejected**: saying so and running: the words were already there, and trial 3's builder had read them.
- **Measurements**: `measurements/2027-01-01/538-t27-runs/results.md`.
- **Reopens**: a piece of coverage work takes more than 5 coverage runs, or a refusal is escaped for a run that told something new.

## A coverage task's brief and a red tell each unreached line with its code, its function and what did not run (2027-01-01, F538.T28, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T26 and F538.T27, not enough because left by plan (a step of a job cut into steps): the page told
  how to find moved numbers by hand, and the run after it still renewed them. **The cause**: a list holds numbers alone, of an older commit.
- **Taken**: `karo_gate_comments::unreached` annotates the lines. A red says them under `  ~ ` lines, which the lane reads no unit from, and
  tells a closure never called from llvm-cov's report. A `coverage: yes` task's brief carries its list by `git diff` from the commit the
  list says it was read at (a file the list's own commit mended: from that commit) and names the file.
- **Rejected**: a coverage run by the runner before each brief: minutes for each, where a diff takes none to speak of.
- **Rejected**: the lines in the brief's block: it is held near 2,000 characters.
- **Measurements**: `measurements/2027-01-01/538-t28-list/results.md`.
- **Reopens**: a coverage piece whose first coverage run only renews its numbers, or a listed line whose code is not what was unreached.

## `make ttt` names a task that took more than 3 coverage runs (2027-01-01, 538 T29, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T27, not enough because left by plan (a step of a job cut into steps): it logs each run with
  its task in `cover-runs.jsonl` for a count that nothing made. **The cause**: nothing counted a task's runs, so the 19 of F538.T02 passed
  unseen until its transcript was read.
- **Taken**: the report counts the log's runs of each task, a refused one left out since it builds nothing, and names one over 3 (all tests,
  after the mends, to confirm) on its screen line, at the head of its page and in its checklist. Every task, not only the four told whole.
- **Rejected**: refusing a fourth run: a run with lines still open has to go, and F538.T27 already says the order from the third.
- **Reopens**: a task over 3 in the log that a report of its stretch does not name.

## A closure no test could call gives way to a plain line as the lines of five crates are tested (2027-01-01, 538 T08, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T02, not enough because left by plan (a step of a job cut into steps): this is piece 8 of 13,
  the 210 lines of `records`, `measure`, `project`, `held_git` and `tree_rules`. **The cause**: the lines landed before each crate was held
  to its own tests.
- **Taken**: a test for each line that can be reached. Where a closure ran only for a real process, its work went to a plain function
  (`lines_of`, `locked`, `answered`), or the variable is read by `karo_text::env::opt`, which a test can leave unset (`ledger_hooks.rs`).
- **Rejected**: the lines that came after the list tested here too: they are filed as F538.T31, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these five crates that neither F538.T31 nor a later task holds.

## A coverage task's named tests run on the coverage build, and its lowest crate is held to go first (2027-01-01, 538 T33, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T22, not enough because nothing enforced the rule: trial 4 (F538.T08) ran `records` and `measure`, then
  edited `project` under both. And after F538.T27, not enough because a case was left: the `make rust-test` it sends a builder to built
  63 crates a second time, 622 processor seconds. **The cause**: the coverage run and the test run each keep a folder of their own, and the order
  between crates was told and not held.
- **Taken**: after a coverage run of the same hold, `make rust-test ONLY=` builds and runs in the coverage folder (`cover/part.rs`). In a task marked
  `coverage: yes`, a crate built on another of its crates is refused until that one is clean as it stands (`cover/order.rs`).
- **Taken**: nothing for the kept folder, which compiled only what had changed: a new dependency of `karo_lane_facts` had given 15 crates new units.
- **Rejected**: every test run in the coverage folder: instrumented tests are slower, and each tree would build a second set.
- **Measurements**: `measurements/2027-01-01/538-t33-once/results.md`.
- **Reopens**: a task's `make rust-test` compiles in the ordinary folder what its coverage run had compiled, or `COVER_OK` passes the order more than twice a task.

## A closure built for a call that never comes is made by a named function as the lines of five more crates are tested (2027-01-01, 538 T09, `own_lines_own_tests`)

- **Weighed**: a further attempt after F538.T08, not enough because left by plan (a step of a job cut into steps): this is piece 9 of 13,
  the 227 lines of `land_hand_in`, `lane_tier`, `split`, `lane_runner` and `process_review`. **The cause**: the lines landed before each
  crate was held to its own tests.
- **Taken**: a test for each line that can be reached. Where a closure is called only as a thread panics or a write fails, or is handed to
  what a test cannot start, a named function gives it (`lost`, `said`, `no_of`, `recorded_in`, `tick_env`), and a test calls that.
- **Taken**: a stand-in's closure that no case calls is a named function too, with one test that calls it (`no_tree` in
  `promotion_fix/tests.rs`), and a stand-in's branch that no test took is gone (`ByFile`).
- **Rejected**: the lines these crates gained after the list was read, tested here too: they are filed as F538.T39, so that this piece ends.
- **Reopens**: the next validation lists more than 10 lines of these five crates that neither F538.T39 nor a later task holds.
