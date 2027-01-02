# S3772: the splits of a long file that make task-origins did not know (2027-01-01)

Method: `make look-script SCRIPT=docs/process/FILE_LINE_CAP/measurements/2027-01-01/s3772-bar-titles/bar-titles.sh` over every task file
with the field `bugfix`, and `KARO_GATE_OWN_BUILD=1 make task-origins` in the task's tree, over the task files of `develop`.

| figure | before | after |
|---|---|---|
| splits whose title the tool does not know | 2 (S1849, S3424) | 0 |
| titles it knows that name no file | 0 | 0 |
| tasks filed as bugs and left out of the figures | 12 | 14 |

The 12 is the 14 less the two, by their titles read by hand; the 14 was printed by the tool.
