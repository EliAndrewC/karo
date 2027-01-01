BLOCKED

One thing blocks: the reader named as a possible cause of the peaks cannot be it, and S847 is told to look at it first. The verdict on the level stands.

**Figure.** Anonymous memory of the live runner, middle of 21 looks: the record 262,856 kB (209,052 to 333,120), made again 262,856 by a count of my own over the 21 raw
looks in `/tmp/standalone-s3570-samples.txt`. The 1,010 readings, about one a second, in `seconds.txt` agree: the middle by build is 289, 260 and 252 MB. My own looks at
`/proc/1085356/status` on the next build, 1f91a2d042a, gave 221,980 kB some two minutes after its start and 239,492 at 15:00:08Z. All are far over 100 MB. The peaks (541,156, 372,376,
537,164) are in the raw readings too, and all three builds hold all five changes by `git merge-base`.

**Cases.** Three of the table of looks, each against the raw readings:
- First, 14:35:45Z, 370be8c057f, 288,732 kB: in the minute samples, as called. The readings each second had not begun.
- Middle, 14:45:47Z, 7e254fee49b, 291,812 kB: in the minute samples; the second beside it, 14:45:46, has 291,636. As called.
- Last, 14:55:48Z, a1a7cff7118, 264,116 kB: the same in `seconds.txt`, two seconds before the next start in `lane.jsonl` (14:55:50Z). As called.

**Conclusion.** Follows, but for the cause of the peaks.
- Follows: the bar of 100 MB is missed; two looks before are too few for a fall in the level; part of the fall in the peak may be chance; two hours on one build are not to be had (starts
  3.7 to 33.3 minutes apart from 11:01Z to 14:23Z, two of the last 249 gaps over two hours, counted again from `lane.jsonl`).
- **Does not follow: `tokens` in `run/review.rs` as "one reader that could do it".** It is marked a GUESS, but the sources at hand rule it out:
  - It reads only the transcripts of the daily review's agents. At the third build's peak (14:51:52Z to 14:51:55Z) no such agent was at work: the last one closed at 14:45:32Z.
  - In the minute of the first build's peak the three agents' transcripts (n 12, 13, 14) are 520, 275 and 100 kB, with no sub-agents' files. Read whole and copied, that is about 1 MB. The peak rose by 157 MB.
  - It runs at each sweep while an agent lives, not at its end alone. The largest transcript, n 20, 1.6 MB, was open from 14:41:13Z to 14:45:32Z, and the highest set rose by 8 MB in that time.
  - The times are weak too: in the first build 12 earlier reviews closed (n 0 to 11) with the highest set still at 384 MB or less at 14:36:46Z, and in the second four builders ended with no such peak.

  Right would be: the cause of the peaks is not known; `tokens` is ruled out by the sizes and times above; the two times are kept as times only. The same is to be put right in
  `specs/open/standalone-tasks/S847.md` ("A cause to look at first"), or its builder starts on a reader worth 1 MB.

Notes, none blocking:
- The 110 MB "not accounted for" is a subtraction of probes' live heap from a live process's resident memory, so it holds freed memory and the program's own too. S3469's probe itself had 14 to 18 MB
  more resident than live. The record says that live and freed were not told apart; S3583 should not read 110 MB as live data.
- S3469's record has looks between the two columns, at a build with S1003 alone: 274 to 374 MB, highest sets 600,764 and 337,712 kB. They bear out that the peak swings by chance, and are worth a line.

**Mended.** `tokens` is no longer named as a possible cause: `results.md` and S847 say that the cause is not known and why that reader is ruled out. Both notes are taken in: what the 110 MB holds, here and in S3583, and S3469's looks.
