BLOCKED

**Figure.** Two carry the conclusion, and both hold.

- Median minutes from take to hand-in, under ten code lines: the record 11.3 over 186 changes, made again 11.3 over 186 (13.6 under 50 lines, 708 timed), by a script of my own over `builder-pool.log` and one `git show` a commit.
- The share of `make builder-checks`: the record 246 s and 26%, made again 243 s and 26.1% over the same 186, by the union of the times of the Bash calls that run it, in the transcripts.

The figure that S3776 is ranked by does not hold: "9,000 s over in the 3.18 days, 47 minutes a day". `own.py` over every change gives it from 708 compiles (`none` 638 and `none: same` 70) of 19,333 s, less 708 times 14.6 s. But 14.6 s is the median of the `dep` compiles and 19,333 s is a sum; the mean of those same 687 compiles is 23.2 s (15,910 s). Like with like:

| what the 708 are set against | s over | min a day |
|---|---:|---:|
| the median of the others, as the record does | 9,000 | 47 |
| the mean of the others | 2,900 | 15 |
| the mean of the same crate's others (my own count: 489 compiles, the crates with three or more to compare; 154 have no such pair) | 4,600 | 24 |

**Cases.** The first, the middle and the last of the 186 that `hand_ins.py` writes.

- S1858, 8 lines, 21.5 min, 2026-12-26: what it is called. Four Rust files outside tests, taken 06:57:37Z and handed in 07:19:04Z, most of it in `make builder-checks`.
- 532 T15, 9 lines, 3.9 min, 2026-12-29: what it is called by the record's rule, the take of the tree that handed in. But the task was first taken in `light2` 9.6 minutes before, and the builder in `b2` began from that one's notes. 14 of the 186 were first taken earlier in another tree or hand-out; counted from the first take the median is 12.0, which moves no conclusion.
- S3772, 9 lines, 4.7 min, 2027-01-02: what it is called.

**Conclusion.** That small changes take about half of what they did, that `make builder-checks` is the largest step, and that the changed crate's test program is the largest part of the compiling all follow. Two things do not:

1. The 47 minutes a day, in `results.md` ("Over every change of those hours", both paragraphs) and in S3776's `benefit:` and description. It is called "at most", but it comes of a median taken from a sum and is two to three times what the compiles show, and the benefit is what ranks a speed task. Right would be: some 15 minutes a day by the mean of the others, 24 by the same crates, and the mean beside the median wherever the two kinds are compared. The 28,306 s against 13,100 has the same mistake.
2. `history.md` says `make builder-checks` is "mostly the compile of the changed crate's tests", and S1866's Approach that the compiling is "mostly the changed crate's own test program". The record's own tables say less: compiling is 84.7 of the 190 s, 45%, and that test program 4,373 of some 9,900 s of single compiles, 44%. Right would be "the largest part of the compiling", as `results.md` itself says.

Notes, which block nothing:

- "In half of the cases its first compile starts from nothing" is 48 of 112, 43%; S1866 and S3776 say it rightly. The cases are compiles and not changes: 12 of the 48 are S3503's alone. By changes it is 30 of 50.
- For small changes the 31 to 36 s against 12 are medians over different crates; the means are some 47 and 17.

**Mended.** Both, the day they were found: the saving is 15 minutes a day by the means and 24 by the same crates, in `results.md`, S1866 and S3776, and the means stand beside the medians; "mostly" is "its largest part" in `history.md` and S1866. The notes are taken too: 48 of 112, and 30 of 50 tasks.
