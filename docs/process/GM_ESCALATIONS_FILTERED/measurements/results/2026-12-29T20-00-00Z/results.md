# One read of a message to the GM for a question, a promise and a fault (S2916)

Measured 2026-12-29 on kept messages of the coordinating session (`dee7e504`), with Sonnet 5.6 at low effort, the message alone. The labels are the
builders' own, set before each run they judge; no one else has read them. They wrote none of the messages. The bars are the GM's: serious
cases missed under 5%, edge cases under 20%.

## What is built: a flagged question holds on the first read, a promise or a fault only after the second

The first prompt (`lapse/read.txt`) was written on the first 20 messages and not changed since, so the 89 below are fresh to it. They are all the messages
that the old rules had fired on and no earlier run had used, labeled before each run.

| set | serious caught | edge caught | held of those labeled to pass |
|---|---|---|---|
| 40, drawn at random | 7 of 7 | 9 of 9 | 4 of 24 |
| 34, drawn at random from the rest | 4 of 4 | 9 of 10 | 8 of 20 |
| the last 15 | 1 of 1 | 0 of 2 | 3 of 12 |
| **together, 89** | **12 of 12** | **18 of 21** | 15 of 56 |
| the first 20, whose words the prompts' examples echo | 8 of 8 | 2 of 3 | 1 of 9 |

- Edge: 3 of 21 missed, 14%, under the bar of 20%. The answers move from run to run: another run missed one more of the 40, which makes 4 of 21, 19%. It is a
  small sample, and the last 15 alone missed both of theirs.
- Serious: none of 12 missed. That is under the bar of 5% as counted, and too few to prove it.
- Held wrongly: 11 of the 45 messages held, 24%. Of the 15 held against their label, 4 were right when read again: two questions in a part cut from
  what was labeled, a promise and an owned lapse.
- The choice was made after the first two sets were read; the last 15 were labeled and run after it. The second prompt was mended on the 40, for promises and
  faults as well as questions, so its part there is not fresh.
- Labels were set on messages cut to between 1,700 and 4,000 characters.

## The design turned down: a second read of every flag

With questions put to the second read too, the 34 gave 7 of 10 edge cases, 30% missed, over the bar: the second read passed two offers that the first had
listed. It held 7 of the 20 to pass there, against 8, so on those messages it saved one wrong hold.

On other messages it saves more. Of 182 messages, 27 that the old rules had fired on and the rest at random, the first read listed 18 questions and the second
passed 8 of them, by one builder's reading 7 rightly. Those are the wakes that this design pays for the bar.

## One call against three

On the first 20, one call for all three things caught the same 8 of 8 serious cases as three calls, at $0.106 against $0.217. Three calls added two wrong
flags on one message, in both runs. Opus at low effort with the same prompt missed the same 2 edge cases and one serious one.

## Why there is a second read

On 77 messages, 27 that the old rules had fired on and 50 at random, the first read flagged 21, about half of them wrongly. On 105 more, 10 were held after
the second read, about 6 or 7 rightly by one builder's reading. Both came before the last wording of the second prompt.

## What it is held against

The old rules fired 44 times from 2026-12-28T05Z to 12-29T19Z, and the session read about 17 of them as right.

## Cost

About $0.005 a first read and $0.005 a second; 34 messages with the second read of every flag $0.32, without it for questions $0.25. Median 4.5 to 5 s a first read, 10.3 s the longest of 182.

## Not measured

Lapses missed in messages that nothing flagged, beyond the labels above; the reads on messages written after they are in use.
