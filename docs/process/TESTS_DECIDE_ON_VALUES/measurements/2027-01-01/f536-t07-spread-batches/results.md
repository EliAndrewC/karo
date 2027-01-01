# How the loop's least time depends on when its loops are taken (536 T07, measured 2027-01-01)

**The finding.** One stretch of loops does not learn the machine's least time under load. Of 22 batches of 50 loops, taken over 13 minutes at a load of 26 to 57, one came within 1.1 times the
lowest known (10.99 ms of processor time beside 10.20), and the median was 17.6. So the batches are spread over 18 hours. Whether that is enough is NOT shown here: `F536.T09` reads it.

**Why the loop is slow.** The processor is held to 25 W, and the sampler's rows gave it a median of 0.74 to 1.28 GHz in the four windows of six hours to 2027-01-01 15:52Z, with moments of 2.5 to 2.8.
The loop's processor time follows that clock, so its least is that of a short burst, which no window lacked. This link is read from the two records side by side, and was not tried apart.

**Ways of taking 200 loops**, drawn 20,000 times from 700 loops timed one by one, ten every six seconds for 8 minutes (`each.txt`, load 26 to 58, least 11.84 ms):

| way | median least | within 1.1 times that 11.84 |
|---|---|---|
| 200 in one stretch, as before | 16.22 ms | 6% |
| 4 batches of 50, at random moments | 14.57 ms | 17% |
| 20 batches of 10, at random moments | 14.01 ms | 44% |

These shares rest on one fast moment in 700 loops, in one short window: they order the ways and say little of their true size. They also say that **four batches alone are likely too few**, and that many small
batches would do better for the same loops. `APART`, `LEARN` and `KNOWN` are left as planned, for `F536.T09` to judge, because the batches are not alone:

- Each run that times a test times loops beside it, and these lower the least too. 6 to 33 builders' runs an hour told of such a test from 2026-12-31 21:19Z to 2027-01-01 15:50Z (the event log's `slow_new` and `slow_spared`).
- The row kept now was begun on 2026-12-31 at 21:19Z, and was last lowered by 07:55Z, 11 hours later, to the lowest known. It is one case, and it is itself that lowest.

**Not covered**: a learning of 18 hours by the new rule; a calm machine. The programs here are copies of the loop, not the gate's own build of it.

- `learn.rs.txt` gave `batches.txt` (time, load, least processor and clock ms); `each.rs.txt` gave `each.txt` (time, load, ten loops' processor ms); `tally.py each.txt` reckons the table.
- `learned.py` is what a look reads: the kept least beside the lowest known, and the rows learned in batches.
