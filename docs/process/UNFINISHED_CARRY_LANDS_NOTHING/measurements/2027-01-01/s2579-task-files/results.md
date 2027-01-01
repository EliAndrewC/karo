# The hand-ins stopped on a conflict in a task's own file, and how many the rules settle (S2579, 2027-01-01)

**Asked**: why S1548's look read 9 stops against a line of 5, and which of them need no judgment.

**Population**: every no-commit carry the event log calls `stopped` with a task's file among its conflicts: 45 from 2026-12-25 to 2027-01-01T12:47Z, none
sampled. From S1548's landing (2026-12-27T07:57Z) on: 24 in 5.2 days, 15 of them with no other file in conflict (`stops.py 2026-12-27T07:57:44Z`).

**Method**: `replay.rs.txt`, a test module put in the carry's crate, gives each commit and base to `carry/foresee.rs`, which applies nothing, by the code of
`develop` at ce53a416ac and with this change; its other test merges each file and looks for a line that a side wrote and the result lacks or holds twice.

| of the 24 since S1548 | as they stopped | by the rules of 2027-01-01 | with S2579's |
|---|---|---|---|
| stop with a task's file unsettled | 24 | 12 | 5 |
| stop on task files alone | 15 | 9 | 4 |

None landed in the wrong task's file. The first 12 went by S1280 (notes folded in) and S2764 (`waits-on:`), which landed after the look's cases.

**The 7 settled now**: words filed above a plan section that its builder filled (F533.T13, F535.T28, S3337); a paragraph filed beside one the other side
changed (S2236, S2672, F535.T10 to T15 in one hand-in); `verify:` and `labels:` each set by one side (S3065, in S3204's hand-in). F533.T13's hand-in still
stops on two Rust sources, so 6 pass whole.

**The 5 left**: a choice in 3: one label set to two values (S2133), a file deleted on one side and changed on the other (S2897), answers taken out by one side and
moved by the other (S2299). In 2 nobody had to choose: a file the builder had made itself before its filing reached the tree (S2139), and a passage
that both sides reworded alike where one took out the empty section under it (S3201). Filed.

No line a side wrote is missing from a merged file, but for the lists of `waits-on:`, merged as sets. The first form laid filed words twice where the builder had
copied them to another place (S2236, S1530): now they are left where the copy is, and a passage only partly copied stops. The second took any words that
stood twice for such a copy, which could lose a line (found by the plan review; no recorded case): a copy is now one the other side added to the base, and lines are counted. All 14 of the 45 that passed by
the old rules still pass.

**The look mended (S3689, 2027-01-01).** `stops.py` called a note lost that the hand-in's tick had taken out into a task of its own. Such a note now counts as
present where a file the same landing added holds its whole words with `(folded into <task> late, `. Read before and after the same day:

| from | task files settled | lacked a line, before | lack a line, now |
|---|---|---|---|
| 2027-01-01T13:43:34Z (S2579's look) | 1 | 1 (S3647) | 0 |
| 2026-12-25T00:00:00Z | 58 | 11 | 6 |

The 5 taken off are S1870, S1991, S1992, S2014 and S3647, each with its `S<n>a` file read by hand. The 6 left (T28, T33, T35, S1526, S1539, S148) are of 2026-12-25
and 26, before S2579's merge, and hold no split note; what became of their lines was not read. With the host's name in the search made wrong, S3647 is counted again.
