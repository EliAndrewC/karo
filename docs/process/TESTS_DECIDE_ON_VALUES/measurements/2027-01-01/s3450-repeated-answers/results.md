# Which git starts of lane_flow's tests bring no new answer, and what S3450 took of them (2027-01-01)

**Question**: of the 34,647 gits that lane_flow's tests start, how many tell the lane's steps something new, and of the rest, which can go?

**Method**: `trace.py` puts a trace into `spawn.rs` and `tool.rs` for one run of the whole tests (taken out again after): each start and each
answer, with its test, directory, words, input and callers. `repeats.py <trace>` sorts them. A repeat is an answer that the same words gave last
in the same test. A question asked first in a test, or told otherwise than last, brings something new. One run of each version, each green.

| what the answer depends on | starts before | of them repeats | starts after | of them repeats |
|---|---|---|---|---|
| what commits hold | 19,149 | 1,563 | 18,053 | 651 |
| what the index holds | 3,904 | 1,339 | 3,056 | 517 |
| what the work tree holds | 2,945 | 830 | 2,945 | 830 |
| every ref under a name | 1,184 | 313 | 1,186 | 319 |
| a step that changes the repository | 7,465 | not a question | 7,465 | not a question |
| all | 34,647 | 4,045 | 32,705 | 2,317 |

**Result**: 30,602 of the 34,647 are needed by the steps as they stand, 88%: a step that changes something, or an answer not yet given. 1,942 of the
4,045 others are gone, 6% of all starts; a run without the trace has 32,682 in the gate's log. What is left, 2,317:

- 1,149 that ask of the work tree or of every ref under a name. Nothing git writes says that no file has moved, so each is asked again.
- 517 of the index. Git writes its sum anew when it only refreshes a file's times, and a `write-tree` that stores what it worked out does so too.
- 651 of commits: mostly a `cat-file --batch` of a path that an id's commit lacks. Git says the same where the commit itself is not there yet. S3495 holds what could still go.

**By step of the lane** (`steps.py`, by the functions above each start; the trace holds fourteen of them):

| step | starts before | needed | starts after | repeats left |
|---|---|---|---|---|
| a hand-in | 13,918 | 12,147 | 12,958 | 907 |
| a filing | 9,875 | 9,153 | 9,639 | 521 |
| a promotion | 3,641 | 3,234 | 3,533 | 299 |
| the queue and the watch | 1,569 | 1,210 | 1,388 | 203 |
| a carry or an ejection | 1,211 | 1,044 | 1,180 | 145 |
| a brief and the builders' trees | 1,170 | 839 | 899 | 107 |
| the tests' own, or not told | 3,263 | 2,975 | 3,108 | 135 |

A main checkout's `--git-common-dir` is 39 of the starts, 18 of them repeats.

**The other crates** (the version after): lane_snapshot 2,556 starts, 251 of them repeats; task_tree 1,341 and 258; lane_watch 36 and 24. In the gate's
log of the same night, before: 2,713, 1,386 and 36.

**Time**, from the processor seconds the gate's log has for whole green runs of lane_flow's tests, no run made for it:

| version | git starts | runs | processor seconds |
|---|---|---|---|
| before S3400, 2026-12-31T23:39 to 2027-01-01T00:12 and the run at 00:23 | 55,042 to 55,234 | 9 | 281 to 313, middle 301 |
| after S3425, 04:43 to 05:35 | 34,597 to 34,649 | 6 | 218 to 242, middle 232 |
| after S3450, 05:29 | 32,682 | 1 | 212 |

S3400 and S3425 together: 70 seconds less, 53 to 83 by `make how-sure` (`MATTERS=5%`), which says BETTER. The two lie five hours apart, and the
log holds no load. Other runs of both versions, in the hours between, took 450 to 726 seconds. That is some 3.4 ms a start, near S3400's 4. S3450's own gain is not timed: one run, and a load of 45 on 22 processors. At 3.4 ms its 1,965 starts are 7 seconds.

**Side by side**: 25,240 of the starts left are questions, in 3,834 rows with no step that changes anything between, 6.6 a row. That is the most that could
ever run together; how many of a row wait for the answer before was not read.

**Limits**: a git that a script, a `make` or a test's own `Command` starts is not in the trace. A test's questions are not those of one process in use:
a hand-in, a filing and a promotion are processes of their own, and here one test runs several.
