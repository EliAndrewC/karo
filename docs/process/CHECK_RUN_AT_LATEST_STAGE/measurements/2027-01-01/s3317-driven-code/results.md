# Which red suites the pick had missed, and what the wider pick costs (S3317, 2027-01-01)

`looks.py`, beside this page, counts suites red at a promotion for code they start that an earlier promotion had taken without running them.
Again: `make look-script SCRIPT=docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2027-01-01/s3317-driven-code/looks.py ARGS="2026-12-30T12:00:00Z 2026-12-31T14:40:00Z"`.

## The 18 red suites of the nine repairs

Each repair's report and the commits it names were read, and for some suites the promotions between the breaking change and the red were walked.

| repair | suites | where the red came from |
|---|---|---|
| r785 | sync-with-main | no change: the kept tools were removed under the run |
| r788 | karo-gate, land-tooling, parts | its own batch |
| r789 | sync-with-main | its own batch: `tool-source.sh` went from 996 lines to 1,004, past the bar that the suite's push asks |
| r794 | builder-confine-hooks; plan-gate, sync-with-main | the suite had not followed 534 T02; the other two stood mended already by r793 |
| r797 | **guard-log** | **missed by the pick**: 532 T49 changed escalation-hooks' Rust in check-5100; guard-log last ran in check-5095 and next in check-5107 |
| r797 | karo-gate, sync-with-main | its own batch (S3253, S3254) |
| r798 | karo-gate, karo-hook, project-tools | its own batch (S3267, S3266) |
| r799 | karo-hook | its own batch (the setup's files moved into the settings) |
| r800, r801 | karo-gate twice, main-tree-hooks | S3280, its own batch in check-5110, then the same fault again on a snapshot taken without the mend |

So the task's title holds for one red of 18. The gap it names is wider than that one: `plan-gate.sh`'s suite stood unrun for 34 promotions before check-5095, and no
change under `rust/gate/` chose any suite.

## Late reds, as `looks.py` counts them

| promotions | late reds | mean suites of a green one |
|---|---|---|
| 2026-12-30T12:00Z to 2026-12-31T14:40Z: 107 | 4 | 31.0 |
| 2027-01-01T00:00Z to 17:25Z: 104 | 0 | 33.2 |

The four: plan-gate in check-5048 and check-5095, guard-log and sync-with-main in check-5107. The count says that driven code had changed unrun, not that it was the cause: of
the four, guard-log's is the one read to be so, and check-5107's sync-with-main and check-5095's plan-gate had other causes.

## What it costs

535 T02's replay of its 41 promotions (2026-12-30T22:00Z to 2026-12-31T14:40Z), asked of the nine suites this change can choose: 4.6 a promotion before, all by their own
files, and 5.8 after, the 1.2 more being owed runs. Those suites took on the average 6 s (plan-gate), 10 s (guard-log), 20 s (land-tooling), 23 s (review-gate) and 101 s
(sync-with-main) in the logs of check-5200 and later, beside the others.

## What it does not show

- The replay was of the rule's first form. Added after it: the programs' tables of words, and the suites that call the launcher themselves (`gate-write-hooks.sh`,
  `checks-hooks.sh`, `no-poll-hooks.sh`), and the words handed on by a wrapper function or a variable, by which most gate changes choose `sync-with-main.sh`. They add runs to the 1.2; how many was not measured, and `looks.py`'s mean is what will show it.
- The replay leaves out the other suites, whose pick is the same code as before.
- In the replay guard-log is put off in check-5100 and its owed run falls due in check-5104 at the latest, where five other suites were red for the same change and were mended
  together (r795). That it would have been red there is inferred: no suite was run for it.
- The quiet day after has no late red: the gain is for days on which guards' code moves often.
