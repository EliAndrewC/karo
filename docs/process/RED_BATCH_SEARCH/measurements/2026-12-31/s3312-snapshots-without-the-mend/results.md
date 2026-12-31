# Promotion's snapshots taken without code that `develop` held

Measured 2026-12-31 for S3312 by `python3 -I lacking.py 2026-12-17 /karo/.git each`, over the lane's log and git: each snapshot merged with the
`develop` it was taken over, a file counted where that merge changes it and it is no filing's.

- 2,140 snapshots; 6 lacked code by this reading. 4 of them ran green and moved `develop`, so what they lacked was let through as a filing's.
- 2 ran red, and are the fault: check-5095 and check-5111 of 2026-12-31, both the prefix of a blocking hand-in. check-5111 ran 31.6 minutes to a
  red that repair r800 had mended on `develop` ten seconds before it was taken.
- No whole tip of `staging` ran red without `develop`'s code: that way the fault has not been seen.
- Since S3297 landed (2026-12-31T12:55:20Z), which mended the prefix: 4 snapshots, none lacking code.
- A first reading gave 39 and is withdrawn: it compared with the merge base, from which code that the two had taken from each other reads as lacking.
