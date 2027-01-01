# What held the time of the tests of `command_rules` (F538.T19, measured 2026-12-31)

**The finding.** One test held most of it. It had git look for untracked files in the whole tree, then judged four commands for each of some
700 guard files: 11 to 13 processor seconds under coverage, 2.7 to 3.2 now. The whole run takes about a quarter less processor time. Its clock
time is not shown to be under the 15 s bar: of four readings one was, all at a higher load than F538.T15's 18.9 s was read at.

**The whole coverage test program**, old and new by turns, three times each, on 22 processors:

| | before | after |
|---|---|---|
| clock, s | 30.1, 37.9, 29.1 | 18.5, 28.9, 28.2 |
| processor, user and system, s | 52.8, 56.5, 53.6 | 39.2, 44.9, 41.3 |
| load when begun | 80, 87, 101 | 86, 93, 108 |

`make rust-recheck STEP=cover` told 63.3 s of tests for the old code and, a few minutes on, 13.1 s for the new. The load was not read beside
either, so the two are not to be subtracted. An earlier 51.3 s was read before the look for untracked files was narrowed.

**The three longest tests alone**, the coverage program, old and new by turns, three times each; processor seconds, user and system:

| test | before | after |
|---|---|---|
| `a_write_the_walk_cannot_place_is_a_guard_write_for_every_guard_file` | 10.7, 11.9, 12.8 | 2.7, 2.7, 3.2 |
| `every_shell_write_of_a_guard_file_is_refused` | 4.4, 4.9, 4.9 | 1.6, 1.6, 1.7 |
| `a_readme_of_commits_no_integration_branch_holds_is_refused` | 2.7, 3.0, 3.0 | 2.4, 2.4, 2.6 |

**One more, without coverage, one reading each**: `the_frozen_corpora_through_the_pace_check` 3.2 to 0.9 processor seconds.

**What was waiting, not work.** In one run on one thread the first test took 18.7 s after its commands were cut, and 2.2 s once git looked for
untracked files only where guard files stand (`in-one-run.py`, one reading each, at a load of 85 to 110).

**No line lost its test.** The coverage runs of the old and the new code name the same uncovered lines, `make_only_hooks.rs`'s five moved up by 5.

**What is left** is spread: some 330 tests, each under 2 processor seconds alone without coverage but the first and the README test. The five
tests of `readme_hooks::by_merge`, on the real git, hold the most system time, 3.4 of 19.6 s summed over each test alone.
