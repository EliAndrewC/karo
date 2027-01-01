# S3460: daily reviews whose end nobody was told of (2027-01-01)

Read at 14:59Z, before the change's landing.

- `look.sh` (from `karo-lane/process-review.jsonl` and the `owed` lines of `karo-lane/lane.jsonl`): 1 run nobody was told of, the one begun 2026-12-31T23:54:19Z. It leaves out a run begun in the last two hours, which may still be at work.
- By hand: the run begun 2027-01-01T14:27:16Z had closed too, and was one it left out. Six `owed` lines name the daily review by `grep -iE 'daily (process )?review|process-review'`, and each is about a builder's task, none about a run's end. So 2 of 2 runs ended untold.
