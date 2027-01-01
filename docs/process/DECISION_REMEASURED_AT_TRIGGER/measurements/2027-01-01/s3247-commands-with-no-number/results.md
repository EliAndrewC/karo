# Which look commands gave no number, and why (S3247, 2027-01-01)

`make look-script SCRIPT=<this folder>/count.py ARGS=<since>` over `looks.jsonl` of every decision, before the change:

| since | commands of the three forms looked at | with no number |
|---|---|---|
| 2026-12-28 | 52 | 28 |
| 2027-01-01 | 13 | 11 |

Each standing command whose latest look had no number was then run once, the `make` before it dropped:

| cause | commands | after the change |
|---|---|---|
| a `make` written before the target, so that `make make queue` ran | 11 figures of S3557, S3197, S3688, S3189, S2451 and F532.T87 | each run prints its number |
| the decision's name cut out of `RULE=` by `make builder-checks` | 2 of S2066 | 175 and 295 |
| `guard-log` with no count where nothing fired | 3 of S2924, S2945 and S3328 | 0, 0 and 0 |
| a pattern of words the script does not print | 1 of F535.T15 | 0 |

Left as they are: S3607, whose script says there are too few cases to tell, and S2882, whose script takes minutes.
