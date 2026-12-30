# 533: what was agreed on 2026-12-30, and what was measured

Load this file when: you write the spec or the plan of 533. The GM's words are in `request.md` and rule over this file.

## The process, as the GM and the session have it

1. Promotion takes what stands on `staging` and checks it. Green: those commits go onto `develop`, as today.
2. Red: nothing is searched for. The whole of `staging` as it now stands is taken ONCE, commits never tested among it, and the checks run on that. Later
   arrivals wait for the next promotion, so that a fix-up is never starved by new work.
3. Still red: one fix-up builder works in that tree on the whole of it. (GUESS, the session's: where step 2 is green, no builder is started.)
4. The builder runs promotion's own checks as part of its work, each once, and again only where the code it rests on has changed since it passed, by the memory of
   greens that stands.
5. All green: the result is merged straight onto `develop`, with no second promotion. Then `develop` is merged into `staging`, and conflicts are resolved there.
6. What `staging` holds beyond `develop`, new work and the resolved conflicts, starts the next promotion.
7. A commit that is wrong in itself is never made to pass. The builder takes it out as a step of its own checklist and files the task that does it again. No other
   mechanism ejects.
8. The builder's checklist is put together from what stands (`docs/instructions/builder/fixup.md`, validation's fix-up; `fix.md`; `common.md`) and what is this work's own.

For the spec to settle: what happens when a builder's fix does not come (the session proposed 45 minutes, a GUESS); filings of specs alone, which reach `develop`
while a fix-up works; validation's own search, off since 2026-12-22; what of the search and ejection code goes.

## Measured (2026-12-30, from the lane's log and the pool's, promotions since 2026-12-16; `prom.py` and `prom2.py` beside this file)

- 2,196 promotions, 254 red (12%; 7% since 12-27). A red one held 12 changes in the middle.
- 75 reds took two or more further runs. From the first red to the end of handling: 28.5 hours in all, 1.1 minutes in the middle, 18.4 at the 90th percentile.
- 140 of the 254 ended with nothing ejected; 124 ejections in the rest.
- An ejection to its fix handed in: 20.6 minutes in the middle, 115.4 at the 90th percentile (100 cases); a builder was at it 0.3 minutes after. 10 of 111 repairs were
  ejected again.
- From a red to the next promotion of anything: 15 to 16 minutes where a change was ejected, 35 where none was.
- Validation mended whole batches so until 2026-12-22: all 278 landed, 24 minutes to the fix in the middle, 73 at the 90th percentile (245 cases), 95 of them needing a
  second fix-up. Mostly lints and coverage, so easier than a failed test.
- GUESS: under 533 `develop` moves 25 to 30 minutes after a red.

## What others do

`docs/process/FIXUP_MERGED_BY_ITS_BUILDER/measurements/2026-12-19/497-t42-validation-repair-return/results.md`, section 3: Gas Town and GitHub's queue put the failing change
out; Gas Town's author later dropped the queue for another project; OpenAI keeps few gates and mends after. None has a fixer at hand in seconds, which is the
session's reading of why it does not carry over (GUESS).

## The red of 2026-12-30 afternoon, and what it changes (the session, 3:50 PM ET)

Read from the lane's log, times UTC. check-5045 red 20:11:39 (three hook suites); those suites run on `develop` to 20:17:08, red there too; run again on `staging`'s tip to 20:22:35; builder r782 at work 20:22:38, handed in 20:24:45. check-5046, begun without that fix, red 20:34:16 with a second fault; builder r783 at work 20:35:35, handed in by 20:39:42. check-5047, begun without that one, red 20:42:02, its search running until 20:47:33, when r782's fix was put on `develop` directly. check-5048 began 20:47:39.

- In those 36 minutes the two builders worked about 6. Both faults stood on `develop` already, so no change of the batch was there to be found.
- The builder is to start at the red, on the newest `staging`, and run the checks itself: not after a run of the whole that nobody works beside. This takes the place of the session's own guess that a green rerun needs no builder (FR-002's order and FR-004), to be amended in the spec before the work starts.
- SC-002's 30 minutes is too loose, and its "before" (a red to the next promotion of ANYTHING) is no like comparison: today's figure is to be measured from the red to the whole batch on `develop`, and the target set below it.
