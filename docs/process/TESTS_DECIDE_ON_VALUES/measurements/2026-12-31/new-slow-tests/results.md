# How many new tests are slow when written (S1638, measured 2026-12-31)

**The finding.** Of the tests that `develop` gained in three days (since 2026-12-28), 1,333 were timed one at a time, and 122 outside an `e2e`
module took 100 ms or more: 9% of the tests and 81% of their time. Both bars had been a written rule since 2026-12-21, which nothing enforced.

| outside `e2e` modules, load 28 | tests | seconds |
|---|---|---|
| all | 1,323 | 101.1 |
| 10 ms or more | 629 | 99.5 |
| 100 ms or more | 122 | 82.0 |
| 10 ms to 1 s, those that the check times again | 608 | 40.3 |

Of the 10 tests in `e2e` modules, 8 took 100 ms or more, 3.5 s: they are few by a rule of their own.

**The time moves with the load.** 544 of the same tests were timed again at a load of 40 to 59. At 100 ms or more: 52 in the first reading, 159 in the
second, 50 in both. At 10 ms or more: 269, 339 and 264. So one time at a busy moment names three tests for each that is slow, and the least of a
few is nearer the truth.

**Where load does not reach.** The 608 tests of 10 ms to 1 s were timed again at a load of 60 to 80, three times in a row, as the check does. 507 of
them had been under 100 ms at a load of 28, and 101 at it or over:

| limit | under 100 ms before, past it by one time | past it by the least of three | 100 ms or more before, past it by the least of three |
|---|---|---|---|
| 0.1 s | 257 | 142 | 96 |
| 0.2 s | 131 | 36 | 80 |
| 0.3 s | 66 | 13 | 61 |
| 0.4 s | 36 | 3 | 39 |
| 0.5 s | 25 | 3 | 34 |
| 1 s | 2 | 0 | 15 |

The three runs share the load of their moment, so their least does not take it away: it leaves half as many sound tests past 100 ms, not none.
So a test near a bar is only named, and one is refused from 0.5 s. The 3 sound ones past that had taken 74 to 93 ms. Of all the new tests, 31 took 0.5 s or more at
a load of 28: 65.3 of the 101.1 s.

**What the check costs** a builder's run: nothing where no test is past 10 ms; else one `git diff` of the crate, 0.04 to 0.06 s; else each slow new
test again, up to three times alone. All 608 above, three times each, are 121 s. Builders' test runs of those three days took 59,014 s in 7,350
lines of the event log. How many runs a new test sees is not known; at four, a GUESS, it is 484 s, 0.8%.

**Not covered**: a name that the same three days also removed somewhere is taken for a test moved and left out. Test programs of a crate built in
no tree's cache are left out too: 1,366 names were wanted, and a name held by two modules counts twice.

- `new-tests.sh <day> <scratch directory>` makes the table: the day's tests from `git diff`, each timed from a program already built.
- `least-of-three.sh <that directory>` makes the second table.
- `slow.tsv`: the 122, slowest first.
- `acted-on.py [<days>]` is what a look reads: the new tests that the check named, and how many the task's last run named still.
