# The minutes of a command counted once (S3420, 2027-01-01)

**Decides**: that the lines `run` of one make are one run in `make step-times`, told by the one that ended last.

**Counted**: the event logs of 2026-12-30 and 31, read by develop's kept build and by this task's, the second in a scratch repository whose `.git/karo-events` is a link to the logs.

| step, day | runs before | after | seconds before | after | slow seconds before | after |
|---|---|---|---|---|---|---|
| `check-tier:run`, 2026-12-30 | 520 | 163 | 22,317 | 5,903 | 12,773 | 1,725 |
| `check-tier:run`, 2026-12-31 | 553 | 175 | 91,069 | 21,630 | 6,194 | 1,358 |
| `static:run`, 2026-12-30 | 76 | 2 | 2,309 | 894 | 66 | 0 |
| `static:run`, 2026-12-31 | 154 | 4 | 10,995 | 3,912 | 684 | 0 |
| `ttt:run`, 2026-12-30 | 243 | 110 | 2,394 | 1,929 | 867 | 0 |
| `ttt:run`, 2026-12-31 | 368 | 175 | 7,654 | 6,444 | 285 | 0 |

`make step-times STEP=check-tier:run OF=tail` said 6,322 before and says 1,028 after. `FLIPPED` is 3 in both. The task expected about 3,400, scaled from seconds that had the load still in them.

**Is one process number one make?** In all 10,618 groups of these two days with the same make, tree and number every line begins within 0.07 s of the first: no number came twice in a day.

**What this cannot say**: how long each program of a make took; its `run` line never said that. In 42 of the groups a program ended red and the last one green: such a make is counted green.

**Again**: `look.py`.
