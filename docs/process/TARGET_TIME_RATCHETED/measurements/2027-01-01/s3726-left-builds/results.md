# Builds that ran on past their tree's release (S3726, 2027-01-01)

`make look-script SCRIPT=docs/process/TARGET_TIME_RATCHETED/measurements/2027-01-01/s3726-left-builds/left.py ARGS=2026-12-30T00:00:00Z`, over
`/karo/.git/karo-events/` and `builder-pool.log`, before the change:

- RAN-PAST-RELEASE 1: a `placed-cargo` build whose tree was released while it ran (S3687's, tree b5).
- NAMED-ANOTHERS 1: that line names S3533, which held the tree as it ended (3159.8 s).
