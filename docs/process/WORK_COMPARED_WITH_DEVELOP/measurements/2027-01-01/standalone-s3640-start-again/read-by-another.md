BLOCKED
**Figure.** Conflicts a start at `staging` would have spared, 2026-12-29T19:00Z to 2027-01-01T15:29Z: the record 37 of 120, made again 37 of 120, by a
count of my own that replays no merge: for each file left by hand, `git log` over `develop`..`staging` at the start and over `staging` from the start to the
conflict. 36 of the 37 ran only into commits `staging` held at the start; the other (533 T06, `plan.rs`) has commits on both sides, and only the
record's replay tells it. One the record calls "cannot say" (S3204) reads as spared by mine. `starts.py`, run again, gives the same 37, 35 and 585.
**Cases.** The first, the middle and the last of the 37 spared, each at the pool's log and `git log`:
- S2911, b1, 2026-12-29T19:34Z: is what it is called. `.settings/switches.toml`, changed by `da0616e1dc` and `47bb54831e` before the start, by nothing after.
- S3372, b6, 2026-12-31T23:30Z: is what it is called. All its files by hand met `5da354b80c` (S3401), on `staging` before the start; nothing after.
- S3621, light1, 2027-01-01T15:27Z: is what it is called. Its two files by hand met `0c675f3483` (S3590) and `7af274d4ce` (537 T06), both before the
  start. A light tree, as the record says of two.
**Conclusion.** That `develop` stays the start of every tree follows. The gain given for S3664 does not:
- **Blocks: the two choices are priced differently.** Every tree at `staging` is charged for compiling and for reds in a task's own crate (455 - 300 - 150,
  "even"). The narrower case is charged for compiling alone (345 - 160, "some 65 minutes a day"), and no word says the reds were left out. They do not go
  away with it: of the 12 starts on a red in the task's own crate, 9 are among the 309 it moves (`kinds.py`'s test on the starts `narrow.py` picks).
  At the record's own price, a conflict's 12.3 minutes each, that is about 110 minutes, leaving about 75 in 68.5 hours: about 27 minutes a day, not 65.
  Right would be: both choices at the same prices, "about 27 minutes a day with the reds at their highest price, 65 with none", here and in S3664's
  `benefit:`, which now gives 65 alone.
- **Blocks with it: the range is not carried over.** At the compiling's upper bound, 1.33 minutes a start, the 309 starts cost about 410 minutes, more than
  the 345 spared. So in minutes the narrower case cannot be told from even either. It is still the better of the two, and what speaks for it is the
  tokens (about 2% of what builders read); the record should rest S3664 on that and say the minutes are not sure.
- Note: the telling by crate holds: 309 of 585 and 28 of 35 come again.
- Note: the line of 11 in 100 weighs the compiling alone, though the audit's falsifier names reds too; with them, at the same price, it is about 13.
- Note: all that builders read came to 3,663M tokens by my count against 3,893M, so 3.2% and not 3.0%; nothing turns on it. No script in the folder prints that
  total, nor the 18.4, 13.6, 17.0 and 13.2 minutes on red and green tips, which I did not make again.

**Mended.** Both blocks: `results.md` prices S3664 as it does the full move (27 minutes a day, 65 with no red), says that the minutes cannot be told from
even at the compiling's upper bound, and rests it on the tokens; the history entry and S3664's `benefit:` and details say the same. The notes: the line of
11 says that reds are left out, and `totals.py` prints the sums no script gave.
