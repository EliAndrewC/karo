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
