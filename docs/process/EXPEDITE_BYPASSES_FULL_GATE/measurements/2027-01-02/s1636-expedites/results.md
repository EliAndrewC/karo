# The pushes past the full gate, and the gates they owe (S1636, 2027-01-02)

`looks.py`, beside this page, reads the guard log for the pushes that `EXPEDITE_OK` let through and the owed list for those that `make
expedite` made.
Again: `make look-script SCRIPT=docs/process/EXPEDITE_BYPASSES_FULL_GATE/measurements/2027-01-02/s1636-expedites/looks.py ARGS="2026-12-26T16:25:00Z"`.

| from | what it printed |
|---|---|
| 2026-12-26T16:25Z, when the escape began to be logged | pushes past the gate by hand: 0, full gates owed over a day: 0, expedites: 0 |

The bound: a push refused after its conditions were excused is logged as one by hand, so a figure above 0 is read in the log.
