# Should a builder's tree start at `staging`'s tip? (S3640)

2027-01-01. **Answer**: not every tree. A start at `staging` would have spared 37 of the last 120 conflicts met at a hand-in, 6 in every 100 starts
of a builder's tree at `develop`. In minutes that saving and its price come out about even; in tokens it saves about 3% of what builders read.
But the spared conflicts can mostly be told beforehand: 28 of a builder's 35 were met by tasks whose own text names a crate that `staging`
was ahead in, and only 309 of 585 starts do. So `develop` stays the start, and S3664 adds that case to those that start at `staging`. It rests on the
tokens too: in minutes it is no more sure than the full move.

## How many would have been spared

Each conflict was laid down again, as the work stood then. It is spared where everything it ran into was already on `staging` as the tree was
handed out.

| the conflict | 29 Dec 19:00Z to 1 Jan 15:29Z | 27 Dec to 29 Dec 18:50Z |
|---|---|---|
| all | 120 | 202 |
| spared | 37 | 18 |
| spared with it: a later conflict of the same builder | 4 | 3 |
| met anyway: with work handed in after the start | 32 | 34 |
| met anyway: a later conflict, the tree already moved onto `staging` | 25 | 39 |
| met anyway: the tree had started at `staging` | 18 | 28 |
| cannot say | 4 | 80 |

The earlier window says little of the whole: 75 of its conflicts were in trees since removed, whose logs went with them. The later is the one
relied on. Two of its 37 were in light trees, a minute each; a light tree gains nothing from another start.

`make tier-counts` counts every conflict, so its 23 to 50 a day is about three times what the start is to blame for. The line this choice
was to be reopened at, 1 among 100 landed tasks, is still passed six times over.

## What one costs

From the conflict to the hand-in's `done` line; a hand-in with no conflict takes 0.15 minutes there (middle of 565).

| later window | conflicts | middle, min | largest | all, min | model calls | read from the cache | written out |
|---|---|---|---|---|---|---|---|
| spared | 37 | 10.4 | 53.8 | 457 | 773 | 117.7M tokens | 773k tokens |
| met anyway | 75 | 6.1 | 137.9 | 1,178 | 2,311 | 366.9M | 2,049k |

The 37 took 53% of what their whole tasks read, and 3.0% of the 3,893M that all builders read in the window (2.3% of what they wrote out).
The minutes of a builder's later conflict stand in its first one's too, so the 4 spared with their first are not added. The calls of the second
row are of 79 conflicts, those 4 among them.

## What a start at `staging` costs

- **A red under the tree.** Of 657 starts at `develop`, 164 would have stood on a tip whose first run of promotion's checks was red, 140 of them a
  builder's. That is at most: a run also holds what was handed in after the tip, and a red may be chance. A builder's checks run its own
  crates alone, and in 12 of the 585 the red was in a crate the task changed. 9 of the 657 would have held a change later ejected (90 of 641 in
  the earlier window, when 17 were ejected). Builders who did start at `staging` took a middle of 18.4 minutes on a tip then red and 13.6 on a
  green one; those at `develop`, which had no such red under them, 17.0 and 13.3 at the same times. No harm shows, in 37 tasks.
- **Compiling.** A tree at `staging` compiles libraries the shared cache lacks: 2.94 minutes a task in builds that compiled one, against 2.43 at
  `develop`, so 0.51 more, 95% between 0.26 less and 1.33 more (122 and 529 tasks, by the same draw). S2226 had 1.6 a start on 2026-12-28 and 29.

For 585 starts: 455 minutes spared, against about 300 of compiling and, if each red in an own crate cost as much as a conflict, 150 more. That
is even, within what the figures can tell.

## Telling them beforehand

| start at `staging` where the task's text | starts moved, of 585 | spared, of 35 | earlier window: of 543 | of 18 |
|---|---|---|---|---|
| (every start) | 585 | 35 | 543 | 18 |
| names a file `staging` is ahead in | 85 | 13 | 52 | 4 |
| names that file with its folder | 92 | 14 | 64 | 6 |
| names a crate `staging` is ahead in | 309 | 28 | 308 | 15 |

The crate's reading keeps 80% of the gain in 53% of the starts, and held in the earlier window, which it was not chosen on. It spares about 345
minutes. Priced as the full move is: about 160 minutes of compiling, and 9 of the 12 reds in a task's own crate, at most about 110 minutes. That leaves
about 27 minutes a day, or 65 were no red to cost anything; at the compiling's upper bound, 410 minutes, it loses. So the minutes cannot be told from
even. What speaks for it is the tokens: about 2% of what builders read, some 1.5% if each of the 9 reds cost as many as a conflict.

## How it was got

In this folder: `starts.py <.git> <the lane's folder> <since> <until> <rows.json>` lays each conflict down again (about a minute), then `python3 say.py
<rows.json>`, `kinds.py`, `tokens.py`, `totals.py`, `compiled.py` and `narrow.py`, each with its words in its first lines. The earlier window was read from
`/diagram/.git`, where the repository stood till 2026-12-29 18:51Z. `conflicts.tsv` has every conflict with its verdict, since the logs it
rests on are deleted in time. `make look-script SCRIPT=<starts.py> ARGS=<since>` prints the figures a later look reads.

Three spared ones were read by hand: S3014, 537 T15 and S3497 each met one commit (S2758, `dc695382d0`, S3523) that `staging` held at their start and
`develop` did not, and nothing in that file came after.

Another agent read this record (`read-by-another.md`): the 37 came again by a count that replays nothing. By its count builders read 3,663M tokens in all, not
3,893M, so the share would be 3.2%.

**Not sure**: whether the builder, starting at `staging`, would have met another conflict by writing other code. Tasks that start at
`staging` today were chosen for it, so their compile minutes need not be those of the rest. The price of a red under a tree was not seen, only bounded.
