# What the two agents answered, whole, on page.md

## tasks-1: 13 s, 4 turns, tokens in 6, written to the cache 19307, read from it 6447, out 1850

- 1: FINE rust-test:slot-wait is a wait for a free place to compile, as its name says (14.7 s median, 1.4 min a day)
- 2: WRONG builder-done:write:lists takes 6.4 s at the median where some tenths of a second were expected, against 0.6 s the week before, over 122 runs (12.0 min a day)
- 3: FINE builder-checks:reach-pick is only faster than expected (0.6 s median over 272 runs) and loses nothing
- 4: WRONG task-add:holds takes 4.9 s at the median where about 1 s was expected, with a longest run of 92.1 s (24.2 min a day)
- 5: FINE open task S1002 names queue:run
- 6: WRONG promotion:suite karo-gate.sh.23 had a longest run of 20 min 1 s where tens of seconds were expected, with 4 slow runs of 46 (36 min a day)
- 7: WRONG promotion:move had one run of 52.0 s where about 1 s was expected to set develop to the checked commit
- T1: FINE no three numbered lines without an open task are shown to share a step, tool or starting day, since line 5, the other task-list step beside lines 2 and 4, is held by S1002
- T2: FINE compiling plus waiting is 55.8 of 483 s (12 in 100) at the middle and 196 of 1438 s (14 in 100) at the 90th percentile
- T3: FINE the page has no test:<crate> line, and each told test step over a minute also compiled (such as S3100 step 8, 1 min 57 s for 282 tests), so the report cannot part the two
- T4: FINE S3137 (2 min 55 s) is within its bar, S3142a and S3106 are measurement work, and S3100 (23 min 58 s for 38 lines) shows waits during its trials (steps 15 and 16, the latter 4 min 5 s)
- T5: FINE time no step logged is 1.1 in 100 (46.5 s), of which 2.9 s is unaccounted for
- T6: FINE the most one told task could have saved is about 3.1 s (S3106: 1.3 s, 1.3 s and 0.5 s), under 30 s

## promotion-1: 11 s, 4 turns, tokens in 6, written to the cache 21215, read from it 6447, out 1564

- 6: WRONG suite karo-gate.sh.23 has a 17.6 s median against an expected tens of seconds, but 4 of 46 runs were slow, the longest 20 min 1 s, and no open task is named.
- 7: WRONG promotion:move took 52.0 s in one of 54 runs where about 1 s was expected, and neither its name nor an open task accounts for it.
- P1: WRONG check-5116 took 1 h 21 min, 3.3 times the 24 min 51 s middle, with 12 changes and 121 crates compiled in about 4 min 36 s, so builder r802 (31 min 45 s) and check hooks-changed (23 min 40 s and 17 min 52 s) held the time, while check-5086 (11 min 55 s) is explained by its 24 changes and 63 crates.
- P2: WRONG suite sync-with-main.sh ran 3 times its 3 min 26 s middle or more in 6 of 47 runs, the longest 20 min 4 s.
- P3: WRONG needless recompiles (15 min 18 s and 1.3 s) and compiles with nothing to do (4 min 57 s) come to about 20 min 17 s, over the 1 minute bar.
- P4: WRONG side by side would save at most 2 h 18 min of 13 h 33 min (17 in 100), and builder r802 ran 31 min 45 s with nothing beside it.
- P5: FINE the longest UNCOVERED stretch is 28.5 s, and check-5116's four come to 86.6 s of 1 h 21 min (under 2 in 100).

## tasks-2: 12 s, 4 turns, tokens in 6, written to the cache 16918, read from it 8874, out 1708

- 1: FINE it is the wait for a free place to compile, as its name says (14.7 s at the median, 16 runs)
- 2: WRONG writing the lists again takes 6.4 s at the median where some tenths of a second were expected, over 122 runs, 12.0 min a day
- 3: FINE it is only faster than expected (0.6 s at the median) over 272 runs
- 4: WRONG setting a new task beside the open ones takes 4.9 s at the median and 92.1 s at the longest where about 1 s was expected, 24.2 min a day
- 5: FINE S1002 is open and names it
- 6: WRONG the longest of 46 runs took 20 min 1 s where tens of seconds were expected, with 4 slow runs costing 36 min
- 7: WRONG one of 54 runs took 52.0 s to set develop to the checked commit, where about 1 s was expected
- T1: FINE no cause is shown to be shared by three or more lines, as lines 2, 4 and 5 are different steps and line 5 has S1002
- T2: FINE compiling plus waiting is 55.8 of 483 s (12 in 100) at the middle and 196 of 1438 s (14 in 100) at the 90th percentile
- T3: FINE not told: the page has no `test:<crate>` line, and long test steps such as S3100 step 8 (1 min 57 s, 282 tests) also compiled, so test time cannot be parted out
- T4: FINE S3100 took 23 min 58 s for 38 lines, over three times 5 min, but its steps show long waits while trials ran (step 16, 4 min 5 s), and S3106 and S3142a were measurement work
- T5: FINE time no step logged is 46.5 s (1.1 in 100), of which 2.9 s is unaccounted for
- T6: FINE the steps listed as able to run side by side add up to at most about 3.1 s in one task (S3106), under 30 s

## promotion-2: 14 s, 4 turns, tokens in 6, written to the cache 18851, read from it 8874, out 2148

- 6: WRONG suite karo-gate.sh.23 reached 20 min 1 s against a 17.6 s median, 4 slow runs of 46 costing 36 min, and no open task is named.
- 7: WRONG promotion:move took 52.0 s in 1 run of 54 where about 1 s was expected, and the line shows no wait or open task.
- P1: WRONG check-5116 took 81 min, over three times the 24 min 51 s middle, with 12 changes and 121 crates compiled in its two listed builds, its largest part being builder r802 at 31 min 45 s (the longest without a problem, check-5086, took 11 min 55 s with 24 changes and 63 crates listed, largest part check rust-changed at 6 min 36 s).
- P2: WRONG suite sync-with-main.sh reached 20 min 4 s against a 3 min 26 s middle in 6 of 47 runs, and suite karo-gate.sh.23 reached 20 min 1 s against 17.6 s in 4 of 46.
- P3: WRONG needless recompiles of 15 min 18 s and 1.3 s plus 4 min 57 s of compiles with nothing to do come to about 20 min 16 s, over the 1 min bar.
- P4: WRONG check hooks-changed in check-5116 ran 23 min 40 s with no other check beside it, and side by side would save at most 2 h 18 min of 13 h 33 min (17 in 100).
- P5: FINE the longest UNCOVERED line is 28.5 s, and check-5116's four come to 86.6 s of 81 min (1.8 in 100).

## cause-1: 292 s, 37 turns, tokens in 26, written to the cache 167423, read from it 1189278, out 19549

- P4: TASK promotion runs rust-changed and hooks-changed one after the other in every run, though neither was seen to need the other | NOW 9 h 53 min of checks a day in 91 runs | SHOULD 8 h 45 min, a GUESS at half of the 2 h 18 min that is the most it can save | BY make promotion-report SINCE=2026-12-30T21:12:00Z UNTIL=2026-12-31T21:00:00Z (S3354 is to make this target) | WHY the knob check-tier-checks names the two targets and the tier runs them in order (docs/process/audits/check-tier-checks.md, line 4); in check-5116 hooks-changed began at 15:40:32Z, as rust-changed ended, and ran 23 min 40 s; S3354 found the same order in every run but only reports it; I found no decision for the order and did not read the runner's loop; load was 42 to 70 on 22 cores that afternoon, so a trial must show that the suites do not slow by as much as is saved
- 4: ESTIMATE it also gives the new task its place on the priority list, marks it in or out of the designated work, commits it alone and files it onto staging, and from there onto develop where it may go at once
- P1: NOTHING its red was a 10 s bound in karo-gate.sh.13 that r802 laid to machine load, without reproducing it, and widened; the slow launcher behind part of the suites' time was mended the same day by r804 (8e67dcb9588, 0.45 s to 0.06 s of processor a call)
- P2: NOTE F535.T04 sync-with-main.sh reached 20 min 4 s, failed, at 17:56Z on 2026-12-31, before r804 made each launcher call cheaper (8e67dcb9588), so time the suite again after that commit first; the 20 min runs of karo-gate.sh.23 are another fault, already mended by r800 (473bfec7e51)
- 6: NOTHING two runs hung to the 1200 s bound, at 11:47Z and 12:43Z, on S3280's wait for a refresh nobody had started; r800 mended it (473bfec7e51, the suite then took 8.5 s), S3312 now keeps a promotion from running without a repair that develop holds, and no later run in the log passed 93 s
- P3: NOTE S3259 the same in promotion's own tree, where seven builds from 04:17Z to 08:28Z on 2026-12-31 compiled 9 to 60 crates each whose reason reads "none: same", almost all under a new unit id though many had the same content, and six of the seven took nothing from the shared cache; no later build that day had 9 or more
- 2: NOTE F537.T02 the count on this page is wrong, since the event log's builder-done write:lists lines give 122 runs on 2026-12-30 with a median of 0.6 s, a longest of 3.2 s and 1.7 min in all, not 6.4 s, 9.8 s and 12.0 min; hold the new program to these lines
- 7: NOTHING develop was moved within 1 s in that run, check-5050 (run ended 21:16:02Z, moved 21:16:03Z), and the other 51 s passed before its promoted line was written; one run of 54 lost under a minute
