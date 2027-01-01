# Which flagged steps are worth asking about (537 T22, 2026-12-31)

**Decides**: `worth-a-look` in `.settings/process-review.json`, the share of a day's step time that a step must lose for a reader to be asked of it.

**Counted**: the first real run, 2026-12-31T23:54:19Z, from its rows in `karo-lane/process-review.jsonl`, by `bar.py`. All steps took 175,565 s a day; 224 flags lost 54,120 s between them, and the cheap reader called 188 of them wrong.

| the bar, in 1,000 of the day | s a day | flags at or above it | of these called wrong | of the flagged loss, in 100 |
|---|---|---|---|---|
| 0.2 | 35 | 94 | 78 | 97.7 |
| 0.5 | 88 | 64 | 52 | 94.8 |
| 1 | 176 | 41 | 33 | 89.3 |
| 1.5 | 263 | 33 | 26 | 86.1 |
| **2** | 351 | 26 | 21 | 82.1 |
| 5 | 878 | 15 | 13 | 71.1 |

At 2 in 1,000 the lines fall from 224 to 26 and keep 82 in 100 of the loss. The stronger reader takes eight, and a run files three tasks.

**What this cannot say**: how many of the 26 the reader calls wrong under its new words, which were not tried on it: a builder starts no agent. F537.T18, which came after that run, takes some of the builds away. The look back reads it on real runs, by `look.py`.
