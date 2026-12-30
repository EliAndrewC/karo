# The rules of `lane_tier`'s search tried on values (S2457, measured 2026-12-30)

**The finding.** One rule of the tier's search, which change a red is charged to where a `[blocking]` cure lacks what it was built on, was
tried by a whole step of the tier for each of its cases: `cures.rs` took 4.2 s for 12 tests. The rule now stands apart from the runs it
judges (`red/bisect/judged.rs`), and a case of it is a list of words that takes some 17 ms, most of it the start of the program.

| | before | after |
|---|---|---|
| calls to the C library in a run of the tests outside `e2e` (`../../2026-12-28/lane-tier-in-memory/shim.c`) | 1,850,518 | 1,608,987 |
| of these files opened to read | 299,551 | 239,405 |
| of these `statx` | 373,599 | 350,181 |
| instructions of the 36 sampled tests, what lies under every test alone (no test changed) | 1,747 million | 1,632.5 million |
| processor seconds a run, by turns, the middle of 8 (`turns.txt`) | 85.7 | 76.4 |
| tests outside `e2e`, of 470 and 472 in all | 465 | 467 |

`make how-sure MATTERS=10% LESS=1` on the processor seconds: CANNOT TELL (-11.6 to +11.9), at loads of 27 to 37 on 22 cores. The counts do not
move with the load.

**By test, alone** (`each.sh`): the 11 tests taken out or renamed took 2,751 ms together, the 13 in their place 274 ms. The two sides were
taken at different loads (6 before, some 30 after), so the sums of all tests, 61.0 s and 67.1 s, are not set against each other. The modules
that lost worlds, before and after at those loads: `cures` 4,160 to 534 ms, `direct` 3,114 to 1,775, `develop` 1,834 to 500, `beyond` 1,339 to
735, `untested` 1,718 to 931, `another` 473 to 375. `ahead` lost one world of 17 and went from 2,005 to 4,715, by the load. `waits` and the
modules not touched stood as they were or rose with it.

`a_change_whose_revert_does_not_apply_is_not_asked`, one of the 36 of `sample.txt`, is among those taken out, so 35 of them run from here on: S2421's
look at their instructions reads some 1 in 36 lower for that alone.

**The smaller tests catch what they are for.** Six faults were put in by hand, one at a time, and the tests run. Each turned one test red:

| the fault | the test that went red |
|---|---|
| the run that holds the cure's base not asked | `a_prefix_red_twice_is_passed_where_the_cure_s_base_is_green` |
| two runs that share no case taken as one red | `a_prefix_red_in_two_cases_that_differ_is_passed_though_the_cure_s_base_is_red` |
| the same for a placed suite | `a_suite_stands_before_its_change_only_where_no_cure_is_its_reason` |
| a red cure not charged | `a_prefix_red_with_the_cure_alone_is_passed_and_a_red_cure_charged_at_its_place` |
| an ejected repair taken for a mend | `a_red_joins_a_repair_only_where_staging_holds_it_and_git_says_its_snapshot_lacks_it` |
| the log read again from its top for each move | `a_long_log_is_read_in_one_pass` |

The second passed at first, as it did not change whom the search charges, and its test now holds the runs in their order too.

**What it should take**: 6.0 processor seconds, by the sum in `../../2026-12-28/lane-tier-in-memory/results.md`. It takes 76.4, 12.7 times above.
The rest is the whole steps that the other modules still run, `waits` first; it goes on in S3073.
