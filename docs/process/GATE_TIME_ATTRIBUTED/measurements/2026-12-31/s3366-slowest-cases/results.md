# Lines of suites and crates' tests that name their slowest (S3366)

Counted 2027-01-01 00:50Z from the event log (`.git/karo-events/*.jsonl`), by `slowest.py 2026-12-31`, before the change landed: the lines
with `make` `check-tier`, the runs that check `staging`, from 2026-12-31 00:00Z on.

| step | lines | name their slowest |
|---|---|---|
| suite | 2,374 | 0 |
| test | 1,544 | 0 |

Left out: the runs of builders and repairs, and a suite run alone by `SUITE=`, which writes no such line. The count grows with each run.
