# The refused tips a newer build left behind (S3397, 2027-01-01)

`make look-script SCRIPT=docs/process/FOREIGN_RED_EJECTS_NOTHING/measurements/2027-01-01/s3397-asked-again/count.py`, over the lanes of
the listed projects that karo's running build serves, before the change:

`LEFT 0, TWICE 0, NAMED 0; refusals 3, lanes held by hand 1`

The lane held by hand is the sample's: its `lane-1` was refused on 2026-12-31 at 17:41Z on karo's own citation check, and its tips at 19:08Z
and 19:12Z. S3352 mended that check and is on `develop`; nothing asked the tip again. The lane was also held by hand that day, so the
script counts it apart.
