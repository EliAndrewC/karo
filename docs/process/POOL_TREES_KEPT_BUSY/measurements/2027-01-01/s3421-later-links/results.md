# What the tools gained after a project was added, and the lane starts refused beside it (S3421, 2027-01-01)

By `lacks.py 2026-12-31T00:00:00Z`, against the running build 169aeab8bd: 13 files of the tools that a project lacks on both its
branches, 6 in the map project and 7 in the sample, each put there by karo after the links of 2026-12-31 were made.

Beside it, by `grep -c "REFUSED: karo-gate lane start" ~/.cache/l7r-tools/running-lanes.log`: 84. Every start that a move of the running
build asked since S3556 landed was refused as not run through make, in both projects, and the log alone said so.
