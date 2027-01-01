# S2510: its answers to the Lane questions

Moved whole from `specs/closed/standalone-tasks/S2510.md` by S3506, to keep that file within the 20,000-byte bar.

### S2510 Questions: Lane, changed (docs/process/question-lists/lane.md)

How to answer: docs/process/question-lists/answering.md. What settles each: `make plan-section T=S2510 LISTS=1`. Asked: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10.

1. **Is it what the GM asked for, and has he already ruled on it?**
   - **Answer**: His words of 2026-12-31, quoted above: an alarm, a checklist, and what runs as its step. Built: that alarm, those figures, that list. `part-21.md` says a limit is meant to be hit now and then, so ten minutes and not a peak raise it.
2. **If it stops, or never finishes, what notices?**
   - **Answer**: It runs in the watchdog's `stalls` read, whose third failure in a row is the finding `read-failed` (`watchdog/apart.rs`); a watchdog gone is the guard's. Each `make builder-tree` starts a stopped sampler again. An unanswered alarm is counted in `make watchdog-report`.
3. **Can it wait forever on another rule, or on its own fix?**
   - **Answer**: It waits for 10 s of its own look and 10 minutes at most for a helper (`WAIT_S`, `desk.rs`). Nothing waits for it, promotion neither.
4. **When one change is stopped, do the others still land?**
   - **Answer**: It stops no change and holds no tier (`tier_of`, `watchdog/find.rs`).
5. **Does urgent work still get through quickly?**
   - **Answer**: No queue is added. On the desk it is one ask among up to three helpers' (`MOST`, `desk.rs`); what cannot wait skips the desk as before (`AT_ONCE`).
6. **Does everything handed over arrive whole, even if a run is cut short?**
   - **Answer**: Yes. Its figures are recorded, then the alarm's line is kept in `overload.json` and given at each check until the watch has handed it on: a reader killed between, or a look cut short, loses nothing (`watchdog/overload/tests.rs`).
7. **How often is work sent back or rescued by hand, and is the cause built in?**
   - **Answer**: Since 2026-12-25T05Z 2,131 hand-ins, 690 promoted batches, 55 ejects, none for an overload. Of the 22 overloads the GM noticed two (2026-12-28, 2027-01-01), a look one (12-31). Built in: the missing reader.
8. **Is each check at the right stage, and run again only for what a fix touched?**
   - **Answer**: It is no check of a change. It runs in `lane_stalls` each minute, since a look every four hours comes too late: 19 of the 22 lasted under four hours.
9. **What does it add to the time a change takes to land?**
   - **Answer**: Nothing: it holds no tree and no place. It reads the last 1 MB of the samples each minute, and about three times a day walks `/proc` for 10 s at some 5% of one core (GUESS).
10. **What will show whether it works, and when do we look?**
   - **Answer**: The `looks` trigger of S2510 in `docs/process/COORDINATOR_KEPT_AWAKE/ident.json`: alarms raised, 0 today; to take it out, alarms answered `nothing` every time. The lines are knobs of the environment, as every bound of the watchdog is (`LANE_WATCHDOG_OVERLOAD_*`).
