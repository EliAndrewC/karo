BLOCKED
**Figure.** Rows of 10 ms or more, and of 100 ms or more: the record 3157 and 315, made again from `slow-tests.tsv` and `run.txt` by a count of my own 3157 and 315 (189 of them in `lane_flow`, 839 under 15 ms, 89 crates, 14,469 tests,
4373 timed alone, 0 unread, 15 crates with no row, 5558 s). So the sums are right. The times under them were made again on a part: the test programs of tree b3 run directly, each test alone, beside a loop of my own (`/tmp/t11read/go.py`).
Of the first 162 of `lane_flow`'s 216 rows, 141 came out at 100 ms or more where the list has 144 (2 of the 162 failed in my wrap), so its share stands. But both counts are too low, by an amount the record does not say, for tests that wait:
see Conclusion.
**Cases.** The first, the middle and the last row of `slow-tests.tsv`, each run alone with the cores 3 to 5.6 times slower than their best.
- First, `plans_specs_reviews_and_the_feature` of `arbiter`, 16.8 ms: 33 ms as read, about 10 with the load out. It is what it is called, near the bar.
- Middle, `a_measurement_list_answered_stands_for_the_checklist_s_items` of `plan`, 52.4 ms: 132 ms as read, about 30 with the load out. It is what it is called, a test past 10 ms.
- Last, `a_sweep_waits_for_a_lock_about_to_be_let_go` of `rust/guard/upkeep`, 27.5 ms: NOT what it is called. It waits for a lock held through a sleep of 20 ms, twice, one after the other (`guards/scratch_sweep_hooks/tests.rs:539`), so it takes
  40 ms or more on any machine, however calm. Read 66 to 87 ms in 5 runs.
**Conclusion.** One part does not follow, and it reaches the finding and what T04 is told.
- **Blocks: "3157 take 10 ms or more alone with the load taken out, 315 of them 100 ms or more", with no word on waiting.** `lone.rs` divides the whole time of a test by the loop's ratio, and a sleep does not get longer on a slow processor. So a
  test that waits is written too low, under the other bar, or not at all. `lone.rs` names this under NOT SEEN and T12's record under "Not covered"; this record leaves it out. Shown by the sources and by 5 runs each:
  - `a_hand_in_waits_for_a_filing_that_runs_and_carries_what_it_kept` of `land_hand_in` waits for a lock let go after a sleep of 300 ms. Its row is 64.8 ms, under the 10 ms bar; read 372 to 428. It belongs to the 100 ms count.
  - `a_repairs_writer_waits_for_the_lock_another_writer_holds` of `shared/lane` sleeps 60 ms, row 38.0; `a_stop_waits_for_its_agents_reply_to_reach_the_transcript` of `event_log` waits on a sleep of 60 ms, row 36.4;
    `no_run_starts_while_the_machine_is_overloaded` of `trials` sleeps 40 ms, row 31.2.
  - `a_runner_watches_while_its_directory_stands_and_a_test_s_harness_never_begins` of `lane_batch` sleeps 20 ms in its own thread and has NO row; read 22 to 32 ms.
  - How many: not known. In `rustc`, `land_hand_in`, `lane_runner` and `shared/os` (1516 tests, up to 3 runs each, `/tmp/t11read/scan.py`) 44 rows were under the time the test spent off the processor in every run, 10 of these under 100 ms with
    100 or more spent so. That time also holds waiting for a turn on a busy machine, so 44 and 10 are no count of such rows, only a sign that they are more than the few named.
- **Blocks with it: the spread given to T04, 0.72 to 1.71.** It is of three crates, told as the room a listed test needs. By the same division the row of a test that waits goes up and down with the speed of the cores, whose mean ran from 654 to
  2499 MHz over the list, so it can move by more than 1.71 with no change to the test, and a waiting test over 15 ms can come and go as well. This is reckoned from the code, not measured.
- **What would be right.** Either say in the finding that both counts are "at least", that a test that waits is written too low or left out, with the cases above, and carry the same into the sentence added to `F536.T04.md` and the entry in
  `history.md`, which calls the list whole; or have the timer leave the time a test waits by itself undivided, and read the list again. Until one is done T04 cannot hold a waiting test to its row.
- The rest follows: no test unread, the two faults, `lane_flow` as most of the slowest, rows near 10 ms going either way.

Notes, none blocking: `held_git` was first read at 03:19Z and the record's span ends at 03:29Z, so its second reading was minutes later and not "an hour or two". `run.txt` leaves out the first, red run of `cohort` (629 s, 3 unread), which the
text tells of; the 5558 s are without it. That nearly every test of `lane_flow` is a whole hand-in has no count beside it, and I did not make one.

**Mended.** Both counts are told as "at least" in `results.md`, which names the gap for a test that waits with the cases above, and `history.md` and `F536.T04.md` say the same. The spread is told as of three crates and no bound. The timer's own mend is F536.T13,
also named in `F536.T04.md`. The times of the second readings and the words on `lane_flow`'s hand-ins are put right.
