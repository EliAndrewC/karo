# What became of the 122 slow tests added from 2026-12-28 to 12-31 (S3322, 2026-12-31)

**26 are rewritten, 36.1 of the 82.0 s listed.** Each test's row is in `tests.tsv`: its seconds as listed, a reading taken part way, and its fate.

| fate | tests | listed s | what it means |
|---|---|---|---|
| rewritten | 26 | 36.1 | a wait handed in, a smaller world, or the git in memory |
| kept | 17 | 32.4 | the lane's flow tests, on real git by `FLOW_TEST_EXTENDED_WITH_LANE.steps_run_for_real`; reasons in `F491/kept-slow/S3322.tsv` |
| under | 12 | 1.6 | read under 0.1 processor seconds part way, on a busy machine, their own text unchanged; that does not show a wait, so S3350 times them by wall time |
| left | 67 | 11.9 | not rewritten: S3350 |

**No saving is measured.** `listed_s` is one wall time at a load of 28 (`new-slow-tests/slow.tsv`). `read_part_way_cpu_s` is the least processor time of a few
runs alone, at a higher load that was not held steady. The two cannot be subtracted: tests that nobody had touched read 1.0 to 2.5 times higher in the second of two such readings.
The task's 10 minutes of timed trials ended there, so these rewritten tests were never timed as they now stand: those of `process_idents::looks`, `setting_trials`,
`watchdog::guard`, `builder_steps::tests::worth` and `source_block_hooks::under`. Their part-way figure is of the old text.

**What the load cannot explain** in that reading, wall seconds before and after: `spec_cycle::tests::real` 6.4, 4.1, 4.1, 2.5 and 2.2 to 0.20 and under; the long page of `ttt`
4.8 to 0.57; the log that `make decide` reads 2.6 to under 0.07. Each had slept, or had read megabytes, for what it asserts.

**Counted in the code.** Looks in `a_look_is_put_off_a_day_at_most`: 10 to 4. Bytes that the memory test writes and reads: 78 MB to 18 MB. Refused rows of the worth table that go
through a commit, a check and a reset: 10 to 1, all 14 of the table judged by the rule itself. Tests of `looks` on the real git: 2 left, whose commands `timeout` starts.
