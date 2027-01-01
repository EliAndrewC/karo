# What became of six notes on what the daily review notices unasked (S3655, 2027-01-01)

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Each part that `note-mark-check` called unanswered on 2027-01-01 (`make note-marks NOTE=<id>`) was held against the cards, the question lists, `.settings/pace.json` and the GM's own words in the note. Read by one
builder, by hand.

| note | what was left | its end |
|---|---|---|
| RN-001 | maps that drift from the research where no test looks | answered where the maps now live, a project of its own since 2026-12-29: question 4 of its `docs/process/question-lists/maps.md`, asked of each task on the maps |
| RN-001 | maps that look wrong: lanes that zigzag, waterways that nearly meet | answered: question 6 of the same list, which names both cases |
| RN-001 | a hard request dropped for something easier | answered: question 3 of the same list for maps; for all work the plan review, whose one question is "does what it decides do what was asked?" (`.claude/agents/plan-review.md`) |
| RN-001 | the daily review itself looking at maps | declined: see below |
| RN-020 | something ordinarily cheap that has come to use many tokens, noticed unasked (the GM's own words) | **adopted**: question T10 of `docs/process/question-lists/review-tasks.md`, the tokens a turn |
| RN-021 | repairs' share of the tokens | declined by S3621: the session's words, not the GM's. Repairs' minutes stand in `make ttt` and `make promotion-report` |
| RN-021 | how often a red charged by validation's search proves no defect | declined: see below |
| RN-044 | prose lines against code lines | declined by S3621: the session's words; prose costs turns and minutes, and both have a limit in `.settings/pace.json` |
| RN-044 | a standing rule that is no longer used, after its last look | declined: see below |
| RN-070 | per day, the held Stops and forced turns, and the share that needed a decision | answered: see below |
| RN-070 | whether the session finds the sources of chatter before the GM does | answered in substance, its count declined: see below |
| RN-245 | small representative tasks as a standing test, their time | answered: see below |
| RN-245 | the same, their turns, tokens, RAM, CPU and disk | **adopted**, and left to S3681, since it needs code |

13 parts: 6 answered already, 2 adopted, 5 declined, two of them by S3621. None that the GM's own words ask for is declined.

## RN-001: why the daily review does not look at maps

The GM tells of the maps as what had gone wrong for months. What they ask for is that such wrong decisions be stopped as they are made, and that somebody else ask where the time goes. The first is asked of each change to a
map, by the list above; the second is what the daily review does. It reads reports of steps and tasks, and draws nothing. The list itself says what it misses: a drift "somewhere else on the map it does not see".
Read at `99716b9340` of the map project's `develop`.

## RN-021: validation's search

The search is on its way out, so no count is built for it. Feature 534 says of validation: "Nobody and nothing searches for the change that caused a failure, and none is ejected for it" (FR-014 of `specs/open/features/534-validation-back-on/spec.md`). Until that is
built nothing ejects either: validation has been held since 2026-12-22 (`EJECTED_COMMITS_ONE_REPAIR`, S3539), and `karo-lane/lane.jsonl` has no batch of it begun since that day. Its last ejection for a red was on
2026-12-20, and the last of any kind, for a refusal, on 2026-12-21. That it has been quiet says nothing of how often such a charge was wrong: nobody counted that.
Should validation be turned on for good with its search still in it, a change ejected by one and found not to be the cause is the event that reopens `RED_BATCH_SEARCH`, in its `ident.json`. Promotion, where most ejections
were, searches no more. The ask is the session's, in the text it kept with the note.

## RN-044: a rule that is no longer used

The note's case is the joining of small tasks, unused through some 30 tasks; it was since measured and dropped. The words are the session's. What a lapsed remedy does is that its figure goes bad again, and that is noticed
unasked: each figure of `.settings/pace.json` is held to its limit every four hours or once a day, whether or not anyone remembers the remedy. A rule whose lapse moves no such figure is found when its decision is measured
again. A daily count of each rule's use was not taken up: of the 198 live decisions 187 are measured again only on an event
(their `ident.json` read on 2027-01-01), and nobody has counted how many of their rules leave a line in a log.

## RN-070: held turns

Three figures of `.settings/pace.json`, read every four hours by `make pace` (`TARGET_TIME_RATCHETED.finished_tasks_looked_at`), and each judged by an agent once past its limit:

- `refusals-ten`: the Stops that a hook refused, for every ten messages of the GM's; limit 1. 0.9 in the look of 2027-01-01T18:24Z: 2 held, 22 messages.
- `turns-an-hour`: the turns an hour that the GM did not start and that told them nothing new, the needless and the right counted apart; limit 2. That split is the share that needed a decision.
- `rule-repeats`: the most times one rule spoke in a day; limit 3.

Past its limit a figure gets a task with its largest cause, first in the queue, with nobody asking (`TARGET_TIME_RATCHETED.past_figure_worked`). So the sources are looked for before the GM has to name them. A count of who found
each one first is declined: no log says who did, and the GM's complaint is of the chatter, which the three figures hold.

## RN-245: small tasks as a test of the route

The GM wrote that "we might have certain types of small representative tasks". On 2026-12-28, when one standard change had been timed five times, they asked whether the real small tasks "could actually be pulled out and
used" (`specs/closed/standalone-tasks/S2261.md`). So the test is the real small tasks of each day and no made-up set. T8 of `review-tasks.md` asks their minutes daily: `work-min-to-10`, for 1 to 10 code lines. On the tasks from 2026-12-31T23:54Z
to 2027-01-01T14:27Z (`make pace ... JUDGE=review-tasks`) it was 13.1 minutes at the mean, 13 tasks past the limit of 6, each named with where the minutes went.

The limit is no claim that 6 minutes is enough. The GM's word is ten seconds or so, and "less than a minute at the absolute most". What such a task costs in turns, tokens, memory, processor and disk no report says: S3681.

## T10 tried on the two reports kept

`karo-lane/process-review-<time>-tasks.txt`: the tokens of each told task over its turns, and the two middles of the table of all tasks.

| report | 10th percentile | median | 90th | slowest | middle of all |
|---|---|---|---|---|---|
| 2026-12-31T23:54Z | 79,000 | 106,000 | 144,000 | 146,000 | 126,000 |
| 2027-01-01T14:27Z | 114,000 | 129,000 | 213,000 | 175,000 | 129,000 |

With bars of 200,000 for a task and 160,000 for the middle, both GUESSES: `FINE` on the first, `WRONG` on the second for S3400, 11.69 million tokens in 55 turns. What S3400 had read was not looked into, so whether that is a
true finding is not known.

## Judged by another

`note-mark-check` read five of the six on 2027-01-01: RN-001, RN-020, RN-021 and RN-044 `CAPTURED`, RN-070 `PARTIAL`. Both parts of RN-070 above were met. It found one that no ruling before had named: a new hook made by a
change marked small answers only questions 4 and 6 of `hooks.md`, and the decision it asks for, with its test, stands in question 5. RN-070 is `partly` on S2250, which is to ask a small change for its line on a new guard.
It did not see the map project's list, only this page's word for it. RN-245 was not sent, since it is met in part.
The reason given here for RN-021 was then found wrong (it took the days in which validation was held for days without a wrong ejection) and put right, and RN-021 was sent again: `CAPTURED`.
