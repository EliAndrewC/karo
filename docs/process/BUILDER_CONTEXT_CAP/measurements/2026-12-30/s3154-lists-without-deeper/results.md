# S3154: the trial of `make plan-section LISTS=1` without the DEEPER WHEN lines, and the two halves before it

PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred

**What runs.** Since S3154 lands, a task of an even number is printed its lists without DEEPER WHEN, with one line saying so and where the
lines stand; an odd one is printed them as before. The number says nothing of the work, and both halves run over the same days. No
answer has been written without the lines yet: what is below is the two halves before the trial, both printed the lines. S3157 reads the trial.

**Figures.** Measured 2026-12-30, 22:36Z, by `python3 -I compare.py 2026-12-29T22:19 2026-12-30T22:30` (beside this file, which reads
the transcripts by S3143's `lists.py`). Cases: every builder of the `b*` and `light*` trees started in that span that asked `LISTS=1`.

| before the trial, both halves with the lines | odd | even |
|---|---|---|
| builders | 46 | 38 |
| wrote answers after the print | 36 | 29 |
| answers | 228 | 205 |
| middle length of an answer, characters | 182 | 189 |
| "not settled" | 2 | 3 |
| name a deeper look | 0 | 1 |
| builders that opened a list's page after the print | 14 (30%) | 9 (24%) |
| builders with a red `make decide` | 32 | 31 |
| builders with a plan review BLOCKED | 7 (15%) | 6 (16%) |

The halves are alike before the trial, so a difference after it is the lines' or chance's. S3143 counted 82 builders where this counts 84:
the last were still running.

## The rule, set before any answer was seen

Read once each half has 40 builders that wrote answers (29 to 36 came in a day). `compare.py <the landing> <until> 40` prints forty answers with
the half unsaid and the key last: judge each as sound or thin before reading the key.

- **Drop the lines for every task** where all of these hold: thin answers in the even half are no more than 10 points above the odd half's;
  so are plan reviews BLOCKED; and under half of the even builders open a list's page.
- **Put them back** where one fails. Pages opened by half or more say that the lines are wanted, and that the read only moved.
- Either way the trial's code goes (`in_trial`, `trial_told`, `trialed`).

**How sure it can be.** 10 points is a guess at what matters. With 40 a half, a share near 15% moves by about 8 points by chance alone, so the trial
sees a large harm and not a small one. A line that is needed once in hundreds of answers would not be missed here: the pages keep all of them.
