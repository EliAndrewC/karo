# How many rows of `stop-timing.tsv` say their processor seconds (S3679, 2027-01-01)

`told.py 2026-12-31T00:00:00Z`, before the change:

| what | figure |
|---|---|
| rows `(all)` and of a Stop's guards, which `make step-times` reads | 29,334, of which 100 per cent say none |
| of those, more seconds than all cores have | 0 |
| steps `hook:*` of those rows with seconds kept by `make step-times` | 0 |

A row is told by its columns: eight where it says the seconds, seven or six before. A guard's own parts are left out, as `make step-times` leaves them.
