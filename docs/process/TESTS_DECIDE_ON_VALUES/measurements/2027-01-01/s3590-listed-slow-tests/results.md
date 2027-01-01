# The 41 slow tests that S3577 listed in 17 crates (measured 2027-01-01)

**The finding.** Of the 41 tests of `../s3577-unlisted-slow-tests/left.tsv`, 38 are under 0.1 s, one is declared end-to-end and no faster, and two are
still over (S3628).

**Method**: `make test-times` of each crate on the new code: each test near the bar alone, the best of up to three, the machine's load taken out. The
seconds before are those of `left.tsv`, read the same way the same day; they were not read again before the edits. The tool prints no time for a test well under the
bar, so "under" is all that is known of those. `rustc` and `task_brief` were not read by it after their last edit: theirs are the times that `make rust-test` printed.

| crate | tests | before, s | after, s | what was done |
|---|---|---|---|---|
| `trials`, `how_sure` | 3 | 0.273 to 0.408 | under | each commit named to `git show` once; shorter periods; one test on no repository |
| `trials`, `setting_trials` | 1 | 0.211 | under | logs of 2 MB under a bar of 1,500 kB |
| `os`, limits and processor time | 3 | 0.159 to 0.311 | under | the grace is handed in, 10 ms in a test; less work counted |
| `os`, `a_hooks_gate_query_with_no_binary...` | 1 | 0.110 | 0.115 | the launcher asked twice and not three times: **still over** |
| `upkeep` | 2 | 0.254, 0.287 | under | no wait for a lock that the test itself holds for good |
| `builders` | 1 | 0.107 | 0.254; 0.034 by `make rust-test` | a shorter wait: **still over**, the two readings not explained |
| `command_rules` | 3 | 0.112 to 0.153 | 0.086 and less | the corpora in two tests; guard files looked for where `guard_files::places` says |
| `queue` | 1 | 0.101 | under; its new half 0.097 | two tests |
| `plan` | 4 | 0.105 to 0.188 | 0.095 and less | one test for each verb; each task's stub wordings read once |
| `lane_dispatch` | 6 | 0.120 to 0.225 | 0.099 and less | `open` asked of values; the poll 1 ms in a test; fewer starts; three tests of one |
| `lane_dispatch`, `a_project_just_added...` | 1 | 0.139 | 0.152 | declared end-to-end, on the real git: the steps between the commands are its question |
| `lane_tier` | 2 | 0.123, 0.176 | 0.080 and less | a shorter limit; three tests over `Places` |
| `land_hand_in` | 3 | 0.107 to 0.128 | 0.098 and less | one commit for each lost swap; short files; two tests of one |
| `land_carry` | 1 | 0.227 | under | one record in 40 of the two large files |
| `measure_time` | 1 | 0.135 | 0.050 | each cut asked once, of the list and the file by turns |
| `measure_usage` | 3 | 0.110 to 0.122 | 0.088 and less | fewer tasks in each report; three tests of one |
| `checks` | 1 | 0.101 | under | the file of 2 MB taken out: `an_untracked_file_is_scanned_to_its_end_whatever_its_size` asks that (0.060 s) |
| `process_checks` | 1 | 0.115 | under; 0.031 by `make rust-test` | the git in memory in place of the real one |
| `rustc` | 2 | 0.120, 0.177 | 0.050 and less | the tree given, so one test alone reads the live pool's log of 57 MB; processes held by a pipe and not by `sleep 0.2` |
| `task_brief` | 1 | 0.165 | 0.062 | 10 and 12 features |

**No fault was planted**: that each smaller test still catches what it was written for was read in its code, not seen in a red run. S3628 asks it of the three
that lost the most.

**Left**: two listed tests and eight unlisted ones in S3628. In `lane_dispatch` 19 unlisted tests read over the bar, two more in `task_brief`, which were not worked: a test of a
crate built on `karo_queue` reads the machine's own `/proc` at each sweep (S3619).
