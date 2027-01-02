# Filling missing coverage quickly

Load this file when: your task is to test lines that no test runs, or you mend a validation that is red for missing coverage.

<!-- PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests, COVERAGE_FLOOR_FULL.nothing_marked_out -->
Validation wants each line of a crate run by that crate's own tests. The work is mostly reading and writing, and the machine's part should be two
or three short runs. The first such task took 101 minutes for 271 lines, 83 of them spent waiting on commands (S3324, 2026-12-31): each rule here is
a wait it met, or a mistake it made. A new one your run shows is filed (`make task-add`), naming this page, and
the page is not edited with your tests: an edit of it turns a piece of coverage work into a change to our process, which the hand-in asks much
more of (538 T24).

**Before you write any test: each says which rule it asserts**, by a comment line `// Asserts <IDENT>.<rule>.`, where the file it tests, or a file of that
file's module, cites a decision (a `PROCESS:` line). Any decision's rule will do, if it is the one the test holds. A test that holds none (a parser's corner,
a seam) is listed with why in `untested_by_design` of the `ident.json` of each decision cited; one entry may name a whole test file.
`make builder-checks` refuses every other: 22 tests and two red runs in F538.T02.

**And each that takes 10 ms or more says why**, directly above it: `// SLOW: <why>` passes it under 100 ms, and the same command refuses it without one
(a red run over ten such tests in F538.T09). A test of a whole command on a repository in memory takes that long; one on values does not.

## The order of the work

1. **Start from the list, with no coverage run.** Your brief's `LIST:` line names a file that holds your task's lines as they stand at your
   commit, and a red says the same under its `  ~ ` lines: each line's function and code, and whether a closure was never called or the
   line did not run. With neither, your task names the lines by numbers of the commit its list was read at: read each there,
   `git show <that commit>:<file> | sed -n '<number>p'`, and look for its text in the file of today. A line gone since is dropped. What
   the list lacks, step 4 tells.
2. **Read everything first**: the functions that hold the lines, and the tests beside them, for all your crates, in one or two rounds of calls.
3. **Write the tests for all the lines of all the crates.** No run for each line or each file.
4. **Run coverage, and no ordinary test run before it**: `timeout 170 make rust-recheck STEP=cover CRATE="<crates>"`. It compiles and runs every test of
   those crates itself, and tells each crate's compile errors, every failing test with its output, and the lines no test reached. `make rust-test` first would compile and run the same tests twice: 11 of
   trial 2's 78 minutes (F538.T22). A red test is mended with `make rust-test CRATE=<dir> ONLY="<module::path>"`: once a coverage run of yours has taken
   that crate, it runs on the coverage run's own build, and the next coverage run compiles nothing of it again (538 T33).
   **The lowest crate goes first.** `make crate-users CRATE="<all your crates>"` says how many crates are built on each: `karo_os` has 88 of 89, and each
   edit of it builds anew every one of them that you then run.
   - Is one of your crates built on another of them? Run the low one alone until it is clean, each time with every edit it still needs made at once.
     Then leave it as it is. In a task marked `coverage: yes` the command holds this: it refuses a crate whose lower one has not run clean as it
     stands, and prints the run to make first (`COVER_OK="<reason>"` passes it).
   - Then run all the others, once, in one call. `rust/gate/crates/measure` is slow to build for coverage (334 s with four others), so it goes last,
     with every edit made.
   **A run over about two minutes goes to the background**, whatever timeout you give: ask the very same command again, and it follows the run to its end.
5. **Mend all that it lists, then run again over the crates that were red**, and no others.
6. **When coverage is clean, and not beside it**: `timeout 170 make builder-checks CRATE="<all your crates>"`. It runs the tests once more, to time the new ones,
   on the coverage run's own build, so it compiles nothing that coverage has compiled as it stands (538 T42).
7. **Hand in.**

**To mend a red batch or a red validation**, run `make lint-fix CRATE="<the crates you edited>"` once the tests for every line stand, and mend what it
leaves. Then do steps 4 and 5, and in place of step 6 `make crate-checks CRATE="<the crates named>"`, once. It asks the lint, the tests and the coverage,
stops at the first red (468 T230), and takes the greens you have; asked before the coverage is clean, it would run the tests twice.

## How a line is tested

- **By a test on values that says what the answer should be**, in under 10 ms, with no program started and no sleep. One that runs the line and
  asserts nothing of it is refused.
- **Lines that stand together go in one test.** One case usually runs a whole branch, and a table of inputs runs its variants.
- **A new test starts no real git.** A module may hold 5 tests that do, and a sixth makes the checks red. Use the git held in memory
  (`rust/guard/shared/held_git/`), as the tests beside yours do.
- **A choice written on one line needs both sides asserted.** An `if`/`else`, an `a.and(b)` or an `&&` on one line counts as run whichever side is
  taken, so a clean coverage says nothing of the other (538 T03). Give a case for each side and assert its answer.
- **A line that nothing can reach is dead: delete it, after a search of all of `rust/`** for its name (`git grep -n '<name>' -- rust`), and not of its own
  crate alone. A test helper often serves another crate's tests: S3324 deleted one so, and the crate `arbiter` stopped compiling. Such a helper gets a
  test in its own crate (`rust/gate/crates/core/src/kit_tests.rs` holds some).
- **A line that is wrong is mended**, with its test.
- **A line that sets something for the whole process**, or starts a program, is left as thin as it can be: lift what it decides into a function of values,
  and test that.
- **A listed line that a test plainly runs, in a generic function** (`impl Into<..>`, `impl FnOnce`): each type or closure a caller hands in makes a copy,
  and a copy only other crates use is never run. Move the body into a plain function the generic one calls.
- **A listed line that a test plainly runs, with a closure on it** (`unwrap_or_else(|| ..)`, `&|_| None`): the closure is a function of its own, and it was
  never called. Look for the fault in no other branch. Give a case in which it is called: for `unwrap_or_else`, one where the value is missing. In a
  test's own helper, hand in a closure that the case does call. One on `std::env::var(..)` is called in no test, since `karo_text::env::unset`
  changes only the test thread's own map: read the variable by `karo_text::env::opt`, as `ledger_hooks.rs` does.
- **An integration test (`tests/`) counts for nothing here**, and a crate that holds one is refused before it compiles. A line that sets a flag of the whole process: a library test that runs itself again as a
  child (`karo_os::testkit::passes_in_time`).
- **Nothing is marked out of the count.**

## What costs time for nothing

- **Coverage over crates you did not touch**, those built on yours too: validation runs every crate. The build alone takes minutes.
- **A low crate edited again after the crates built on it have run.** They are all built anew, and their greens no longer hold.
- **Starting a cut run again in other words, or after an edit.** A run that outlives its call goes on: the very same command follows it to its end. Any edit
  of the code makes the next ask a new run, so finish editing first.
- **`KARO_GATE_OWN_BUILD=1`**, unless your change is to the gate's own program. It builds the tool again after each edit of a crate the tool is made from.
- **A second run to read a failure.** The first reply holds each failing test's output and, beside it, the lines not reached. Only a crate that
  fails to compile gives no list. Where tests failed and nothing but their files changed, coverage is not run again until `make rust-test` passes
  them (`COVER_OK="<reason>"` runs it).
