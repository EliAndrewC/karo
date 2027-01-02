# The list of slow unit tests, read whole (536 T11, measured 2027-01-02, 01:33 to 03:29Z)

**The finding.** All 89 crates of `rust/` are read, 14,469 tests, and none is left unread. At least 3157 take 10 ms or more alone with the load taken out, at least 315 of them 100 ms or more and 10 a second or more. 2166 have no reason in feature 491's
lists (315 of 100 ms or more), 991 have one. 15 crates have no row.

- **Too low for a test that waits.** The whole time of a test is divided by the machine's slowness, and a sleep gets no longer on a slow processor. So a test that sleeps, or waits for a program or a lock, is written too low, under the lower bar or not
  at all, and its row moves with the speed of the cores. Found by the second reader (`read-by-another.md`): `a_hand_in_waits_for_a_filing_that_runs_and_carries_what_it_kept` sleeps 300 ms and its row is 64.8 ms;
  `a_sweep_waits_for_a_lock_about_to_be_let_go` sleeps 20 ms twice, row 27.5; `a_runner_watches_while_its_directory_stands_and_a_test_s_harness_never_begins` sleeps 20 ms and has no row. How many such tests there are is not known.
- **Counted**: each test that is not ignored, `e2e` ones too (201 rows), its least calm time of up to three runs alone (`lone.rs`); 4373 were timed alone, the rest having shown under 10 ms in a run of their crate. Left out: whatever is no crate of
  `rust/`.
- **Where they are**: `lane_flow` holds 189 of the 315 past 100 ms, of 216 rows. Next by rows: `land_hand_in` 232, `land_filing` 179, `task_add` 173, `rustc` 172. The slowest is
  `the_described_repository_answers_as_git_does` of `task_tree`, 2.2 s. 839 rows are under 15 ms.
- **The run**: 5558 s for the 89, one crate a call, `lane_flow` 1453 s of them (`run.txt`: a line a crate, with the load and the mean clock as it ended). Load 3.6 to 34, cores 654 to 2499 MHz in the mean. The first 12 lines are of the kept
  build cf4873518f, the others of this task's own build.
- **How far a second reading moves** (`compare.py`, `again.tsv`, `held_git` minutes later, the others about two hours, at 1.6 GHz): of `arbiter` 12 rows again and 2 more, of `held_git` 32 of 33 again; middle 1.04 and 0.94. Of `land_carry` 49 of 52 again and 29 more,
  27 of these under 15 ms; middle 1.23. Over the three a test's second time was 0.72 to 1.71 times its first. F536.T12 had 93 rows of `land_carry` at 0.6 GHz. So a row under 15 ms can come and go with no change to its test, and a listed
  test read once more at 1.7 times its row need not have got slower. That is of three crates, and no bound: a test that waits can move further.
- **Two faults it showed**, both mended here. Three tests of `cohort` gave no time in 33 runs, a program's output having parted their line; with `split` mended all three are read and the crate took 10 s, not 629.
  The test of `lane_flow`'s `last_check.rs` waited ten minutes a run under `LIST=1`, as the run before stood 52 minutes in that crate.

Again: `make test-times LIST=1 CRATE=<dir>`; the counts: `make test-times LIST=counts`; the form of the rows: `../f536-t03-slow-list/list-check.sh`, which printed `ROWS OF NO FORM 0`.
