# The timer's limit held against the waiting alone (536 T12, measured 2027-01-02, 00:50 to 01:17Z)

**The finding.** With the cores at 608 and 727 MHz (read twice) and a load of 31 to 33, one pass of `make test-times LIST=1` over `land_carry` left 0 of 194 tests unread. Under the limit on the whole ratio 67 of
240 were left there, and 1474 of 1731 over all crates. The 53 tests listed before come to 0.99 of their listed times in the median.

| pass over `land_carry` | timed alone | unread | rows | the 53 known, median of new over listed |
|---|---|---|---|---|
| limit on the whole ratio (T11's run) | 240 | 67 | 53 | 1 |
| limit on the waiting, the start taken off before the division | 186 | 0 | 157 | 1.39 |
| limit on the waiting, the start taken off after it: as it stands | 194 | 0 | 93 | 0.99 |

- **The last row, closer.** 39 of the 53 are still listed, at 1.08 in the median (quarters 0.92 and 1.18, range 0.43 to 1.72). 14 came out under 10 ms; they had stood at 10.1 to 15.4. So a test within half again of the bar can
  fall on either side of it (`against.py`). Of the 54 new rows 30 are under 15 ms.
- **Waiting and slowness apart.** In 144 readings of 48 of those tests the whole ratio was over 3 in all 144, and the waiting in 1 (`listed.tsv`).
- **Least or middle, larger or smaller loop.** On the same readings the least of three with the larger loop gave 0.93, the middle 1.06, the least with the smaller loop 1.10, with quarters about as far
  apart in each (`ways.py`). None is clearly better, so the calm time is reckoned as it was. T11's trial had read 0.74.
- **The start of the program.** Of 475 runs the processor time over the test's own clock time, at full speed, was 7 ms at half, 10.8 at nine tenths and 19.8 at most. Taken off as 20 ms before the
  division by a processor some times slower, most of it stayed in, and the floor lifted short tests over 10 ms (`starts.py`, `raw.tsv`).
- **New tests refused** (`refused.py`; the made tests of T01 run by a program that reckons as the timer does). Of 560 tries of 40 fast tests, 80 of them at a load near 96, none was refused by the old limit or the new. The test of 0.2 s was refused at 100 ms in
  13 of 14 passes by the new limit and in 9 by the old; the one of 0.65 s in 14 of 14 by both. Waiting was over 3 in 140 of 252 readings at the heavy load, so the limit still tells a busy machine.
- **Just under the bar** (`near.py`). 11 tests of up to about 9 ms, 12 passes at a load of 51 to 64: none of 132 refused by either. Those that only reckon read low, a test of 9 ms as 4.5 to 7.

**Past cases.** Caught 67 of 67: the tests of `land_carry` left unread before. Stopped 0 of 692: the fast and the nearly slow tests above.

**Not covered**: the other 88 crates, which T11 times, and a slow test that mostly waits, which has no floor.

`probe.rs.txt` made `listed.tsv`, `fast-calmer.tsv`, `fast-loaded.tsv` and `near.tsv`; its tests are T01's `fast_new.rs.txt` and `near.rs.txt`.
