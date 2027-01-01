# The stopped runs of `split-count`, `task-time` and `task-add` (2027-01-01, S3644)

`python3 -I cuts.py 2026-12-30T00:00:00Z`, on 2027-01-01 before the change landed. It reads the event log and writes nothing.

Each of the 8 stopped runs of builders' trees since 2026-12-30 was set against the builder's Bash calls in its transcript, by its session
and its times:

| run ended | target | tree | what stopped it |
|---|---|---|---|
| 12-30 05:02 | split-count | b5 | the call's `timeout 170` |
| 12-30 19:44 | task-time | b1 | the builder's own stop of its background command |
| 12-31 09:07 | split-count | b2 | the call's `timeout 50` |
| 12-31 09:08 | split-count | b2 | the call's `timeout 50` |
| 12-31 20:49 | task-add | b6 | the call's `timeout 170` |
| 01-01 02:08 | task-add | b5 | the call's `timeout 110` |
| 01-01 04:06 | task-add | b6 | the call's `timeout 110` |
| 01-01 09:59 | task-time | b1 | the call's `timeout 170` |

None was stopped by the harness's own limit: a call past it is moved to the background and goes on.

Bounds: a run that wrote no phase line is not counted.
