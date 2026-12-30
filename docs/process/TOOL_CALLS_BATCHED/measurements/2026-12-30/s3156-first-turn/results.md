# Does a builder told its task's title look for the code in its first turn (S3156), 2026-12-30

Read-only over the pool trees' transcripts at 2026-12-30T22:39Z: every builder started since 04:50Z that ran its hand-in.
`python3 -I first.py 2026-12-30T04:50`; `full` prints each first turn, by which the rule of what counts was set.

| the prompt | builders | first turn looks for the code | turns before the first edit, middle |
|---|---:|---:|---:|
| names the task by its id alone (started to 22:27Z) | 104 | 0 | 5 |
| says its title and description, S3141 (from 22:31Z) | 4 | 4 | 4.5 |

- **The mended `pairs.py`** of S3141, at the same time: of 106 builders and 2,468 turns, 500 joinable where the old line told 751 (that run
  two minutes earlier, 2,460 turns), 130 reading turns where it told 381, and 0 second turns where it told 85. The total and the 130 are those of
  S3151's `ranges.py`, run beside it.
- **Why the second turn is no measure**: it looks for the names that the title and the plan section showed in the first, so it always waited.
  With the title in the prompt it still reads what the first turn found. The figure was near all by the fault, and is 0 without it,
  whatever the prompt says.
- **S3141's change stands.** What it was to bring, the look for the code in the first turn, came in 4 of 4 and in none of 104 before. Its
  other half, `git grep -nW`, rests on `found.py`, which never asked for new names.
- **Not shown**: that turns are saved. Four builders are too few for the turns before the first edit; and a builder started in answer to a red run reads
  that run's log first and is told no title, so it stands in the first row.
