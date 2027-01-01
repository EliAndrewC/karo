# How much agents' own scripts hold (S3504, 2027-01-01)

**From** the memory sampler's rows, one about every 10 s, each with the largest process: 56,336 of them, 2026-12-24T11:16Z to
2027-01-01T06:22Z. A script that was never the largest, or lived between two samples, is not seen, so each count is a floor.

| python processes that were the largest | of 241 |
|---|---|
| past 0.5 GiB | 184 |
| past 1 GiB | 79 |
| past 1.5 GiB | 52 |
| past 2 GiB | 44 |
| past 2.5 GiB | 33 |
| past 3 GiB | 20 |

The largest held 4.10 GiB. They are scripts on standard input, and files in `/tmp`, of builders and helpers alike.

**Ended by memguard**: of its notices that stand, from 2026-12-24 on, two name a python of this container, both at 4.0 GB (2026-12-29 17:07 and
2027-01-01 01:09, Eastern), and three one of `/diagram`'s, 0.8 to 6.1 GB. Before that the notices are gone; S1119 records one, at 2.5 GiB on
2026-12-22. So three of this container's in the two weeks asked about, the days before 2026-12-22 not known.

**Under the bound**, `RLIMIT_DATA` at 1 GiB: python 3.14 raises `MemoryError` and exits 1, 40 threads start, node 22 starts, ends with `FATAL ERROR` (134) when its heap
is full and throws a `RangeError` for a buffer. The launcher adds 10 ms to a start, the mean of 50.

**The notice over a week of real calls**: 119,991 Bash calls, 19,588 that name python or node. It would have been given 6 times. Two scripts had met
the light builders' older bound, three were tests of a bound, and one was a traceback that quoted the word in its own code. The test
was narrowed for that one: the line must now open with the error.

**The figures of the look**: `count.py <since> past | told | stuck`. On 2027-01-01, since 2026-12-24T11:16Z: 8.6 scripts a day past 1.1 GiB,
saved ones left out; 0 told; 0 trees told more than three times in a day.
