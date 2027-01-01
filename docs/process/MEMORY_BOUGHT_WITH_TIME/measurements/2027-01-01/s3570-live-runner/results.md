# S3570: what the live lane runner holds with the four changes to its memory in it

Measured 2027-01-01, 14:35Z to 14:56Z, on the live `karo-gate lane --work --tier check` (pid 1085356). Read-only. All three builds it ran in that time hold S1003, S3569,
S3469, S3580 and S3558.

## The verdict

**It does not hold under 100 MB. It held 263 MB of anonymous memory in the middle of 21 looks a minute apart, 209 at the least. Its highest resident set was 541 MB,
where it was 690 before.** The figures are of all the changes together, not of S1003 alone. (Here 1 MB is 1,000 kB of `/proc`, 2% more than the probes' MB.)

| | before, 23f946e835 | now |
| --- | ---: | ---: |
| anonymous memory (`RssAnon`), kB | 256,324 and 509,016, two looks | 209,052 to 333,120, the middle one 262,856, 21 looks |
| highest resident set (`VmHWM`), kB | 689,756 | 541,156, 372,376 and 537,164, one for each build |

The level is no lower than the lower of the two looks before. Two looks are too few to say how far the level fell. S3469's looks at a build with S1003 alone
gave 274,040 to 374,480 kB, and highest sets of 600,764 and 337,712. The
peak before was called that of 7 h 41 min, but that was the age of the process: the lane's log has starts at 10:11, 10:21 and 10:35Z, so it too was of one build's minutes. One such
peak against three that differ by 169 MB: part of the fall may be chance.

## Two hours on one build are not to be had, and not needed

- The runner starts again in place at each new build of its tool, and `VmHWM` with it; its pid and start time stay. From 11:01Z to 14:23Z the starts stood 4 to 33 minutes apart.
  Of the last 249 gaps, back to 2026-12-29, two were over two hours. The builds read here had run 17, 9 and 7 minutes at their ends.
- A start has its memory at once: at 14:49:01Z it held 51 MB in the first second, 319 MB in the eighth, and 207 MB in the eleventh.
- Within one build it crept up: the middle of the seconds of 14:41Z was 240 MB, of 14:46Z 263. Whether that goes on past nine minutes was not seen.

## What holds it

| part | MB | from |
| --- | ---: | --- |
| the rows of the two kept logs | 87 | S3580's probe, heap |
| what a ranking leaves | 66 | S3469's probe, heap |
| not accounted for | about 110 | the rest of 263 |

Neither probe read the live process. The rest was not split: by `/proc/<pid>/smaps` nearly all of it lies in malloc's main heap and thread arenas, which does not tell live data from freed.
S3469's probe named the sweeps it did not run (the tells, the builders' ends) as what may be held beside. So the 110 MB holds freed memory and the program's own
too, and is not to be read as live data. S3583 has the question.

## The peaks

Read each second from 14:39:12Z to 14:55:49Z. The third build rose from 250 MB to 496 within seconds at 14:51:52Z, as the runner wrote a builder's end, and was back at 250 by 14:51:56Z. The first
build's 541 MB fell between 14:36:46Z and 14:37:46Z, when an agent of the daily review ended and the next was started. These are times only:
the cause of the peaks is not known. Four builders' ends in the second build, and the earlier review agents' ends in the first, came with no such peak. One reader is ruled out: `tokens` in
`rust/gate/crates/lane_dispatch/src/dispatch/run/review.rs` reads a review agent's transcript whole, but those are 0.1 to 1.6 MB, and none was at work at the third build's peak. S847 has the peaks.

## The looks

| UTC | build | VmHWM kB | VmRSS kB | RssAnon kB | load |
| --- | --- | ---: | ---: | ---: | ---: |
| 14:35:45 | 370be8c057f | 373392 | 306692 | 288732 | 48.42 |
| 14:36:46 | 370be8c057f | 384136 | 349848 | 333120 | 56.82 |
| 14:37:46 | 370be8c057f | 541156 | 282928 | 268960 | 52.53 |
| 14:38:46 | 370be8c057f | 541156 | 310464 | 294752 | 41.08 |
| 14:39:46 | 370be8c057f | 541156 | 317664 | 301780 | 63.59 |
| 14:40:46 | 7e254fee49b | 354652 | 232744 | 209052 | 48.00 |
| 14:41:46 | 7e254fee49b | 354652 | 266536 | 243176 | 41.18 |
| 14:42:46 | 7e254fee49b | 356196 | 265052 | 243848 | 35.65 |
| 14:43:47 | 7e254fee49b | 356196 | 285456 | 267516 | 26.06 |
| 14:44:47 | 7e254fee49b | 356196 | 271856 | 252036 | 25.78 |
| 14:45:47 | 7e254fee49b | 363096 | 309076 | 291812 | 28.94 |
| 14:46:47 | 7e254fee49b | 372376 | 314180 | 298096 | 26.19 |
| 14:47:47 | 7e254fee49b | 372376 | 278096 | 262500 | 33.10 |
| 14:48:47 | 7e254fee49b | 372376 | 272364 | 262856 | 28.60 |
| 14:49:47 | a1a7cff7118 | 361604 | 262784 | 238620 | 30.96 |
| 14:50:47 | a1a7cff7118 | 361604 | 267760 | 245960 | 28.79 |
| 14:51:47 | a1a7cff7118 | 361604 | 270752 | 249768 | 46.26 |
| 14:52:48 | a1a7cff7118 | 537164 | 259720 | 248336 | 29.60 |
| 14:53:48 | a1a7cff7118 | 537164 | 269992 | 259580 | 39.85 |
| 14:54:48 | a1a7cff7118 | 537164 | 288532 | 274940 | 39.34 |
| 14:55:48 | a1a7cff7118 | 537164 | 277916 | 264116 | 38.99 |

Nothing was in swap at any look. The load is the machine's, over one minute.

## How

- `/proc/<pid>/status` every 60 s, with the build from `/proc/<pid>/exe`; the same each second beside it, in `seconds.txt` (UTC, `VmHWM`, `RssAnon`, build); `/proc/<pid>/smaps` 6 times.
- The starts: the `start` lines of tier `check` in `.git/karo-lane/lane.jsonl`. That a build holds a change: `git merge-base --is-ancestor <change> <build>`.
