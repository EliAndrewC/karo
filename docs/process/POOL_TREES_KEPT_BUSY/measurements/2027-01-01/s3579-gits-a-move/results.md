# S3579: the git programs the runner's pick starts after a move of `staging`

Read 2027-01-01 at a load of 35 to 50. S3558's probe, built again from its session's record: the open repairs, the held tasks and the pick, by the runner's own steps, over a copy of the live
records, `staging` put at its 16 newest moves that touched an open task, a line added to each log at each. Before is `develop` at c4953c5132; after is the same with this work. `GIT_TRACE2_EVENT` told each
program started; the first four moves are left out, twelve read.

| program | before | after |
|---|---|---|
| all | 206 | 122 |
| `ls-tree -r` of the whole tree, where code moved | 6 | 0 |
| `ls-tree -r` of the folders that may hold code | 0 | 6 |
| `ls-tree -r` of the spec root | 12 | 0 |
| `diff-tree` of two spec roots | 0 | 12 |
| `log` of a settings file since the tree's commit | 23 | 0 |
| `rev-parse` of what a commit holds | 36 | 0 |
| `ls-tree` of the folders of features, two readers | 24 | 0 |
| `merge-base HEAD staging` | 12 | 0 |
| `cat-file --batch`, one a reading | 14 | 25 |
| `for-each-ref` | 38 | 38 |
| `ls-tree` of the tree's top | 11 | 11 |
| others, each a list of what moved | 30 | 30 |

- A move: 17 programs before, 10 after.
- Before, by each program's own time, 124 ms a move: the whole tree 40, the specs 31, the settings' log 13, the folders of features and the `rev-parse` 13, `for-each-ref` 8, `merge-base` 4.
  After, that sum tells nothing: a `cat-file` that waits for the next question counts as running.
- The processor time of all git programs (`getrusage`), a move's median, two runs a side: 180 and 182 ms before, 118 and 110 after.
- THE ANSWERS ARE THE SAME byte for byte after each of the sixteen moves, the two sides run back to back. A first pair, 25 minutes apart, differed by a hold that had run out in between.

## NOT measured

- The time a pick takes: not timed, the load was above the 22 cores.
- The live runner after the change: the `looks` trigger of S3579 reads its pass.
- `make builder-next` and the hooks, which read by the same functions.
