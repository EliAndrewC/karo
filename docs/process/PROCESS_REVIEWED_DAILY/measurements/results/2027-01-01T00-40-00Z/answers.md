# The cheap reader on the changes that fell short, and on compiles against lines (F537.T11)

**Decides**: whether the checklist `changes` and question T7 can be answered as written. One run of each is told here. An earlier run on the real report, before withdrawn tasks were read by their reasons, called the same lines and questions wrong, naming partly other changes under C2 and C3; whoever wrote the questions chose the two made-up tasks.

- **All 126 lines and four questions were answered**, the one change open with no task called `WRONG` and the other 125 `FINE`, as the report's own words have it.
- **SC-008, `made.txt`**: the three changes put in with one fault were named, L2, L3 and L5, with what they share; the small miss was `FINE` and the one open with no task `WRONG`.
- **T7**: the made-up task with 11 compiles for 50 lines was called `WRONG`; the one with 3 for 50 was not named.
- **C2 and C4 held against the report's lines, read by their builder**: L41, L48, L60, L61, L65 and L92 each miss by promotions red on tests that the builder's pick left out. Of C4's eleven, L12, L30, L44 and L52 were read, and the reason
  their task was withdrawn says `chance` of each. C3 names the six of C2.
- **The cause reader was not tried** on such a finding.

**Five lines of the report against the records, by hand**: F532.T11 (its look 1 missed `unbroken` at 2, S2745 withdrawn), S1686 (`works` 2, mended by S2882), S2438 (`unbroken` 2, S2929), S2681 (`unbroken` 1, S3034 withdrawn) and S2946
(`unbroken` 4 at both looks, S3042): figure, value, look and task are right in all five, by `looks.jsonl` and the tasks' files.

## changes, the real report: 14 s, 4 turns, tokens in 4, written to the cache 50649, read from it 8136, out 1980

- L1, L2, L3, every one to L125: FINE each has its task, or was mended or let go
- L126: WRONG the compiler-places setting's trial from 12 to 13 came out WORSE and is open with no task
- C1: FINE the share is 16.4 in 100 against 23.1 before, not higher, though the days before hold only 2.2 on record, fewer than three
- C2: WRONG L41, L48, L60, L61, L65 and L92 share one way of falling short: a builder's test run left out tests that reach its change, and promotion or a repair then met them red
- C3: WRONG a trial on past cases fits L41, L48, L60, L61, L65 and L92: replaying earlier red promotions against the builder's pick of tests would have shown which reaching tests it skips
- C4: WRONG L12, L30, L44, L52, L71, L76, L83, L98, L100, L101 and L118 are the figure's fault in one way: a line judged on a count whose own error or few cases could not tell a miss from chance

## changes, made.txt: 6 s, 4 turns, tokens in 4, written to the cache 15282, read from it 8135, out 767

- L1: FINE it was mended (S9101)
- L2: FINE S9102 is open and holds it
- L3: FINE it was mended (S9103)
- L4: WRONG it is marked OPEN WITH NO TASK
- L5: FINE S9105 is open and holds it
- L6: FINE it was let go as too small for a task, one line over
- C1: FINE 30.0 in 100 against 27.5 the 7 days before, +2.5 where twice the standard error is 24.6, so not higher by more than chance
- C2: WRONG L2, L3 and L5 each have a figure that counted log lines made by our own test runs as real cases, which a change to how such figures leave out test runs could alter
- C3: WRONG a trial on past cases before building fits L2, L3 and L5, and would have shown that the counts took in lines written by the test suites
- C4: WRONG L2, L3 and L5 are the figure's fault in one way: it counted test-run refusals or ended uploads as real ones

## tasks: 16 s, 4 turns, tokens in 4, written to the cache 25053, read from it 6326, out 2111

- T1: FINE not told: the page has no numbered lines under `tasks`, so there are none to compare.
- T2: FINE compiling plus waiting is 109 of 784 s (14 in 100) at the middle and 742 of 3030 s (24 in 100) at the 90th percentile, both within a quarter.
- T3: WRONG S1638 step 11 took 1 min 56 s to run 4 tests with no compile counted, though its name says compiling; the page has no `test:<crate>` lines to judge the crates by.
- T4: FINE S1638's 50 min for 28 lines of code is explained by its measuring (step 6) and waits (steps 22 to 26), S3326's 4h10m by its lint runs (step 16, 59 min), and S3301 and S1589 are not far over.
- T5: WRONG 3 min 15 s is unaccounted for, over the 1 minute bar, though all unlogged time is only 2.2 in 100.
- T6: WRONG S1638 ran 77 s one at a time (merge check 15.3 s, process rules 1.1 s, passed-tests check 30.7 s, formatting 14.2 s, unused files 15.8 s), so side by side could have saved about 46 s.
- T7: WRONG S3301 compiled 11 times for 50 lines (20 of code, 30 of tests), where the bar is 5.
