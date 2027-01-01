# F538.T42: what a coverage task's checks compiled again, and how long a test takes on the coverage build

Read 2027-01-01.

- **Before, trial 5** (F538.T09, tree b2, the Phase lines of `karo-events/538-coverage-overhaul.jsonl`): `make builder-checks` built in the ordinary
  folder at 21:06:35Z (173 s, cut short) and 21:10:29Z (193 s, 12 crates), for four crates that its coverage runs had compiled. Their tests took
  17 to 80 s a crate, 10 to 67 of them timing the new tests alone.
- **After, on this task's own crate** (`rust/gate/crates/rustc`, tree b1): the coverage run compiled 44 crates in 273 s and left older lines
  unreached, so it kept no green. `make builder-checks` after it, the code as it stood: the build 0.7 s with nothing compiled, 699 tests in 34 s,
  4 of them timing tests alone.
- **Why the coverage run's pass did not stand for the tests**: it keeps their green only for a crate with no line left and no new test.
- **A test's time in either build** (`pairs.sh`, `ratio.py`, output in `serial.txt`; one test at a time, the least of 3 runs, by turns, six crates,
  779 tests): 13 were past 10 ms only in the coverage build, 15 only in the ordinary one; past 100 ms 1 and 3. So the bars hold in both.
  538 T33's review had read 18 and 23 of `karo_records`' tests past the bars only in the coverage build; here 5 and 1, against 9 and 2 the other way.
- `python3 checks.py <ISO UTC>` counts it from then on: 35 crates since 2027-01-01T20:00:00Z was the most of one task.
