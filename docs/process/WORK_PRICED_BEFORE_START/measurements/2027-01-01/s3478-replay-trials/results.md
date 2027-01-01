# What replays cost beside the runs they repeat (S3478, 2027-01-01)

`ratio.py`, over every replay then on disk with its recorded run (S3426 and S3462, all `plan-review` on Sonnet at low effort):

| trial | replays | dollars a replay | recorded run, at list price | times |
|---|---|---|---|---|
| S3426 | 28 | 0.54 | 0.23 | 2.3 |
| S3462, with the step | 24 | 0.69 | 0.24 | 2.9 |
| S3462, with the step, new faults | 26 | 0.72 | 0.23 | 3.1 |
| S3462, without it | 26 | 0.51 | 0.23 | 2.2 |
| all | 104 | 0.62 | 0.23 | 2.6 |

Why a replay costs more was not looked into. The figure is of one agent on one model; once a run of the trial has finished, the tool goes by that.

Of S3462's 26 copies, 24 hold no build of a tool of ours under their `-target` folder, and two do (S3061 in both arms): one reviewer set
`KARO_GATE_OWN_BUILD=1`, the other asked the launcher for a fresh build. The rest of the compiling was `cargo build` typed by reviewers.

`trials.py <start>` prints the figures of the looks.
