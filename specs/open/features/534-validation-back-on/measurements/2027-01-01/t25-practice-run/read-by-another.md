BLOCKED

**Figure.** The fixer's time: the record 7,724 s over 85 crates, made again 7,724 (5,182 + 2,318 + 224, `steps.tsv`); its crates' own turns 5,141 s, 70 green and 15 red, by a count
of my own over the `lint-fix` lines of the clone's event log (`/ext/builds/scratch/534-t25-run/534-t25-tree/.git/karo-events/`). The total stands; what the record says it is made of does not (2 below).
The second attempt's time: the record 2 and a half minutes, made again 47 + 90 + 19 = 156 s, but the 90 is not a second attempt's (1 below).

**Cases.** From the event log's 85 `lint-fix` lines, in order:
- First, `rust/gate`, 18:09:50, 225.6 s, clean: its strict lint alone, after the joined pass. As called.
- Middle, `round_marks`, 18:39:50, 2.8 s, clean: as called. (The very middle, `rustc`, is one the record quotes, so I took the one before it.)
- Last, `rust/guard/upkeep`, 19:43:04, 23.3 s, clean, and its log says so: as called.
- What is not as called lies between them: 19 of the guard's crates (2 below).

**Conclusion.** Two do not follow.

1. **"A second attempt with nothing changed now takes about 2 and a half minutes, where it took 18."** The 90 s is from leg 5, the fifth run of `make static`, when earlier runs had settled
   nearly every coverage gap. T20 keeps a gap only once two runs agree on it, so a real second attempt tests every crate with a gap again. Leg 1 left 59 such crates. Leg 3, the next run that
   was not refused, ran the tests of 62 crates; for 52 of them the edit had not moved even the lint. Those tests took 212 s by the clock (21:32:23 to 21:35:55). Leg 5 ran nine.
   - The first run's leg 2 was a true second attempt, so the two are not alike.
   - Nor was the load higher for this leg's checks: 31 to 34 (`load.log`, 21:19:47 to 21:21:29), against 27 to 43 in the first run's leg 2 (its `steps.tsv`).
   - Right would be: the second attempt as it ran took under 2 minutes, with coverage refused and so not run. With coverage it was not measured; about 5 minutes (GUESS, from leg 3's
     test time). About 2 and a half minutes is an attempt after the gaps are settled. Lint's 34 s for 1,046 stands. To be mended in "In short" 1, the table's "90 with coverage run", the
     leg 2 sum, "Leg 2 is the fair comparison", and the task's answers 6 and 11.

2. **"One joined pass over all 85 took 37 minutes, then each crate was linted strictly by itself: 86 minutes."** The joined pass held for the gate's 58 crates alone (2,160 s). The guard's
   failed, exit 101, both times it was asked over the whole family: 24 crates at 18:09:28 (21 s) and 23 at 19:02:45 (39 s). It held only for the last 5, in the third call. After a failed
   joined pass each crate is fixed alone (`lint/joined.rs`), so 19 guard crates had their own fix passes, format and strict lint, one after another: 2,249 of the 5,141 s, 44 percent.
   - The strict lint by itself is therefore at most 2,892 s, 48 minutes, over 66 crates, 3 of which were passed over as already green. Not 86 minutes, nor 60 s a crate.
   - It matters to the choice: the record points at the strict lint's width as the thing to mend. The failed joined pass is a second cause, is named nowhere, and would come back in one call.
     Why it failed I could not find: the output of both stopped calls is lost.
   - "No fix of its own was seen taken back" needs this beside it: a failed joined pass has its writes undone, and the output that would say so is lost.
   - Right would be: both parts told apart, the guard's failure listed under what is wasted, and the same sentence mended in `docs/process/COMPILER_PLACES_SHARED/history.md`.

**What else I made again, and it holds.** Commits and files (3,425 and 5,884; 421 and 1,260). Lint's 19 red crates of 89, and the 4 the fixer mended. Suites run: 96, 4 and 90. Coverage: 2,626
lines in 60 crates in leg 4; 13 and 9 crates tested in legs 4 and 5. The build times of preflight and of the suites' second call. The four suites' wait, behind one test build of `karo_guard`. The
load's ranges and middles by leg.

**Notes, blocking nothing.** Leg 3's crates tested again are 62 by the event log, not 63. The fixer's 7,724 s leaves out what the five single calls before it had done: three of its 85 crates
were already green from them.

**Mended.** Both, on the page, in the task's answers and in the history entry. (1) The second attempt is told as it ran, 101 seconds with coverage refused; with coverage it is a GUESS of 5 to 7 minutes from
leg 3's figures, and 2 and a half minutes is called what it is, an attempt after the gaps are settled. Only leg 2's lint and hook suites are compared with the first run's. (2) The fixer's time is told in
three parts, with the guard's failed joined pass as one of them and its cause as not known. Leg 3's crates tested again are 62, and the three crates already green are named. By the writer, not the reader.
