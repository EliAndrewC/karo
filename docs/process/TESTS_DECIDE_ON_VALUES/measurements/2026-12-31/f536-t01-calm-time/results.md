# A new test timed with the machine's load taken out (536 T01, measured 2026-12-31)

**The finding.** Under load the finished check refused a slow new test in 14 of 21 runs and told of it at 100 ms or more in the other 7. It never refused a test of half that time, and
it named none of 40 fast tests past a bar for sure. Before the test's own processor time was made a floor, the slow one was refused in 0 of 22 runs.

The tests are in `fast_new.rs.txt`. The 40 fast ones take 3 ms or less, the least of 15 readings: 14 only reckon, 13 write and read files, 13 start one to four programs. The slow one and the half one only reckon: 55 and 17
million turns, 0.65 and 0.20 s by the least time of a loop (11.8 ms a million); the slow one read 0.8 s when it was first timed, and is called the test of 0.8 s elsewhere.

| by the run, those with a ratio | no floor (`runs-no-floor.txt`) | floor, one start (`runs-one-start.txt`) | floor, four starts (`runs-larger-loop.txt`) | finished (`runs.txt`) |
|---|---|---|---|---|
| runs, at a load of | 22, 47 to 98 | 22, 45 to 63 | 13, 54 to 81 | 21, 42 to 64 |
| slow test refused | 0 | 15 | 8 | 14 |
| slow test's calm time, least, median, most | 0.09, 0.185, 0.38 s | 0.35, 0.52, 0.68 s | 0.34, 0.60, 0.90 s | 0.36, 0.53, 0.69 s |
| half test refused | not tried | 0 | 0 | 0 |
| runs that named a fast test for sure | 0 | 2 | 0 | 0 |

The columns were not taken at like loads. The first three runs of each of the first three had no ratio yet and are left out. Column three was stopped early, for the change of column four.

- **What went wrong without a floor.** The larger of two loops and the least of three runs, as FR-008 and FR-007 ask, both pull the time by the clock down, to about a quarter of the truth.
- **Which loop tells the processor's speed.** `speed.rs.txt` ran the slow test between two loops 60 times and noted the processor seconds of each (`speed.txt`; `speed.py` reckons). As the least of three
  runs, the true 0.65 s read 0.30 to 0.65 with the larger loop, 0.41 to 0.68 with the mean and 0.46 to 0.71 with the smaller, and reached 0.5 s in 30, 40 and 49 of 58. None would have refused a test of half its time. So the floor takes the smaller.
- **Four starts in the loop.** With one, a fast test that starts four programs was named for sure, as 31 and 25 ms, in 2 of 22 runs. Its floor was 0: it used at most 0.01 s of a processor in 60 runs. It waited its turn at each start, and
  the loop at one. With four, no fast test was named for sure in 34 runs, 23 of them at a load of 50 or more (columns three and four, which differ only in the floor's loop: fast tests have none).
- **The least loop learned under load is too long at first.** After 200 loops the processor's least was 17.9 ms in one learning and 14.1 in another, where the machine can do 11.8. Till a calmer moment lowers it the floor reads up to half too high.
- **Fast tests in doubt.** Most runs named a few fast ones of 10 to 20 ms as "on a machine too busy to be sure". That line refuses nothing.
- **Before the loop was as long as the test**, one loop of 15 ms refused the slow test in 7 of 20 runs at a load of 24 to 85 (`runs-one-loop.txt`), and told it as past 10 ms only in 3 of 13 at 59 to 100.

**What it adds to a builder's run.** Nothing where no test is past 10 ms in the run made anyway. In this trial, with 42 new tests at once, a whole `make rust-test` of the crate, its compile and start
with it, took 78 s at the median, where the tests themselves take about 1 s: a heavy case, on a loaded machine. The first four runs on a machine add 50 loops each, a second or two. What this comes to over all
builders' runs is not measured: T02 weighs it.

**Past cases.** Caught 21 of 21: the runs in which the slow test was told of at 100 ms or more. Stopped 0 of 840: the 40 fast tests in those runs. These are made tests, not S1638's own.

**Tests that a macro writes**: none of 13,400 (`git grep` of `#[test]` in every `macro_rules!`).

**Not covered**: a calm machine, and a slow test that mostly waits, which has no floor.

- `loaded.sh <runs> <busy loops>` makes the runs; `tally.py <files>` counts them.
- `calm-count.py [<days>]` is what a look reads: the tests told of at 100 ms or more, the share that a busy machine let by, and those that only the load taken out brought under the refusal.
