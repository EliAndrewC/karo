# Whether the promotion report adds up (S3378, 2026-12-31)

`sums.py <page or UTC>` reads a page of `make promotion-report` and lays each level of its bullets beside the bullet above it, and each column beside its first row, within
the rounding of the times shown. Bullets of a group that ran at the same time are not added, nor what a step was about (its crates, its slowest tests).

Over the promotions of 2026-12-30T21:05:53Z to 2026-12-31T21:05:53Z: 73 reached `develop`, 51 without a problem and 22 with one. The page made by the changed report: 131 levels and
columns, 0 that do not add up. The page before had the longest column's rows of several promotions: 11 min 24 s of testing Rust code stood where check-5121 had 6 min 51 s.
