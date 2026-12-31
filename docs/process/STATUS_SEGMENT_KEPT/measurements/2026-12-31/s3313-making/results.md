# What one making of the status line costs, and what S3313 took off it (2026-12-31)

## Where the time goes, the landed build before the change

`valgrind --tool=callgrind` of one `karo-gate lane segment`, the optimized build, load 30: 7.95 billion instructions, `fields` 81 percent.
Of the whole: the queued count 32 percent (`designated::standing` 19), `stage_queues` 28, `active::count` 9, `lane_log::parsed` 14.

## Old against new

`snapshot-count.sh`: each binary on its own frozen copy of the repository state, neither with a kept queued count, the builder
(unoptimized) profile, load 31 to 44. Billions of instructions.

| part | old | new |
|---|---|---|
| the whole run | 45.92 | 43.05 |
| `fields` | 40.69 | 37.82 |
| `stage_queues` | 16.11 | 14.19 |
| queued count | 12.64 | 11.46 |
| `held_and_subjects` | 6.74 | 6.55 |
| `designated::standing` | 6.27 | 5.28 |
| `landed_given` | 3.15 | 1.42 |
| `early::standing` | 2.54 | 2.02 |

One run a side. 6 percent fewer instructions in all.

## Timing does not settle it

Ten runs a side by turns at load 37 to 60, kept count removed before each: single runs took 5.9 to 27.0 processor seconds, the means
14.7 new and 13.3 old, the medians 13.9 and 11.9. The spread is larger than the change, so no time is claimed.

## The kept queued count

`rust/guard/shared/queue/src/builder_queue/policy/count.rs` already keeps the count 60 s while work is designated, and drops it when the
pool's log grows. A run that reads it costs some 12 billion instructions less on the builder profile, which made a first pair of counts
look like a regression.
