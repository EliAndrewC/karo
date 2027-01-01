# The refused batches a newer build left stopped (S3545, 2027-01-01)

`make look-script SCRIPT=docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2027-01-01/s3545-run-again/count.py`, over the lanes of the
listed projects that karo's running build serves, before the change:

`LEFT 0, TWICE 0, NAMED 100; refusals 0, lanes 2, held by hand 0`

No such stop has happened in a served project yet. NAMED reads 100 because there was no refusal to name. In karo's own lane log, which has
its tools in its content and is not changed here, 7 first pass's refusals stopped a batch, and 6 stops were a repeat of one.
