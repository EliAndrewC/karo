# S3565: what the findings guard refused over, before the change (2027-01-01)

`make look-script SCRIPT=docs/process/GM_ESCALATIONS_FILTERED/measurements/2027-01-01/s3565-review-returned/look.py ARGS=2026-12-25T00:00:00Z`

- refused over no review 1
- reviews nothing followed 0
- firings read 276

The one refusal is the coordinator's of 2027-01-01 10:30:39Z, over the state a planted fault had armed. `make guard-log GUARD=escalation
SINCE=2026-08-01` holds no other refusal of this rule and no `review-dispatched`, so no sound refusal was there to be stopped. A review handed
on to a session of another name would be counted in the first figure too: its reader looks at the row.
