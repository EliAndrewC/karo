# What was left slow in `lane_tier`'s tests (S3073, measured 2026-12-31)

**The finding.** The title's figures were out of date when the work began. 533 T06 deleted promotion's search on 2026-12-30, and `waits`, `on_top`,
`ahead` and `with_mend` with it. The 467 tests outside `e2e` were 202, and a run took some 12 processor seconds, not 76. Six tests
took 100 ms or more alone at a load of 28 to 30 (each the least of three), where 245 had. Three of them, in `first.rs`, ran on the real git, since the git in
memory could not list a merged history by `--topo-order`. They are of S3297, later than S2457.

| | before | after |
|---|---|---|
| programs named `git` started in a run outside `e2e` (a stand-in on the `PATH` that counts) | 618 | 28 |
| processor seconds a run, by turns, the middle of 8 (`run.sh`, `turns.txt`) | 11.7 | 8.3 |
| tests outside `e2e` | 202 | 204 |

`make how-sure MATTERS=10% LESS=1` on the processor seconds: BETTER (-10.8 to -1.2), at loads of 53 to 64 on 22 cores.

**The six alone**, old and new by turns, the least of five, at a load of some 60 (`six.sh`), in processor milliseconds:

| test | before | after |
|---|---|---|
| `a_prefix_lacking_a_mend_of_develop_runs_on_to_the_commit_that_took_it` | 983 | 104 |
| `a_prefix_lacking_a_filing_alone_is_taken_first_as_it_stands` | 875 | 89 |
| `a_mend_taken_in_at_the_tip_leaves_the_whole_snapshot_alone_to_run` | 789 | 72 |
| `the_first_tier_s_recipes_leave_the_whole_run_only_where_their_coverage_follows` | 582 | 249 |
| `a_failed_test_of_any_language_is_run_again_at_once_alone` | 201 | 18, and 33 in `a_red_not_wholly_named_and_a_run_by_name_are_run_once` |
| `a_blocking_change_the_register_refuses_keeps_back_no_other` | 197 | 182, and 50 in `where_no_change_passes_nothing_is_pushed_and_each_is_named` |

**Two still stand above 100 ms.** The recipe test runs a real `make` once, whose recipe is what it asks, and reads two more written out. The
register's step asks the audit register three times, and is the one whole step that shows a refused change left out. Its split took no
processor time away: the two together take more than the one did. It parts the rule from the register, no more.

**The faults.** Seven put in by hand (`faults.sh`), one at a time, each turned a test of its own rule red.

**A run thrown away.** The first timing of the new side was of a program built from the last of those faults: the check had printed its kept
green and built nothing. It showed as two tests failing in `run.sh`, and nothing of it is used here.

**What it should take**: 14 ms a test, by the sum in `../../2026-12-28/lane-tier-in-memory/results.md`, 2.9 processor seconds for 204. It takes
8.3, 2.9 times above, on a machine loaded nearly three times over. The rest is the whole steps that show each rule used, and an
unoptimized build.
