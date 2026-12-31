# The figures nobody could read, read by hand (2026-12-31, S2756)

Read once each between 03:15Z and 04:10Z, from the logs, transcripts and records of the machine that runs the builders. The new words stand in each
decision's `ident.json`; S2633's and S850's are those of S2729 and S3127, which read the two on 2026-12-30: 1 of another 20, and 83.6 s.

| task, figure | why it was not read | read now | line |
|---|---|---|---|
| S2210 `unbroken` | names the hand-in's reply, which no log keeps | 0 lost of 102 hand-ins, 159 files (`entries.py`) | above 0 |
| S1280 `unbroken` | the same | 0 of those, and 0 of 5 other files | above 0 |
| S1977 `works` | asks for suites to be run | 0 of 26 parts red at their last run in the lane | above 0 |
| S1988 `works` | asks for suites to be run | 0, two of the five suites having a kept rendering | above 3 |
| S2346 `works` | asks for a built test program | 26 git starts, the most of 76 runs | above 100 |
| S2463 `works` | asks for ten crates' tests | not read: a light tree compiles nothing | 2 or above |
| S2301 `unbroken` | asks for every test program | 0 repairs of 3 read; 30,780 git starts without `lane_flow` | above 0 |
| S2625 `works` | asks for agents to be started | nothing to count: no step's key was judged twice | above 0 |
| S850 `works` | no builder ran at the time | 83.3 s of processor time in 100 s | above 60, a miss |
| S2264 `works`, `unbroken` | the guard refused the script | 0.06% and 9.1 minutes | 0.45%, 60 |
| F532.T01 `works` | no answer given | nothing to count: no decision here is marked | above 0 |
| S2312 `works` | the script reads no builder's tree | 0 of 27 runs of 2026-12-30 | above 0 |
| S2312 `unbroken` | ran out of time | 0 of 10 | above 1 |
| S2340 `unbroken` | ran out of time | 0 found, by a screen | above 0 |
| F530.T20 `works` | ran out of time | 0 of 10 titles | above 0 |
| S2633 `unbroken` | ran out of time | 0 of 20 | above 1 |
| S2025 `unbroken` | ran out of time | 0 of some 65 | above 0 |
| S2621 `unbroken` | ran out of time | 0 | above 0 |
| S2638 `works` | ran out of time | 5 of 448 | above 2, a miss |
| S2866 `works` | the price was on no page | read by look 2 itself: 0 | above 0 |

What each reading rests on:

- **S2210, S1280**: `python3 -I entries.py /karo 2026-12-28T02:01:04Z`. It named two entries, of S2517 and S2879: both stand in the landed commit under
  the same heading, worded again by their builder to the form of an entry. 13 hand-ins had no landed commit under their task's name. It
  first showed one entry of `PLAN_REVIEWED_BEFORE_TICK` held twice, in `history/04.md` and `06.md`: it was so on both sides before the hand-ins
  read, and the second copy is now taken out.
- **S1977**: the event log's `suite` rows. karo-gate's parts 1, 4, 13 and 23 were red from 06:11Z to 06:19Z on 2026-12-30 and green since; parts 2 and 3,
  red then too, are no longer files.
- **S2301**: the greatest `git_starts` of each crate's own rows, so a crate whose tests moved in between counts twice. `lane_flow` alone gives 57,000 on
  2026-12-28 and 50,600 on 12-30, by a count that is not `survey.sh`'s.
- **S2312 `works`**: `siblings.py` names 9 runs. In all 9 the code of the refused file's own module cites the decision on `staging`: the task had just
  added the citation, which the script, reading `develop`, does not see.
- **S2312 `unbroken`**: ten drawn from 3,255 tests, judged by name, comment and a search of the card: a quick reading.
- **S2340**: 1,519 calls by pattern. Those that open a guard file stood in a pool tree, where that is free, in a trial's copy, or were refused or told
  after. A target built in pieces would not be seen.
- **F530.T20**: load was the cause in S2375 alone, tried at a load of 62 against 105 in the red run. S2411 was run under load after its mend. The
  others had another cause, or no section that says one.
- **S2633**: 18 findings have their **Mended.** line; the words of the other two (F532.T48, F533's plan) were changed.
- **S2025**: rows of three guards from 2026-12-28T05:22Z, read by their command's first lines.
- **S2638**: S2681, S2739, S2903, S2904 and S3103, by title.

`entries.py` reads the event log's `carry` rows; the log's names of files are those of the day, so a run after a file moved finds none of it.
