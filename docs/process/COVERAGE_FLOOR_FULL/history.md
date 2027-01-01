## 2026-12-22: the binaries' lines are owed too (500 T84)

- **Weighed**: `own_lines_own_tests` as the coverage step has it, a crate's library tests alone, against the decision, the whole suite with
  nothing deselected.
- **Taken**: the decision stands, no ruling having narrowed it; the step's leaving out a binary's lines and tests is a fault of the code,
  filed as 500 T90.
- **Rejected**: the rule brought to the code: a program's lines could stand untested on main with nobody having let them off.
- **Reopens**: 500 T90 finds a binary whose lines no test of its crate can run.

## Where the code and the text disagreed at the close-out (500 T61, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `9. The verification and iteration rules, as ruled` in `part-3.md` (500 T72): lines 76-78 tell as current a Python floor and an exempt record that lists engine files. `docs_mechanism.rs` (500 T72): `prescribed` refuses with "the floor is `coverage report --fail-under=100` in the Makefile: describe that". `exempt_claims` in `docs_mechanism.rs` (500 T72): line 138 reads only `.py` files under `l7r`. `How the Rust code is written` in `rust-code.md` (500 T86): lines 45-46 allow an unreachable boundary call an exclusion from the count. `coverage.rs` (500 T88): `judged` drops any sentence holding a negation word anywhere, even one that does not negate the ask.
- **Taken**: for 500 T86 and 500 T88 the text stands and the code is to follow; 500 T72 retires the Python relics, and `exempt_record` leaves the card with them.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session reading it looks for a floor and exemptions that are not there and is not told of the Rust one; an author it refuses is told to write a false description of the floor, and a document describing the retired Python floor as current passes; a Rust module whose comment claims it owes no coverage is never caught by this check, though the cover step still asks its lines; an author following the document marks production code out of the coverage build, and no check refuses that form; a wrong write passes: a note saying "Run coverage before you hand in, do not skip it" reaches the builder with no `COVERAGE_ASK_OK`.
- **Reopens**: code in a language other than Rust brought under the floor (500 T72); builders' notes that only decline a coverage
  run refused because the negation stands away from the ask (500 T88); for 500 T86, as the entry of 2026-08-31 says.

## Code no test can reach: left inside, or lifted out (2026-08-28, 503 T43)

- **Weighed**: a function inside another left there and tested through a long setup, against moving it out to where a test can call it.
- **Taken**: `nothing_marked_out`, its second half. The GM's words: `specs/503-top-level-tidy/rulings-2026-08-28.md`.
- **Rejected**: left inside - its test needs "a lot of very complicated setup", in his words.
- **Reopens**: a function lifted out for its test that other code then came to depend on, to its harm.

## 2026-12-23: two checks that serve the floor are named here (500 T75)

- **Weighed**: the format's naming of an unrun message and the test of the documents as rules of this decision; as another's.
- **Taken**: this one's (`unrun_message_named`, `documents_tell_floor`): each exists only because the floor does. What the test's
  refusal says of the Makefile is a fault of the code, 500 T72's.
- **Rejected**: another decision's - none is about what the coverage run counts or what the documents say of it.
- **Reopens**: 500 T72 leaves the test nothing to read for.

## 2026-12-23: a check refuses shipped code marked out of the coverage build (500 T69)

- **Weighed**: the form left to the author and the review; a check of its text; a check that works out which builds the code is in.
- **Taken**: the last (`nothing_marked_out`), a step of `make static`: refused where the code ships and the coverage build lacks it.
- **Rejected**: the author alone - a marked line reads as 100% and nobody is told. The text - `all(unix, not(coverage))` passes it, and
  `any(test, not(coverage))`, which is counted, does not. A list of uses let off - a test says it is one in its own attribute.
- **Reopens**: `#[cfg(not(test))]`, 43 uses on 2026-12-23, is ruled on; or shipped code that cannot be built with the coverage flag.

## 2026-12-23: a negation excuses only the words it governs (500 T88)

- **Weighed**: a sentence holding a negation word passed whole, as the guard on a builder's notes had it; the words the negation governs
  taken out and the rest judged; every sentence naming coverage beside an ask verb refused, negated or not.
- **Taken**: the words it governs taken out (`landing_tier_only`). A negation turned back ("do not skip coverage", "ensure no coverage
  gap is left") is an ask.
- **Rejected**: passing the sentence whole - "Run coverage before you hand in, do not skip it" reached the builder with no
  `COVERAGE_ASK_OK`. Refusing negated asks too - a note that tells a builder to run no coverage says what this decision wants said.
- **Reopens**: notes that only decline a coverage run refused because the negation stands away from the ask.

## 2026-12-26: the test of the documents is aimed at the Rust floor (standalone S1187)

- **Weighed**: a further attempt after 174 FR-011, not enough because a plain bug: the test asked the Python engine's configuration
  and was not re-aimed when that floor went (449 FR-001b). The choices: the test removed with its rule; its reading of the documents re-aimed at `rust cover`; its scan of the Python modules for a
  claimed exemption re-aimed at the Rust files.
- **Taken**: the documents' half re-aimed (`documents_tell_floor`): it refuses the retired `coverage report --fail-under` flag as well as
  the key, and its message names `make static`'s `rust cover`. The scans of `pyproject.toml` and of `.py` modules are removed, no such
  file being left.
- **Rejected**: the rule removed - a document can still tell of the retired floor as current, and the eight are still read before acting.
  The claim looked for in Rust files - `rust cover` asks a crate's lines whatever its comments say, and none makes the claim.
- **Reopens**: a crate is let off the floor on the strength of a comment.

## 2026-12-27: the exempt record retired (S1059)

- **Weighed**: a further attempt after 448, 449 T72, 449 FR-001b, 500 T61 and S1187, not enough because the first two made a list to
  shrink by hand and gave it no end, the third left the landing's refusal, the fourth changed documents alone and the last one test file. The choices: the record of exempt Python files kept, holding no entry, with its
  reader and the landing's refusal of a stale one; all of it deleted.
- **Taken**: deleted, and `exempt_record` with it: no Python engine is left to exempt, and the Rust coverage step never read the record.
- **Rejected**: keeping it - a landing asked a question that could have one answer, and the documents told of an exemption that let nothing off.
- **Reopens**: the GM exempts a kind of code by name, and no switch holds it as one holds the map crates.

## 2026-12-28: a Rust file that no `mod` line names is refused (S2354)

- **Weighed**: a first attempt. Where to ask it: a step of its own in `make builder-checks`; the format step there, which reads the changed files;
  `make static` alone; or the run of a crate's tests. What to look at: the changed files, or every file of the crate.
- **Taken**: `every_file_named`, in the run of a crate's tests before it compiles, over every file of the crate. Two such files were found
  among 4,929 by S2340: `rust/gate/crates/rustc_base/src/tests/reads.rs`, on `develop` from 2026-12-25 to 2026-12-28, and the tests of
  `rust/guard/shared/tree_walk/src/tree/py_c/files.rs`, handed in so by a builder whose checks were green.
- **Rejected**: a step of its own - every builder would start one more program, where the test run reads the crate already. The format step:
  `builder-step-check` refused it, and S2274 is to take it out. `make static` alone: the test would first run in a batch of many tasks' work, far from
  whoever wrote it.
- **Rejected**: the changed files alone - a `mod` line deleted leaves its file unchanged.
- **Reopens**: a file refused though some build compiles it, or one found that no build does.

## 2026-12-28: a blocking change main cannot take alone keeps back no other (S2458)

- **Weighed**: a further attempt after 461 T232 and 468 T199, not enough because a plain bug: the picks ended at the first that did not apply, so
  one commit (dc0dc5015e, 501 T16) was the only one tried in every direct line from 2026-12-22. The case that reopens the entry of 2026-12-05 has come
  true with it. The choices: passing over such a change; taking with it the changes it is built on; ending the route.
- **Taken**: passed over, named in the `direct` line's `stuck`, and not tried again while main stands where the route saw or put it. A change the audit
  register refuses is passed over the same way (`direct_route_unasked`).
  This alone puts nothing on main today. Of the 74 blocking changes main lacked on 2026-12-28, none applied to it, 65 of them in files
  outside `specs/` and `docs/`: validation has been off since 2026-12-22, and main is 1,961 hand-ins behind. Trying all 74 took 356 s, which is why a
  known one is not tried again.
- **Rejected**: the changes it is built on - they would reach main with no gate and no review, which 468 T199 ended. Ending the route: the GM's to
  say, since it stands on his ruling of 2026-11-29.
- **Reopens**: validation is on, and more than 10% of the blocking hand-ins among the last 200 changes to reach main are named in `stuck` (a GUESS).

## 2026-12-28: a message of words alone is moved into a comment, and refused no more (S2700)

- **Weighed**: a further attempt after S2221, S2309, S2312 and S2397 at the runs of `make builder-checks`, not enough because each took away
  another cause and none touched these messages. The choices: every message refused, as 468 T04 left it; one of words alone moved into a
  comment above its assert; an `assert!`'s condition bound to a local by the tool as well.
- **Taken**: the second (`unrun_message_named`). The comment opens `// fails with:`, since many messages say what went wrong and would read as
  false over an assert that passes. It spares 11 of 173 refused runs (`measurements/2026-12-28/s2700-moved-messages/results.md`).
- **Rejected**: refusing them all - the tool that finds the line can mend it. The binding is not rejected but left to a task of its own:
  it rewrites code, not words, and would reach 147 more of those runs.
- **Reopens**: a moved comment is found standing over other code than its assert.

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
