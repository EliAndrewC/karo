S1589: the first two features drafted by `draft_sized_to_ask`, timed by step against 525

Taken 2026-12-31 from the session transcripts of this machine, by commands.txt beside this file. Population: the first two features first drafted
after S1585 reached `staging` (2026-12-25T20:09Z) that are no overflow, both read whole: 531 and 532. Left out: 530, dispatched 1 min 45 s before
that, and 533, the third.

## What it says

- **The time holds.** From dispatch to an accepted plan 531 took 20.8 minutes and 532 took 15.5, against 525's 46.2, the 24 expected (a GUESS)
  and the 30 that would reopen the rule (a GUESS).
- **The other test is met, so the rule is reopened (S3184).** In both features someone was stopped by something the short draft left out: a
  reviewer in 531, a builder in 532.

## The steps, in minutes

A step that runs beside another is counted in both, so the parts can pass the whole.

| step | 525, before | 531 | 532 |
|---|---|---|---|
| dispatch, UTC | 12-25 19:04 | 12-27 14:38:01 | 12-28 14:49:03 |
| the spec's draft | 11.6 | 1.4 | 3.1 |
| of it, before the first write | 10.5 | 0.9 | 1.2 |
| spec rounds | 4.2 + 3.1 + 1.8 | 2.2 + 0.3 + 1.1 + 0.7 | 2.6 + 0.5 + 0.5 |
| the plan's draft | 10.4 | 2.3, beside round 1 | 1.1, beside round 1 |
| the drafter's fixes | 4.1 in 6 | 3.9 in 4 | 3.4 in 4 |
| plan reviews | 3.7 + 2.7 | 4.5 + 4.1 | 1.5 + 1.3 |
| arbiter | - | 0.4 + 0.3 | - |
| no agent at work | 5.2 | 2.5 | 3.0 |
| **dispatch to an accepted plan** | **46.2** | **20.8** | **15.5** |

- 531's cycle ended STOPPED at 14:52:36Z, on two figures of its plan with no label. The session labeled them and sent the second plan review, which
  was BLOCKED; the arbiter accepted T01 at 14:58:18Z and T02 at 14:58:51Z. So its end is an arbiter's ruling, not a reviewer's CLEAR.
- 532's cycle stopped twice for the session, on a count with no label and on a BLOCKED plan review; its plan was CLEAR at 15:04:35Z. Its cycle
  ended, all six tasks filed, at 15:16:12Z, 27.2 minutes after the dispatch: part of the rest went on success criteria that named no requirement.
- In both, words the GM added while the cycle ran were taken in, and are in the minutes.

## The sizes and the tasks

| feature | first spec, bytes | first plan, bytes | later, spec and plan | tasks |
|---|---|---|---|---|
| 525 | not read | not read | 19,902 and 19,920, on `staging` | 6 |
| 531 | 5,972 | 5,155, its two task files 14,583 more | 8,272 and 6,937, at the cycle's end | 2, a third filed by T02's builder |
| 532 | 6,243 | 5,800 | 7,977 and 6,920, as CLEAR | 6 for stages 1 and 2; later stages by amendment |

## Who was stopped, and by what

Read: every plan review of the two cycles, and the plan and rule reviews found of 531's T01 to T03 and 532's T01 to T04 and T06. Sorted by hand,
by one reader.

| stopped | what the verdict asked for | left out by the draft? |
|---|---|---|
| 531, plan review 1 | the research places are filled by a second ranking, `lane_dispatch/src/research.rs`, which the plan did not know | yes: a reader of what the plan changes, not looked for |
| the same | S1565 had turned down the record file the plan chose | yes: an earlier decision not answered |
| the same | questions due before the work held the template's placeholder; earlier attempts unnamed | yes |
| the same | the GM's words of 9:45 AM | no: they came after the draft |
| 531, plan review 2 | a wait the mode makes, a figure that could not be read later, a wrong count | the first, in part; the others are faults of an answer |
| 532, plan review 1 | D4 let a moved map line through; D6 left a slipped tie unmended | no: two decisions judged wrong, D6 the session's own |
| 532 T01, builder's reviews 1 and 2 | `rule: none` was untrue: `MAP_DECISIONS_MARKED_APART` already says which decisions stay with the maps, and plan D3 placed them by the files citing them | yes: a standing decision not looked for. Two rounds and an arbiter, 15:54Z to 16:12Z |
| 532 T03, T04, T06, 531 T02, T03 | choices and answers of the builder's own section | no |

531 T01 took three builders, two stopped at the context cap, the first saying that most of it went on reading the run list's code. Neither's last
message says the plan lacked something, so it is not counted.

525's long draft was BLOCKED too, at its first plan review, on six points (`/karo/.git/karo-spec-cycle/525-plan-review.md`); by my reading none was
an earlier decision or a reader not found.

## How far it can be trusted

- One feature before and two after, so no more is claimed than that both ended under 30 minutes. The gap to 525 is over 25 minutes in each.
- Not alike: 531's dispatch also said "keep it SMALL" and "no wide searches", and 532's "Keep it short"; 532 planned two of its five stages. The
  drafter's model was the same in all three. The machine's load was not read.
- 532 with its filing stays under 30 as well, at 27.2.
- What the stops cost: 531's first plan review and its fixes took about 7 minutes, part of them on the GM's new words; 532 T01's rounds about 18
  minutes of one builder, which stand outside the 15.5.
