# The queued count under another word, and a wait told in words (S3782)

Measured on 2027-01-02 with `make queued-unstartable` as changed, on the real logs, and on a copy of them in which each row of
`queued-shown.jsonl` was altered.

| stretch | before | after |
|---|---|---|
| 2026-12-29T16:17:51Z to 2026-12-30T16:17:51Z | `NUMBER 59.8 WORK 190` | `NUMBER 59.8 WORK 190` |
| 2027-01-02T00:11:41Z to 04:50:00Z | `NUMBER 4.2 WORK 84`, 35.4 of 278.3 minutes not known | `NUMBER 3.7 WORK 84`, 2.0 not known |

The minutes that were bad are the same 17.1; the number falls since 33.4 minutes more are known, all of them good.

| altered rows, 2027-01-02T00:11:41Z to 04:20:00Z | the number beside `queued` | beside `to come` | no number on the line |
|---|---|---|---|
| S2630, held off until 2027-01-05, in every count | 60.0 | 60.0 (0.0 before) | 60.0 |
| the tasks as they were | 4.0 | 4.0 | 60.0, with 231.9 of 248.3 minutes not known |

- **S1512, S1514 and S1515 wait in no mere words**: their titles say `(waits: S1511)`, `(waits: S1512)` and `(waits: S1514)`, in the middle of the
  title. S1511 was open and counted and could start, so each stood behind a task able to start, which the GM wants to see. None could start at once.
- **Left not known**, 2.0 minutes: a task behind one that the line does not count.
