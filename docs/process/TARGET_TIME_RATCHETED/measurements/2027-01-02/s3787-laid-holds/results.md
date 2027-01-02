# Holds for a task, told past its laying onto `develop` (S3787)

Taken by `holds.py <since>` on 2027-01-02, with the code before the change, over the looks kept since each time. A hold counts where it is a
`run-early` line of the lane's log that names a task, and that task's closing commit is in `develop`'s history.

| since | `HELD-PAST-LAID` | `HOLD-UNTOLD` | `HELD-FOR-A-TASK` |
|---|---|---|---|
| 2026-12-27 | 0 | 4 | 26 |
| 2026-12-30 | 0 | 0 | 15 |
| 2027-01-01 | 0 | 0 | 9 |

- `HELD-PAST-LAID`: tasks told as held till the next move, where the closing had been laid over 5 minutes before it.
- `HOLD-UNTOLD`: tasks with over 5 minutes of such a hold told as not held at all. The four (S2322, S2349 twice, S2417) are all in looks kept
  before 2026-12-30.
- `HELD-FOR-A-TASK`: tasks of the looks with such a hold.

The fault had not struck yet. Of the 51 closed tasks that a hold named since 2026-12-20, none had been laid over 5 minutes before the
move that carried it: nearly all are closed by work with code in it, which only promotion carries. A task dropped with
no code is what would be laid first.

`make pace SINCE=2026-12-30T00:00:00Z UNTIL=2027-01-02T04:00:00Z` with the code before and after prints the same page for its 865 tasks
(`held-off-min` 38.3, `between-builders-min` 12.2, 65 lines of tasks held off), in 103 s of processor time each.
