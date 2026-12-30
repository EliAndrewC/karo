# How much of the page of `make ttt` a fresh reader understands (S3121, 2026-12-30)

Counted: the distinct lines of the page of 2026-12-30T07:20:00Z to 07:50:00Z (S2457 and S2431), lines alike but for their figures once, that a fresh reader
marked UNSURE or LOST. Each reader was a new Sonnet agent with the root CLAUDE.md and the numbered lines alone, one prompt for all.

| page | lines | clear | unsure | lost | not clear |
|---|---|---|---|---|---|
| before S3108, its short lists on the screen | 104 | 85 | 19 | 0 | 18% |
| after S3108, reading 1 | 453 | 372 | 77 | 4 | 18% |
| reworded once, reading 2 | 409 | 352 | 57 | 0 | 14% |
| reworded twice, reading 3 | 409 | 397 | 12 | 0 | 3% |

- Read again by the builder, the rows marked clear: 7 of reading 1 had a wrong meaning or came from a line that was itself wrong, 1 of reading 3 (a gap,
  worded once more since). So 88 of 453 and 13 of 409.
- Not all of it is this work's: S3113, S3124 and S3129 landed between readings 1 and 2, and S3124 alone took out some 25 lines that quoted two steps.
- The readers are not alike in what they call unsure, and each read once, so the 14% and the 3% can lie some points off. The first row is of other lines than the rest.
- The list has no indents, so a heading and its lines stand at one level; a reader of the page has more to go by.
- What is left: the two tasks' own titles, a builder's own description ("taking a proper set of turns"), and small steps whose names a reader outside the
  project's checks does not know.

Again: `make ttt SINCE=2026-12-30T07:20:00Z UNTIL=2026-12-30T07:50:00Z`, then `perl lines.pl <the page>` with `TTT_PAGE_OK="<why>"`; the prompt and each reading are
`standalone-S3121-*` in the common directory's `karo-handoffs`.
