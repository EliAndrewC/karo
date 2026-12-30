# S3143: what `make plan-section LISTS=1` puts in a builder's context

PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred

**Figures.** Measured 2026-12-30 by `python3 -I lists.py 2026-12-29T22:19 2026-12-30T22:30` (beside this file; `use.py` there
prints the answers and a sample). Cases: the 141 transcripts of the `b*` and `light*` trees started in that span, from S2957's
landing (which made `LISTS=1` print the lists alone). Sonnet and unfinished builders are in; sub-agents' transcripts are not.
The transcripts are kept 10 days and the last builders were still running, so a rerun can differ.

## The print

| what | value |
|---|---|
| builders that asked it, of 141 | 82, once each |
| characters, total / middle / largest in context | 1,427,122 / 18,877 / 29,997 |
| of them the print itself (the rest is other commands of the same call, and saved-file previews) | 1,264,103 |
| share of the characters carried (characters x turns after) by all tool results | 3.55% (S3140: 4.1% over 20 sessions) |
| prints past the harness's limit, saved to a file | 14 of 82; whole size 31,285 to 67,202 |
| builders of those 14 that named the saved file in a later call | 13, in 16 calls (that re-read is not in the 3.55%) |

| part of the print | characters | share | a builder that asked |
|---|---|---|---|
| SETTLED BY | 473,547 | 37.5% | 5.8 KB |
| DEEPER WHEN | 370,824 | 29.3% | 4.5 KB |
| headings and the how-to-answer lines | 173,269 | 13.7% | 2.1 KB |
| question titles and their text | 169,517 | 13.4% | 2.1 KB |
| empty `Answer` and `After the work` places | 77,028 | 6.1% | 0.9 KB |

Per question, the largest: Process change 4's DEEPER WHEN, 1,223 characters on each of its 55 or so prints (the how-to of the
`looks` trigger, which the plain print's "WHAT WAS TRIED BEFORE" already gives in its own form); Speed-up 8 (1,456 SETTLED BY),
Lane 9 (2,018), Measurement 1 (1,048). The script prints the whole table.

## What answers use of the two lines

- DEEPER WHEN: 0 of 425 answers written after it name a deeper look, though `answering.md` rule 2 says to write which reason it
  was. Over all of `specs/`, 13 of 21,224 `Answer` lines match `\bDEEPER\b|[Dd]eeper (since|because|:|look)`. This does not show
  the line unread: a builder can obey "stop, this is no longer the task" by finding nothing to stop for.
- SETTLED BY: used. In the four builders' answers read by hand (`use.py ... 4`, one of them a parsing miss, three real), answers take its forms:
  question 3's reasons ("a plain bug", "too strict", "The cause:"), question 4's three figures, question 6's "None". No
  share is claimed: word overlap cannot tell a copied form from the builder's own words.

## Priced levers

| lever | price (over the 82 prints) | filed |
|---|---|---|
| print in parts under the limit | 17% of askers pay a saved file and a second read of 31 to 67 KB | S3152 |
| drop the empty places, and question 4's how-to where the trigger form is printed | 6.1% plus about 67,000 characters (5%) | S3153 |
| try the print without DEEPER WHEN | 29.3%, 4.5 KB a builder; what answers lose is not known | S3154 |

The bar of `call_reads_barred` is left as it is: nothing here was measured about it.
