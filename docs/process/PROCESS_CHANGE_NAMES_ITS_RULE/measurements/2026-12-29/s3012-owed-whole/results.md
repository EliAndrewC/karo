# What builders were told that their process change lacks, and when (S3012, 2026-12-29)

`python3 -I owed.py 2026-12-29T00:00:00Z 2026-12-30T00:00:00Z`, over the transcripts of builders told so by `make builder-checks` or
`make builder-done`:

```
45 sessions told that a process change lacks something, 6 of them of a kind the first telling did not name
trigger: 26
entry: 21
citation: 11
command: 0
ongoing: 1
share: 2
clock: 13
of the 13 told of the clock field, 7 had been given a trigger's form without it
tellings a session: {1: 35, 2: 8, 3: 2}
```

- **The task's own figures** (67 told of the trigger, 19 of the clock field) were not reproduced. This count takes only the refusal's own words
  in the output of the two commands, within one UTC day, so a log read back by `tail` or `grep` in a later call is missed. How the task
  counted is not recorded.
- **The bound**: most tellings are of work not yet written, which `make builder-checks` tells and does not refuse. A telling is a run spent only
  where nothing else in that run was wanted; that was not measured.
