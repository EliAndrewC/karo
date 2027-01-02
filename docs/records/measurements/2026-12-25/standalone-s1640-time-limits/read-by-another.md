BLOCKED
**Figure.** Guard builds cut at 600 s: the record 123, 111 of them followed by a finished build in the same tree within 6 hours and 12 by none; made again 123, 111 and 12, by a count of my own over `/karo/.git/karo-events` (`Phase` lines, step `tool-build`, name `l7r-guard`, code 124, 2026-11-25 to 2026-12-25 21:50Z). 101 fell on 2026-12-23 to 25, and the 25.3 hours add up. "Followed by a finished build" alone would also fit a hung build that a retry cured, but 96 of the 123 overlap over 60 s of slot wait in their tree, 15.5 hours in all, so "working or waiting" holds for most.

**Cases.** First, middle and last line of `guard-builds-cut.tsv`, each opened in the event log:
- 2026-12-01T19:20:24Z, `diagram-backlog-land`: cut after 600 s, a build of the same session finished at 19:35:04Z. It is what it is called.
- 2026-12-24T21:35:01Z, `sweep-land`: cut after 600 s, none finished within 6 hours. It is one of the 12 unsettled, as the record has it.
- 2026-12-25T07:28:22Z, `b5`: cut after 601 s, the next finished at 07:40:18Z. It is what it is called.

**Conclusion.** That no limit be raised follows for the guard build. Two things on `make task-add`'s lock do not stand:
1. **The 88 refused filings are not borne out, and an earlier count says 12.** `docs/process/TASK_ID_FROM_ONE_WRITER/measurements.jsonl` (2026-12-25, 07:30Z) counted 12 filings refused at this wait since 2026-12-21. My count of tool results holding the refusal with a real feature's name, over the transcripts that still stand, is 14 to 18 by how strictly it is read, 8 to 10 of them on 2026-12-23, where the record has 47. On that day other results hold only the words of the source or of a test, which `count.jq` counts too. Some transcripts of before 2026-12-24 are gone, so I can not say what the 88 holds. Right would be: refusals alone, counted by the feature's name and set beside the 12, the difference explained; then the 2.9 hours, the row's place in "the three that stopped the most", and the 88 in `docs/process/audits/time-limits-listed.md` corrected.
2. **"Two faults are left, each now a task" is wrong, and the cause was known.** The task asks that a limit that stopped working things get its cause looked for. For this one the record says only that why it fell was not looked for. S1142 names the cause (the lock is held to the end of `make quick`'s checks) and S1485 asks for the hold to be shortened; both are open. Right would be: name both as the third fault left, with that cause.

Notes, which block nothing:
- Silent builders: 8 ends, made again from the lane's log. 491 T43 waited on purpose, its last message at 12:36:39Z. The transcripts of the other 7 are gone; their output files and handoffs agree that each had stopped, but most at the context cap with the stop point not met. "Finished" means finished speaking, not the task done.
- The build directory's lock: the 39.5 minutes in line in `b9` is in the event log, 15:33:08Z to 16:12:41Z.
- The labels add up to 235, 50, 48 and 2, and 14 marked GUESS, read at their source, are guesses. Several are ages or how often a tool looks, so "most values are guesses" is of times, not of limits alone.
- Not made again: the 1,531 cut calls, the 34 conflict checks and the calls moved to the background. Many transcripts of their first days are gone.

**Mended.** The refusals are counted again, refusals alone, by `refusals.sh`: 11, set beside the earlier 12; the 88, the 2.9 hours and the audit's figure are corrected, and the `make task-add` lock is named as the third fault left, with S1142 and S1485.

# S3774's read: who set the other limits, and what each stops (2027-01-02)

BLOCKED
**Figure.** Limits that stop more than the part that ran out: the record 6 of 109, made again at least 7 of 112 (rows 63, 115 and 238 added), by my own reading of the code at the constants of `set-by.tsv`, those marked "stops nothing" included. The file's own rows do add up as the record says (109, 13, 273; 103 and 6), and the six it names do stop more. I read the use or the comment of most of the 109, not all; of those marked "one" I found none that stops more. What is wrong is the line between a limit and "stops nothing":
1. **Row 63, `MINUTES`, 90 minutes (`lane_batch/src/run/repeat.rs`, 499 T36) is marked "stops nothing" and stops the whole runner.** Past it `guard` runs no further attempt: "the runner stopped, the batch open", the round arbiter owed, and the supervisor does not restart it. It has fired: `lane.jsonl` holds 5 such stops of batch lane-634 on 2026-12-21, 15:27Z to 15:54Z, each at 4 attempts (the other half of the bar is 6) and 102.8 to 131.2 minutes, so the minutes did it. By the record's own definition it is a limit, it stops more than one part, and it is one that stopped something.
2. **Row 93, `HANDING_IN_S`, 1,800 s (`silent.rs`) is marked "stops nothing"**, though it is the "1,800 under a hand-in" of the silent builder's row in `results.md`, one of the 14. Its twin `MAKING_S` (row 286) is marked as one of the 14.
3. **Row 115, `HANDOVER_S`, 30 s (`watchdog.rs`) is marked "stops nothing"**: past it the watchdog's start is refused, as `TAKE_S` (row 96), marked a limit, leaves a start. Row 238, `STANDBY_S`, 60 s, gives up a wait in the same way.

Right would be: the 273 read again by their use, not their name; these rows moved; the counts, the table of "more" and "None of the six is recorded above as having stopped anything" written again, with the 90 minute bar and its 5 stops in them.

**Cases.** First, middle (the 55th) and last of the 109 limits in `set-by.tsv`:
- Row 1, `ANSWER`, 90 s: one browser command's answer, read in `cdp.rs` at the commit before `d96f2db62bb`; `436a5f9b222` (449 T146) adds it. It is what it is called.
- Row 223, `WAIT_S`, 900 s (`in_flight.rs`): a filing or hand-in waiting for the other's lock in its tree, refused alone; `e34d1e82f19` (468 T36) adds it. It is what it is called.
- Row 385, the Stop entry `WatchdogGuard`, 86,400 s: NOT what it is called. `0ae6fc93120` (477 T488) adds one entry, `--watchdog-start` at SessionStart. `WatchdogGuard` came on 2026-12-24 with `6368bbd47c2` ("The watchdog's guard: the session woken where no watchdog runs"), which names no task.

Others like it, so the setter is wrong in at least 7 of the 109:
- Row 375, the SessionStart entry `WatchdogGuard`: also `6368bbd47c2`. Row 384, the Stop entry `Watchdog`: `90f1884a89c`, 477 T515. The "86,400 s: 477 T488" in `results.md`'s table of the 14 is right for the SessionStart `Watchdog` entry alone.
- Four are credited to a commit that only moved the constant, though the record says moves were followed: rows 22 and 23, `CROP_TIMEOUT`, to 449 T92, and it stood in `rust/gate/src/record/bundle/depiction.rs` from 449 T88 (`f0c9bcc5aab`); row 49, `WAIT_S` of `clone_of.rs`, to 489 T60, and 462 T641 (`9323d7921df`) brought it, in `lane/src/runner/clone_of.rs`; row 185, `LOCK_S` of `taken.rs`, to F532.T18, and 527 T17 (`b1be5f5cab9`) brought it.
- Rows 98, 229, 230, 246 and 264, which stop nothing, have the same fault: the parent of the commit named holds the same constant in a file of the same name.

Right would be: for each row, the parent of the commit named searched for the constant in a file of that name, and each hook entry traced by its own command in `.claude/settings.json`.

**Conclusion.** That most limits stop only what ran out is likely still so. "Six stop more", and that none of those that do was seen to stop anything, do not follow: the 90 minute bar does both. The table of setters can not be used to ask the right task until the rows above are mended.

Notes, which block nothing:
- Two limits listed as having no task id name one further on in their commit's message: row 249, 526 T43 (`17e5dc0852b`), and row 330, the disk sweep in the table of six, 523 T49 and 516 T34 (`b1534d8382d`).
- 22 rows that stop nothing say "not traced". The section's "one row for each ... the task that set it" does not say so.
- `GIT_DIR_WAIT_S` ends the runner with the batch open, not only "the runner's batch step".

**Mended.** S3774's read: rows 63, 75, 115, 201, 203, 216, 238, 251, 252, 263 and 265 to 267 are now limits, 93 is one of the 14, and the counts are redone (122 limits, 114 one part, 8 more), with the 90-minute bar and its 5 stops of lane-634 in `results.md`. Setters mended at rows 22, 23, 49, 98, 185, 229, 230, 246, 264, 375, 384 and 385. The other "stops nothing" rows were not all read again by their use, nor every setter checked for a move: `results.md` says both.
