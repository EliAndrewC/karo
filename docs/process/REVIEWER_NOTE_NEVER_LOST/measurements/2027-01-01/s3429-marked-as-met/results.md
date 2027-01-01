# The second reading of the 45 notes S3370 marked as met (S3429, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Counted: the `note-mark-check` agent's ruling on each of the 45 notes the task names, against the mark it had that day (44 by S3370, RN-159 by S2661).
Command: `make coverage-bundle IDS="<the 45 of S3429's Details>"`, six bundles, one agent each, then `make coverage-checked` on each reply.
`make note-marks NOTE=<id>` prints each ruling whole.

| ruling | notes |
|---|---|
| CAPTURED, 15 | RN-017, RN-022, RN-024, RN-025, RN-054, RN-095, RN-111, RN-121, RN-131, RN-136, RN-160, RN-191, RN-223, RN-242, RN-253 |
| PARTIAL, 30 | the notes of the next table |
| MISSED, 0 | none |

| the rest is held by | notes |
|---|---|
| S3621, the daily review beyond step times, 10 | RN-001, RN-002, RN-005, RN-020, RN-021, RN-023, RN-042, RN-044, RN-192, RN-196 |
| S3622, settings and decisions looked at again, 7 | RN-027, RN-063, RN-197, RN-222, RN-241, RN-252, RN-255 |
| S3623, the session, its hooks and how agents start, 5 | RN-069, RN-070, RN-071, RN-081, RN-238 |
| S3625, landings, builders, tests and faults, 8 | RN-058, RN-074, RN-096, RN-159, RN-195, RN-229, RN-239, RN-250 |

## What the count does and does not say

- PARTIAL says that what the mark names leaves part of the note unanswered. The agent sees nothing else, so another rule or task may already answer it:
  each of the four tasks looks for that first. So 30 is the most that can be open, not a count of things nobody has done.
- The note is judged whole, the session's text kept with the GM's words included, and most of what is left is quoted from the session's text: a script of the second
  reader found the GM's words quoted in the `left:` line of 8 of the 30 (`read-by-another.md`). That counts quotations, not asks: RN-195 and RN-222, for two, restate what
  the GM asked. Whose ask each rest is was not judged note by note, so each of the four tasks reads the GM's words before it declines anything.
- RN-121, RN-131 and RN-136 were judged on their titles alone, as the bundle found no words for them. Their CAPTURED says less than the other 12. The words
  can still be read, by the command `read-by-another.md` gives.

## One bundle was read twice

Which lines each agent was shown was read from its transcript. Five read their bundles whole. The agent of bundle 2 (RN-024, RN-025, RN-027, RN-042, RN-044,
RN-054, RN-058, RN-063) was shown 4,613 of 7,392 lines and said so. Before its second reading it was settled that the whole reading would stand, whatever it said. The
eight went out again as two bundles of four, each read whole: the same ruling on 8 of 8. Both readings are in the store.

The eight agents used 2,094,520 subagent tokens in all, 170,528 to 366,062 each, and took 36 to 79 s. The bundles were 404 to 846 KB.

## Read by hand

Three rulings laid beside the note and the evidence by the builder, chosen for what is left and not at random: RN-250 (`builders_table.rs` says "no ratio and no target"),
RN-096 (the 373.6 s run stands in its bundle once, in the note itself) and RN-195. All three hold.
