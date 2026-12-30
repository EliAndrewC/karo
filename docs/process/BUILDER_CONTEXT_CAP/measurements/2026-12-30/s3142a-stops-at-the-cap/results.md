# S3142a: how many builders stop at the context cap, and whether a cut of reads would spare the next builder (2026-12-30)

<!-- PROCESS: BUILDER_CONTEXT_CAP.cap -->
**Command.** `python3 -I docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3142a-stops-at-the-cap/stops.py 2026-12-29T00:00 2026-12-30T22:24`,
about 75 s. Transcripts are removed with time, so a later run differs.

**Cases.** All 428 builders of 336 tasks started in that span, none sampled; price 338.2 M (an Opus input token = 1, a cached read 0.1, output 5).
**A stop**: a builder that reached 295,000 tokens, whose last message says its task is not finished, and after which another builder of the task was
started for something else than the repair of a red promotion. The last messages of all 34 stops were read by eye.

## How many

| | |
|---|---:|
| builders that reached 295,000 tokens | 70 of 428 (16%) |
| of them stopped, another builder going on | 34 (7.9% of all), in 32 tasks |
| next builders for any other reason | 58, 16 of them repairs of a red promotion |
| price of the next builders after a stop | 31.0 M (9.2% of all) |
| of it before their first edit | 6.4 M (1.9% of all), 8.4 of their 35.3 turns |
| turns a task (reviewers left out): one builder / stopped at the cap / more builders for other reasons | 27.6 / 87.9 / 44.2 |

- Half of those that reach the cap finish in the band past it. Three more (532 T27, T92, S3019) the script lists as open with no next builder; they
  had finished, and are not counted as stops.
- All four tasks of the look are stops: S3105, S3108, S3110, S3116. Without S3105 and S3108 its mean of 41.8 turns is 38.2.
- Before S3084 landed (2026-12-30T19:12Z) 31 of 369 builders stopped, since then 3 of 59. That is too few to tell a change.

## What fills them

| tokens a builder, thousands | at the end | opening | reads | `make` output | answers to edits | own words | reads in no used block |
|---|---:|---:|---:|---:|---:|---:|---:|
| stopped at the cap (34) | 320 | 22 | 200 | 19 | 12 | 62 | 85 |
| under 295,000 (358) | 157 | 21 | 86 | 18 | 5 | 25 | 38 |

A result's tokens are what the context grew by at the next call. "In no used block" is S3142's rule: the function, type or section printed has no line
named or quoted later. What was read only to understand counts there too, so it is a bound from above on what was needless.
Its share is the same in both rows, 42% and 44%: those that stop do not read more loosely, their tasks are larger.

## Would a cut of reads have spared the next builder?

For each task, one builder doing it all would have held the first one's context and what the next ones gathered after their first edit. It
is spared if that comes to 300,000 tokens or less once the cut is taken off.

| cut from the reads | tasks spared, of 32 |
|---|---:|
| none | 0 |
| a quarter of what stands in no used block | 5 |
| half of it | 8 |
| all of it, chosen without a mistake and without one more turn | 17 |
| all of it, where the next one's reading in is counted too | 5 |

- The middle task needs 38% of ALL its reads gone; S3116 29%, S3110 34%, S3105 46%, S3108 57%. S3105 and S3108 are not spared by any row.
- No cut known comes near a quarter: the function list of S3084 keeps out at most some 11,000 characters a refusal, about 3,000 tokens (GUESS), and an
  outline first loses more than it saves (S3142).
- Sparing one would not save its price. S2167 found that a handoff costs less than growing on, by 381,000 to 530,000 weighted tokens at the
  median. Only the 6.4 M of reading in could be saved, and a longer first builder pays more for each turn.

## Decision

No cut of reads is taken for the sake of the second builder, and the cap stays. A high count of turns at a task that stopped at the cap is the
size of the task.
