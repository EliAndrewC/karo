# S3351: what a new project's first task waited for

Read on 2026-12-31 by `firsts.py` over the lane's and the pool's logs of each project listed, and in the record of F532.T37's run
(`specs/open/features/532-factory-own-project/sample-run.md`).

| | before |
|---|---|
| projects made ready by the command | 0 |
| builders started with no agent file | 3, in 21 s |
| projects made ready with a task filed and none begun | 0 |

The sample's first task was ready at 17:01:50Z. Its first builder that lived was at work at 17:39:42Z, after the coordinator's tree, the pool's file, a first
builder's tree and 37 links had been made by hand. Part of that wait was for a free place, which this does not change.

`firsts.py <since>` prints the same three again, with the sum of the last two.
