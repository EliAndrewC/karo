# S3468: what a moved task leaves in the plan of its old feature, before the change (2027-01-01)

By `make look-script SCRIPT=docs/process/FEATURE_TASK_CAP/measurements/2027-01-01/s3468-plan-rows/rows.py ARGS=all`, over every move on the map:

- rows of moved tasks left under the old id: 3 (F536's T05 twice, F537's T08)
- rows naming a new id the map does not give: 0
- tasks moved out of a feature: 946
- lines written by hand of where a task went: 2 (one in F536's plan, one in F537's)

Only open features' plans are read for the first and last figures. Without `ARGS=all` the script counts the moves made after this change alone.

**What those lines cost**: commit `560537cc896` added them, and `make file-staged` held both features back
(`karo-lane/jobs/20270101T025016Z-fileall2.log`). F536's hold named its plan's preamble too, which that commit did not change:
`edd0de51e58` had, with the price written in.
