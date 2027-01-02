# A saving counted by what its task costs (S974, 2027-01-02)

**The answer.** No. Dividing a saving by the task's cost does not pass the bar of `goal.md`, written before the run, even with the true cost, which no filing can know.
Method: S2456's replay, the order as built against the same with cost counted (`cost.py`, all rows in `cost.txt`).

Change in what is lost to waiting against the order as built, with its 90% range:

| order | window 1, minutes | window 2, minutes | window 3, minutes | window 2, tokens |
|---|---|---|---|---|
| size divided, the kind's middle cost | 0% (-1 to 0) | 0% (-2 to +2) | -1% (-3 to 0) | 0% (0 to 0) |
| size divided, true cost | -1% (-3 to +2) | -1% (-3 to +2) | -1% (-3 to +2) | -14% (-31 to -1) |
| points and size divided, the kind's middle cost | +9% (+4 to +14) | +43% (+14 to +116) | -18% (-34 to +7) | +144% (+64 to +251) |
| points and size divided, true cost | +311% (+188 to +448) | +87% (+10 to +121) | +31% (-12 to +104) | +9% (-35 to +63) |
| savings by benefit for effort, unsaid last, the kind's middle cost | 0% (-1 to 0) | 0% (-2 to +2) | -1% (-3 to 0) | +182% (+108 to +245) |
| the same, true cost | -1% (-3 to +2) | -1% (-3 to +2) | -1% (-3 to +1) | +181% (+108 to +240) |

Windows: 2026-12-25T22:00Z to 12-28T14:34Z, to 12-31T03:00Z, and 2026-12-31T03:47Z (the number live) to 2027-01-02T00:00Z; 785, 440 and 482 tasks finished;
148, 53 and 98 say minutes, 4, 17 and 7 say tokens. Tokens in windows 1 and 3 are too few to tell.

- **Why it adds nothing.** Every saving starts early in any of these orders: as built the replay leaves 1, 0 and 1 unstarted and they wait 5, 25 and 7 tasks at the middle.
- **The one gain**, 14% of tokens in window 2, needs the true cost, is of 17 tasks, and is not seen in window 3. With the cost a filing can know it is 0%.
- **The 51 savings that stand unstarted** in `make queue` on 2027-01-02, past S2456's mark of 40, are not the order's doing: replayed on the same builder minutes, 1 is left. What keeps
  them was not read.

**What this cannot say.** The kind's middle cost is taken over the whole record, later tasks included, which favors cost. Percents of 12 tasks are S2451's, read by hand.
No other reader has checked it.

**Again**: in one folder `table.py` and `replay2.py` of `2026-12-30/s2451-number/` (`table.py`'s paths set), `sev.py` of `2026-12-28/s2456-order-weighed/`, and `cost.py`:
`python3 table.py`, then `WIN="<from> <to>" python3 cost.py`.
