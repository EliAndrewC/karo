# The ten slow tests S3590 left (measured 2027-01-01)

**The finding.** All ten are under 0.1 s by `make test-times` of their crates on the new code. Over the bar in those seven crates: tests of `e2e`
modules (`os` 1, `builders` 6) and three of `upkeep` that this task did not work.

**Method**: `make test-times CRATE=<dir>`, each crate after the last edit (loads of 4 to 22 as it printed). Before: the task's text, the same command.

| crate | test | before, s | what was done |
|---|---|---|---|
| `os` | a hook's query with no binary | 0.115 | two tests, each asking the launcher once; the second holds the build's lock itself |
| `os` | a run bounded by its processor time | 0.130 | the bound 20 ms for 500 |
| `builders` | a run's pid is waited for | 0.254 | its `sleep 1` no longer holds the stderr the test reads to its end |
| `command_rules` | an `rsync`'s writes; a tool the task's to build | 0.155, 0.114 | three tests; two tests |
| `queue` | a standalone task ranked in | 0.120 | two tests |
| `upkeep` | a builder's scratch on the external drive | 0.105 | two tests |
| `process_checks` | the day's question | 0.114 | three tests, two on the git in memory |
| `trials` | a look put off; a spoiled trial | 0.104, 0.119 | two tests each; one of each pair on no repository |

**Faults planted** (`make rust-test ... PLANTED=`):

| test | fault | result |
|---|---|---|
| `a_trial_with_no_hours_before_it_is_closed_unjudged_in_little_memory` | `how_sure/pool.rs` holds the pool's log whole | red: 1,520 kB over a bar of 1,500 |
| `book::days` | a segment running over a cut is dropped | red, two tests |
| `walk::builder_next_asks_where_the_branches_stand_...` | `ref_tips::pinned` gives back its name | green, with 10 and 12 features and with the old 20 and 40: the test never caught it |
| the same | `ref_tips::id` keeps no answer | red: 204 against 228 |
