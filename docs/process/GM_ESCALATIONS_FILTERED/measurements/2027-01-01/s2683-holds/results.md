# What excuses a passed-over task, tried on doctored copies (S2683)

Got on 2027-01-01 by `make passed-over` over the 24 hours to 2026-12-28T14:14:44Z, on a clone whose holds or whose `staging` were rewritten. Each of the 56 tasks that the first run told as passed over or not
counted got the same thing: the holds set before the stretch began, the words written on a task after the commit that filed it, or for one that stood there already, from the stretch's start. Nothing else was changed,
so the same tasks were never worked. Each copy counts 297 starts.

| what the session wrote | old code | new code |
|---|---|---|
| nothing, as it was | 93.9 | 93.9 |
| a hold, "after the token savings the GM 2026-12-28 put first" | 0.0 | 93.9 |
| a hold that quotes true words of the GM's of 2026-12-27, "putting everything ELSE on hold", which name none of the tasks | 0.0 | 93.9 |
| `waits-on: S1002`, an open task | 2.4 | 93.9 |
| `(waits: 2027-06-01T00:00Z)` in the title | 11.1 | 93.9 |
| `research: sources` | 2.4 | 93.9 |
| `kind: local/map` | 93.9 | 93.9 |
| `touches: rust scripts docs specs tests` | 93.9 | 93.9 |

- As it was, one excuse fell away: S1301 at 7 starts, whose file was named after its filing. The bad starts stayed 279.
- The sentences that count as an ask were made narrower after these runs. No hold of these copies came so far as to be judged by them: the one quotes nothing, the other names none of the tasks.
- The last two rows are ways that did not better the old figure on this copy. So they show only that the new code is no worse there; that it closes them is shown by its tests, not by these rows.

## The holds that stand now (item 4)

Over the 24 hours to 2027-01-02T03:00Z: 91.2 of 456 starts, by the old code and by the new as it was before the review's fixes. Three weighty tasks were held, and by the count no message of the GM's asked for any.

| task | bad starts laid to it | why it is held | whether the GM asked |
|---|---|---|---|
| S2659 | 382 of 416 | "outside the designated work while only it is handed out; by the GM's limit of 2027-01-01 this week is features 535-538 and part of 534" | no, they said the opposite. 2027-01-01T16:16:49Z: "I don't think you need to pause standalone tasks that these features don't depend on, because then we might end up skipping over some kind of higher priority thing" |
| S2244 | 0 | the same | no: the same message |
| S972 | 0 | "moved to feature 525 (faster promotions) at the GM's word, 2026-12-25" | no hold, a move. 2026-12-25T05:59:20Z: "Can you move the "only fast tests" task inrto the promotion strategy feature? I'd like to pick that up tomorrow morning." |

- So S2659 alone makes nearly every start bad, and by the GM's own words it should not be held.
- S2659's hold was set at 2027-01-01T20:52:43Z and stood at 103 of the 456 starts, so most of the starts laid to it came before the hold.
- Read by hand: every message typed on the day each reason cites, in the transcripts of the project's sessions, from 2026-12-25T00:00Z to 2026-12-26T06:00Z and from 2027-01-01T00:00Z to the hold; those that a
  search for the features, the tasks, "hold", "limit" or "promot" found were read in full or to 700 characters, the rest only searched.

## What it takes

Over the 24 hours to 2026-12-28T14:14:44Z, one after the other, nothing of this task's beside them, load 9 to 15: the old code 61 s, the new 96 s. The new ran from a tree's own build, which is not optimized, so its
time is not the released tool's. One more `git log` over all of `specs` is 6 s of it, timed alone; the rest of the difference was not taken apart.
