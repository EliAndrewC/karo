# What `make queue` and `make builder-next` cost, before and after S1002's first part (2027-01-02)

Base `0d4e7fcd33`, built with line tables and run directly, against the same tree with S1002's changes. The bar is 2 s (493 T36).

Seconds by the clock, `/usr/bin/time`, the builds by turns, 22 cores. The first run of the new build, which writes the kept files, is left out
(23.1 s and 10.0 s).

| round, load | `queue` before | `queue` after | `builder-next` before | `builder-next` after |
|---|---|---|---|---|
| 1, 29 to 33 | 12.0 | 17.7 | 6.5 | 4.9 |
| 2, 32 to 34 | 13.2 | 7.1 | 12.2 | 10.6 |
| 3, 37 to 40 | 24.1 | 5.8 | 7.0 | 4.6 |
| processor seconds, round 3 | 18.6 | 4.6 | 6.1 | 4.5 |

Three pairs at a load above the cores: the clock moves by two to three times on one build, so the counts below are the surer figure.

Instructions, `callgrind`, the command's own process without its gits, one run each:

| | before | after | less |
|---|---|---|---|
| `queue` | 8,529 M | 6,899 M | 19% |
| `builder-next` | 7,387 M | 7,071 M | 4% |

Of the 7,071 M left, by inclusive cost: the ranking 4,581 (the gather 2,355, of it the designated work's set 1,451; the spec texts 786; `put_forward`
528; `finished` 349; the rest under 210 each), the waits on nothing 390, the stopped builders 255, the walk 198; about 1,400 outside them, mostly the
two logs parsed on other threads. No one part is more than a third of it.

What they print was the same, line for line, in each pair of old and new runs between which nothing moved (`builder-next` 99 lines, `queue` 41).

Not taken: no reading at a load under the cores, and none of a ranking shared with the runner.
