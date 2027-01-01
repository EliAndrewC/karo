# Promotions that no daily report counted (2027-01-01, F537.T31)

`make look-script SCRIPT=<this folder>/look.py` lays the count that each daily run's kept report prints beside the promotions that the lane's log shows over in its hours.

| daily run | counted | over in its hours | begun before its start |
|---|---|---|---|
| 2026-12-31T23:54:19Z | 51 | 51 | none |
| 2027-01-01T14:27:16Z | 63 | 64 | `check-5131` |

The fault made to happen, by `make promotion-report SINCE= UNTIL=` on 2027-01-01 with the line at 14:20, within `check-5198` (14:01:21 to 14:34:08):

| stretch | before the change | after it |
|---|---|---|
| 13:45 to 14:20 | 1 promotion, `check-5198` named as in no figure; idle 7 s in 1 stretch | 2, the same named; idle 22 s in 2 |
| 14:20 to 15:00 | 5 promotions, `check-5198` nowhere; idle 42 s in 5 | 6, `check-5198` the longest (32 min 47 s); idle 50 s in 6 |
| 13:45 to 15:00 | 7 promotions; idle 57 s in 7 | 8; idle 72 s in 8 |

So after it the two stretches add up to the whole. The hours of the second daily run, asked for again, give 64 reached `develop`.
