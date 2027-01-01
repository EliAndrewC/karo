# What became of the three notes on stage times, batch repairs and slow tests (S3651, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Each part that `note-mark-check` called unanswered on 2027-01-01 (`make note-marks NOTE=<id>`) was held against the cards, the question lists, `.settings/`, the code that answers it and the GM's own words in the note. Read by one builder, by hand.

| note | what was left | its end |
|---|---|---|
| RN-161 | the expected time of each of the three stages (the GM's own question) | **adopted**: a table in `docs/process/CHECK_RUN_AT_LATEST_STAGE/why.md`. The session had answered the GM the same evening, in F461's `request.md`: 2 to 4 minutes to `develop`, 3 to 15 to `main`, a GUESS. The numbers had since been set in three other places, and no page held them together |
| RN-161 | the time from `staging` to `develop`, "the one that really needs to be fast" | answered: `promotion:run` of `.settings/step-estimates.json`, about 2 minutes, and `wait-to-develop-min` of `.settings/pace.json`, about 5 with a limit of 15; the table names both |
| RN-090 | where a fix-up builder's 11 to 18 minutes go, for a mend within the 24 minutes of V3 | declined as a standing question. 468 T252 took two such builders apart (`docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-06/468-t252-partial-rerun/results.md`: lint 76 in 100 of the longer one's time) and filed T262 to T264; `make fixup-builders` does it again when asked; V2 names `repair` where it holds a validation up for over ten minutes and over a third of the whole |
| RN-090 | whether the re-run's speed-ups show yet | answered: the same page. Six re-runs took 4.1 to 9.8 minutes, 6.2 at the median, and the builder was the long part. V3 judges the checks after a repair (`again`) daily |
| RN-090 | whether more of a red batch's fixes can be done without a builder | answered: for lint and format the lane does it (`rust/gate/crates/lane_batch/src/run/fixup/head.rs`, the decision in its opening comment). `karo-lane/lane.jsonl` holds 68 `linted` lines from 2026-12-05 to 2026-12-21: 3 were the whole fix with no builder, 65 a head start for one. A red test or an uncovered line needs someone's judgment |
| RN-193 | naming the tests behind a jump | answered for crates: `make pace` prints the slowest tests of a crate past its limit, or the command that lists them, and `.claude/agents/pace-look.md` asks which test holds the time. **Adopted** for hook suites: that page now says where a suite's three slowest cases stand (`slowest`, kept since S3366) |

Six parts: 3 answered already by what the mark did not name, 2 adopted, 1 declined. The repairs of a promotion are no part of RN-090's batch; `review-promotion.md` asks of them.

Not shown: how long a mend takes now. No validation with a fix-up ran in the day to 2027-01-01T16:25Z (`make fixup-builders`), and the last reading, 53 minutes for each of 9 fix-ups from 2026-12-20 to 12-25, was worse than the GM's case. So RN-090 is marked `unmeasured`.
