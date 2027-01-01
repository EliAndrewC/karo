BLOCKED

**Figure.** Crates first red in a batch and built on one that it changed: the record 6 in 5 batches, made again 9 in 8, by a script of my own over the kept logs of all 684 batches.

- From the `run` lines of `lane.jsonl` alone I get the record's 33 and its same crates and batches. But the count reads only those lines. A gate run made beside the review is written as a `beside` line, which has no `red` field (352 of them),
  and where its reds were mended before the next run no `run` line ever names them. Its log is kept (`attempts/<batch>.beside-<n>.log`) and names the failing tests.
- Missed so, each built on a changed crate: lane-257 `measure` (2026-12-07T03:44:13Z, main moved 27 min after), lane-333 `plan` (2026-12-08T21:16:47Z, 1 h 12 min) and lane-345 `land` (2026-12-09T01:26:10Z, 21 min). Missed too: lane-99 `lane`, neither.
- So the week to 2026-12-12 has 3 and not 0, and the mending is about 6 h 22 min and not 4 h 22 min. Three is over the "more than one in a week" at which `history.md` reopens the rule and V9 says `WRONG`.
- The same lines are missing from `runs to land`: the week to 2026-12-12 is 1.8 and not 1.4, by the `runs` field of the `landed` lines (48 of its 123 landings have more runs there than `run` lines). The other three weeks agree.
  V8 compares with the best week, and 1.4 is that best, so it would be held to a figure that never was.
- Right would be: read the `beside` logs too (or say that their reds are left out), take `runs` from `landed`, and give the tables, `history.md` and the task again.

**The hours spared.** The record some 660 h, made again about 190 h to the switch-off, or about 320 h over its whole four weeks; a sample of 602 of the 4,265 runs, by the manifests and the changes of each snapshot, at the record's own 17 s and 268/715.

- 23.9 crates a promotion was measured on 2026-12-24 to 26, when there were 80 to 97 crates. Until 2026-12-17 there were 36 or 37, and a promotion left out about 7. About half of the promotions sampled before the switch-off left out none.
- 499 of the 4,265 runs came after validation was switched off (2026-12-22T19:24Z), though the sentence speaks of the 24 days in which it ran.
- The crates were larger before they were split, so 17 s each may be low for the early weeks: this is a reckoning too. It does not turn the comparison round, but the figure and the `spared` column for the older weeks should be made again or cut.

**Cases.** From the record's list of 12.

- First, lane-632 `rustc`: `attempts/lane-632-1.log`, one failed test, `prewarm_tool::a_launcher_still_building_when_the_ceiling_passes...`; the crate is not in the batch's changes and one it is built on is. It is what it is called; by its name a test of waiting time, so perhaps chance.
- Middle, 461-4 `lane`: `attempts/461-4-1.log`, the coverage run failed on a test; git has none of the batch's commits. It is what it is called.
- Last, lane-50 `rustc`: `attempts/lane-50-2.log`, `target_lock::a_held_lock_past_the_ceiling...` failed; the crate is not in the changes and one it is built on is. It is what it is called; again a test of waiting time.

**Conclusion.** That the tests stay at validation may well hold, but it does not follow from these figures as they stand: the faults are half as many again, one week more is over the rule's own threshold, and the hours set against them are about three times too many.
Say why the rule stands though two of the four weeks are over the threshold; that several of the reds look like chance or are tests that read the whole tree (`ledger_readers`, lane-587) would be a reason, if it were read and told.

- Holds: a crate that did not compile is not counted. I read the kept logs for it: true compile errors stand in six batches' logs (lane-127, 128, 252, 313, 314, 315), each in a crate the batch itself changed, so nothing is hidden there.
- Holds: the text checks, made again from the red units: 73, 14, 12 and 6 batches. Refusals a batch, batches ended and the hours that `main` stood still agree in all four weeks.

**Mended.** The report reads the logs of the runs beside a review, and takes the runs to land from the `landed` lines: 9 crates in 8 batches, and 1.8 for the week to 2026-12-12. The minutes spared are reckoned only from 2026-12-24 on, when their
figure was measured, and `results.md` gives this page's 190 hours for the weeks before, as this page's. It now says why the two weeks with 4 and 3 do not reopen the rule (the threshold before S1991 was more than 3, so only the first was over it), and what each of the nine tests was. `history.md` and the task say the same.
