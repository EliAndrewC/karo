# How many of promotion's checks and the sessions' calls say their processor seconds (S3658, 2027-01-01)

`told.py 2026-12-31T00:00:00Z calls`, before the change:

| what | figure |
|---|---|
| checks in the `run` lines of the check tier | 534, of which 100 per cent say none |
| steps `promotion:*` and `make:*` with seconds kept by `make step-times` | 0 |
| calls of one make, the followed commands left out | 9,134 |
| of those, filled to 0.5, 0.8 and 0.9 by their command's own `run` line | 2,941, 1,805 and 1,251 |

Most calls are filled by less: a session puts other commands beside its `make`, and the recipe of some starts a tool whose line is of a part of the work alone.
