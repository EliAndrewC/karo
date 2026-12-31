# What a making of the status line costs once each part reads its own lines (S3349, 2026-12-31)

## Why so much was searched

The line's parts shared one text of the lane's log (25.1 MB): its last 4 MB, doubled until the newest batch, take of main and snapshot stood
in it. Validation is held since 2026-12-22, so the last batch stood 9.9 MB back and the last take of main 10.7: the last 4, 8 and 16 MB were read in turn, and the
16 searched by each part. The last snapshot stood 6 KB back.

## Old against new, by turns

`count.sh`: S3318's program and this one, both unoptimized builds, each on its own frozen copy of the state, the clock standing still. Middle of six runs
a side, load 23 to 54; processor seconds, and in brackets seconds in all.

| what moved before the making | old | new |
|---|---|---|
| nothing | 3.2 (2.9) | 1.2 (0.8) |
| a `landed` line in the lane's log | 9.5 (8.5) | 7.2 (6.1) |

With nothing moved the slowest new run (1.4) is under the fastest old one (2.7). After a `landed` line the ranges overlap (old 7.5 to 11.5, new 4.9
to 8.7), and what is left there is the queues made afresh (S3360).

With nothing moved, by `callgrind`: 10.60 billion instructions old, 2.79 new. Of the new: `lane_log::parsed` 40 percent, the parse of promotion's own
lines 17, the reading of all the kept indexes 14. After a `landed` line: 36.68 billion old, 28.35 new.

## What a making reads

`making.sh`, bytes read by the program and those it starts, the middle of five: 94.6 MB with the landed build (before S3318) on the live state, 59.3 with
S3318's program and 15.7 with this one, each on its frozen copy. No line was empty.

## The line is the same

`same.sh`: the two programs' lines, less the head, on the log cut at earlier points. With validation held, at 7 cuts of 0 to 25,200 lines back: the
same at each. With the hold taken off, at 6 cuts about the last batch: the same at each, four of them with that batch open (`gate`, `gate + fix-up`, and
`fix-up` twice). The head is left out: it is read from the machine's own processes, and in one earlier comparison a builder had ended between the two.
The cuts of 0 to 25,200 lines back were made by an earlier form of the script, which counted lines back and not lines kept.

The optimized new build is not timed: S3318's `looks` trigger reads its processor seconds, S3349's the bytes read.
