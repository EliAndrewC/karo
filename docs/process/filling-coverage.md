# Filling missing coverage quickly

Load this file when: your task is to test lines that no test runs, or you mend a validation that is red for missing coverage.

<!-- PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests, COVERAGE_FLOOR_FULL.nothing_marked_out -->
Validation wants each line of a crate run by that crate's own tests. The work is mostly reading and writing, and the machine's part should be two
or three short runs. The first such task took 101 minutes for 271 lines, 83 of them spent waiting on commands (S3324, 2026-12-31): each rule here is
a wait it met, or a mistake it made. Mend this page when a run shows a new one.

## The order of the work

1. **Start from the list, with no coverage run.** Your task, or the red's log, names the lines: `<file> - lines no test reaches: <numbers>`. Where the
   code has moved since, find a line by its file and by what stands there.
2. **Read everything first**: the functions that hold the lines, and the tests beside them, for all your crates, in one or two rounds of calls.
3. **Write the tests for all the lines of all the crates.** No run for each line or each file.
4. **Compile and run them once**: `timeout 170 make rust-test CRATE="<all your crates>"`. A compile error costs seconds here and minutes in a coverage build.
   While you mend one, `ONLY="<module::path>"` runs that module alone.
5. **One coverage run over your crates, beside the checks**, both asked in one message:
   - `timeout 170 make rust-recheck STEP=cover CRATE="<all your crates>"`
   - `timeout 170 make builder-checks CRATE="<all your crates>"`
6. **Mend all that it lists, then run again over the crates that were red**, and no others.
7. **Hand in.**

**To mend a red batch or a red validation**, run `make crate-checks CRATE="<the crates named>"` in place of 4 and 5, once, after the tests for every line
stand; a second run is only for what that one still shows. Run `make lint-fix CRATE=<dir>` over each crate you edited before it, and mend what it
leaves. `make crate-checks` runs the lint, the tests and then the coverage, and stops at the first red (468 T230), so a lint or format red costs
seconds and no coverage build.

## How a line is tested

- **By a test on values that says what the answer should be**, in under 10 ms, with no program started and no sleep. One that runs the line and
  asserts nothing of it is refused.
- **Lines that stand together go in one test.** One case usually runs a whole branch, and a table of inputs runs its variants.
- **A new test starts no real git.** A module may hold 5 tests that do, and a sixth makes the checks red. Use the git held in memory
  (`rust/guard/shared/held_git/`), as the tests beside yours do.
- **A line that nothing can reach is dead: delete it, after a search of all of `rust/`** for its name (`git grep -n '<name>' -- rust`), and not of its own
  crate alone. A test helper often serves another crate's tests: S3324 deleted one so, and the crate `arbiter` stopped compiling. Such a helper gets a
  test in its own crate (`rust/gate/crates/core/src/kit_tests.rs` holds some).
- **A line that is wrong is mended**, with its test.
- **A line that sets something for the whole process**, or starts a program, is left as thin as it can be: lift what it decides into a function of values,
  and test that.
- **A listed line that a test plainly runs, in a generic function** (`impl Into<..>`, `impl FnOnce`): each type or closure a caller hands in makes a copy,
  and a copy only other crates use is never run. Move the body into a plain function the generic one calls.
- **An integration test (`tests/`) counts for nothing here.** A line that sets a flag of the whole process: a library test that runs itself again as a
  child (`karo_os::testkit::passes_in_time`).
- **Nothing is marked out of the count.**

## What costs time for nothing

- **Coverage over crates you did not touch.** The build alone takes minutes.
- **Starting a cut run again in other words, or after an edit.** A run that outlives its call goes on: the very same command follows it to its end. Any edit
  of the code makes the next ask a new run, so finish editing first.
- **`KARO_GATE_OWN_BUILD=1`**, unless your change is to the gate's own program. It builds the tool again after each edit of a crate the tool is made from.
- **A line taken for missing where the crate is red.** A crate that fails to compile or has a failing test gives no list: mend that first.
