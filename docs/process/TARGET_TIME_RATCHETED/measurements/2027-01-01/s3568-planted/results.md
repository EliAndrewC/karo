# The runs of a planted fault in `make pace` (S3568, 2027-01-01)

Method: the `results.md` and report of 535 T13 (5773146750d) and 535 T11 (dc71578ae48), and the two scripts that ran their faults
(`/tmp/535-t13-faults/run.sh`, `/tmp/535-t11-run.sh`), as S3568's task file counted them from the event log.

| task | red runs told | of them over planted faults | the words its script gave |
|---|---|---|---|
| 535 T13 | 38 | 32, 06:30Z to 06:40Z | `LAST_RUN_OK='a planted fault changes the code'` |
| 535 T11 | 31 | 27, 07:50Z to 08:00Z | `REASON='a fault planted for a moved group'` |

Neither word is on the run's line, so the logs written so far tell none of these runs apart, and their figures stay as told.
