# S3738: a form of the task files that the tools at work do not read

`make look-script SCRIPT=<this folder>/early.py ARGS=2026-12-28T00:00:00Z`, run 2027-01-01 before the change landed, 14 s: tasks briefed before
their time 1 (S3452 at 2027-01-01T23:13:36Z, its time 2027-01-30T15:00Z); reports of a task file refused for its form 0; commits with an
open task's file 3,706. It reads standalone tasks alone. Briefs before the
time of a report's hold, listed and not judged, were 3 on 2027-01-01: S3570, S3307 and S3591, the last two within 3 minutes of S3730.

The refusal replayed the same day, by a test since taken out that asked `task_forms::introduced` of each commit of `staging` under `specs/open`
against its parent, the last being 6e5c9d7eac:

| reader | commits since | asked | refused |
|---|---|---|---|
| this tree's, which takes the quotes off | 2026-12-26 | 4,005 | 0 |
| the one before S3730 (`split` with no `unquoted`) | 2027-01-01T12:00Z | 419 | 1, `aefefb708c`, for 595 files |

S3157, S3452, S3453 and S3591 are among the 595. Asked again with a wait moved to a field no tool knows: 0 of 1,706 commits since 2026-12-30T12:00Z refused. A new file that is malformed was then refused too; that was taken out after the replay, and spec-lint tells it.
