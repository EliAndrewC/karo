# S3157: S3154's trial of `LISTS=1` without the DEEPER WHEN lines, read: the lines go for every task

PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred

**Cases.** Every builder of the `b*` and `light*` trees started from 2026-12-30T22:51:16Z, when S3154 reached `develop`, to 2027-01-02T00:00Z that
asked `LISTS=1`: 437. Read 2027-01-02 by `python3 -I compare.py 2026-12-30T22:51:16 2027-01-02T00:00 40` of
`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3154-lists-without-deeper/`. Builders still at work at the end are counted as they stood.

| over the trial | odd, with the lines | even, without |
|---|---|---|
| builders | 215 | 222 |
| wrote answers after the print | 149 | 139 |
| middle print, characters | 19,661 | 14,393 |
| answers | 858 | 1,131 |
| middle length of an answer, characters | 154 | 163 |
| "not settled" | 6 | 11 |
| name a deeper look | 0 | 0 |
| answers with no name, path, digit or "not settled" (`blocked.py`) | 93 (10.8%) | 92 (8.1%) |
| builders that opened a list's page after the print | 70 (33%) | 56 (25%) |
| builders with a red `make decide` | 131 (61%) | 146 (66%) |
| builders with a plan review BLOCKED | 36 (16.7%) | 35 (15.8%) |

`compare.py` counts 221 even prints as without the lines. The other one, S3222, asked with its print cut short by its own command; its next print says it.

## By the rule set beforehand

| the lines go where | read | holds |
|---|---|---|
| thin answers, even no more than 10 points above odd | 1 of 24 against 0 of 16: 4 points | yes |
| plan reviews BLOCKED, the same | 15.8% against 16.7%: 1 point below | yes |
| under half of the even builders open a list's page | 25%; 40% if only those that wrote answers opened one | yes |

**The forty answers** were judged before the key was read, by one reader. Thin: 11, which names nothing that can be looked up (even). On a stricter
reading 7 (odd) and 23 (even) as well, which lean on another answer: 2 of 24 against 1 of 16, 2 points.

**BLOCKED for want of a line left out**: none found. `blocked.py` searches every BLOCKED review for "deeper": of the two hits one is the page
`answering.md` printed beside it, the other a word about a path.

**What it cannot say.** With 24 and 16 answers read, one answer moves a share by 4 to 6 points, so the thin answers alone would show a large
harm only. The answers naming nothing, over all 1,989, and the reviews, over 437 builders, lean the same way and carry more. A line needed once in hundreds of answers would not be missed here: the
pages keep them all, and the print says so.
