# S3572: the git starts of one `meets-staging asks`

In `/karo/.worktrees/b7` on 2027-01-01, load average 36 to 44, the tree dirty with this task's two source files, one makefile line and one new
file. Old is the kept build, new this tree's unoptimized one, handed is new with `KARO_TREE_READ` set as `make builder-checks` now sets it.
Each git start listed by `GIT_TRACE2_EVENT` (`turns.sh`, `trace.py`), three turns each, the same answer every time.

| | git starts | git seconds, top level | of them `git status` | `ls-files -o` | system seconds |
|---|---|---|---|---|---|
| old | 20 | 5.01, 2.27, 1.32 | 5 | 1 | 4.4, 2.5, 2.6 |
| new | 17 | 0.67, 0.70, 0.59 | 1 | 0 | 1.2, 1.2, 1.3 |
| handed | 14 | 0.21, 0.23, 0.22 | 0 | 0 | 1.1, 1.0, 1.2 |

Wall and user seconds are not compared: the two builds differ in optimization (user 3.4 to 5.5 old, 5.2 to 5.7 new).
Under this load `ls-files -o` alone took 1.77 s in the first old turn.
