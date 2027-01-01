# Holds the ranking ended before their end (S3417, 2026-12-31)

What was counted: the `hold-lifted` lines of `builder-pool.log` with `"by":"its end came"`, all there were on 2026-12-31: 10 lines. One, of
538 T10 at 23:33:20Z, is known to be wrong: its hold was `ON=session`, which no event ends. The other nine name no end, so whether any of them
was wrong cannot be told; one lifted 13 holds (S3381 to S3393, 22:16:23Z) that the session set again at 23:05:19Z.

Since S3417 each line gives the end of each hold (`ends`), and `holds.py <start>` beside this page counts from it:

- `holds ended before their end`: on `session`, or on a time still ahead when they were lifted;
- `holds left an hour past their time`: still in `pool-hold.json`;
- `holds ended by the ranking`: all of them.

It skips the lines from before, which have no `ends`.
