# The lines no test reaches, and what the first tenth of them cost (S3324, 2026-12-31)

**Method**: `make rust-recheck STEP=cover` over all 88 crates at a3d241d7a3f, once, 20:29:25 to 20:40:09 UTC (644 s). `count.py` made `list.txt`
of its output (2,966 lines, 702 files, 73 crates). `recount.py` read the saved reports again by the mended reader: 2,957. The two crates it
could not read again (`text`, `git_seam`) keep their first figure, about 20 lines too many. `left.txt` is what S3324 did not take: 2,686
lines, 56 crates.

**Taken**: 17 crates, 271 lines: author 1, lane_flow 1, spec_files 1, programs/rest 1, set_down 1, comments 2, land 2, git_seam 2, task 3,
checkpoint 4, measure_lane 4, tree 4, cohort 7, places 21, text 32, land_base 33, core 152. 5 of core's are left: `started()`.

**The price**, by `tokens.py` over the builder's transcript, split at marks written between the steps. The edits were made in batches, so
the figures are by batch and not by crate:

| step | lines | turns | minutes | cache written | cache read | output |
|---|---|---|---|---|---|---|
| coverage run, reading, choosing (once) | - | 22 | 12.5 | 67,189 | 1,238,063 | 10,691 |
| 13 small crates | 33 | 26 | 2.9 | 76,452 | 3,214,780 | 20,776 |
| text, with git_seam's repair and the reader's fault | 32 | 26 | 13.5 | 57,481 | 5,080,845 | 23,923 |
| places, land_base | 54 | 15 | 9.0 | 24,095 | 3,447,520 | 11,444 |
| core | 152 | 28 | 25.1 | 63,648 | 7,776,897 | 20,332 |

**At the end**: the same coverage over the 17 crates, on staging's tip 47e6567d31 with the work on it, 521 s (one crate's tests, `lane_flow`,
254 s of them): 16 pass, `core` lists its 5 lines alone. 266 of the 271 are reached or deleted.

**The rest, by simple proportion** (2,686 lines, 9.9 times these 271, the four writing steps alone: 95 turns, 50.5 minutes, 221,676 tokens
written to the cache, 19.5 million read from it, 76,475 of output, by Sonnet 5.6): about 8 hours 20 minutes of one builder, 2.2 million
written, 194 million read, 760,000 of output. Beside it each of the 13 pieces pays once for its own start, two coverage runs, checks and
hand-in, which here were a second builder's work (Opus 5.6): its figures are in the task's report.

**What it does not show**: core's lines are mostly shared test fixtures, cheaper a line than logic. `pace` and `plan` were looked at and not
taken: their lines are scattered error paths, which will cost more each. So the proportion is a least figure, not an estimate from both kinds of line.
