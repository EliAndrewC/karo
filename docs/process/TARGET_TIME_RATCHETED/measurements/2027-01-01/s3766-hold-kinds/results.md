# S3766: the hold kinds pace did not leave out, 2027-01-01

Method: `python3 holds.py` in the builder's tree, over the clone's `builder-pool.log` and `pool-categories.json`.

- `grep -c '"hold-category-set"' builder-pool.log`: 0 (no event of the kind existed).
- No `pool-categories.json` stood: no category was on hold, so `STANDING-UNLOGGED 0`.
- The fault is seen in the code alone: no look has named such a task.
