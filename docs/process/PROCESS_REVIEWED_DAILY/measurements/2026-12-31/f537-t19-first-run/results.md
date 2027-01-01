# The first run of the daily review, read whole (537 T19, 2026-12-31)

**Decides**: what a run costs, in place of plan D7's guess: 1.72 and 3.62 million tokens by the first two runs, where the guess was 2.9. Without the sentences and sizes of new steps they took 1.31 and 1.05.

**Counted**: from the run's page, its seven rows in `karo-lane/process-review.jsonl`, the `review-` moves of `karo-lane/lane.jsonl` (`moves.jsonl` here, both runs), and the six agents' transcripts (`tokens.sh`, given the session ids of the moves). `rows.jsonl` holds the first run's rows. All read 2027-01-01.

## Start, end and cost

Begun 2026-12-31T23:54:17Z, last agent closed 2027-01-01T00:02:07Z: 7 min 50 s. Its reports took 67 s. No move was refused.

| agent | asked of | tokens | plan D7's guess |
|---|---|---|---|
| step-sentence | 53 steps | 403,462; ended past its share of 300,000, nothing written | 0.2 million with the two below |
| process-review, tasks | 220 flags, 6 questions | 61,678 | 0.3 million |
| process-review, promotion | 4 flags, 5 questions | 49,140 | 0.3 million |
| process-review-cause | 8 findings | 1,196,322 | 1.5 million |
| step-sentence | 1 step | 4,619 | |
| step-estimate | 1 step | 3,001 | |
| **all** | | **1,718,222** | **2.9 million, with four cheap readers** |

That is 0.02 points of the week at 69 million a point. Two checklists were read, not the four that the guess counts.

## The second run: its start, its end and its tokens only

- **Start**: 2027-01-01T14:27:16Z, by the runner alone. The 218th task finished since the first run had ended 8 s before, and 218 was the middle of the last 14 days (`due.py`). That is 14 h 33 min after the first began, so the 12 hours held too.
- **End**: the last of 21 agents closed at 14:45:32Z, 18 min 16 s later. `make process-review-report` says `RUNS 2`, `UNCLOSED 0`. Two tasks were filed, neither of them on a slow step, so the laptop's low power cap of that night has no part in them.
- **Tokens**: 3,623,829, 0.05 points; the limit of 5 million was not reached.

| | first run | second run | guess |
|---|---|---|---|
| sentences and sizes of new steps | 411,082 (54 steps asked, 1 written) | 2,570,271 (99 steps, 89 written) | 0.2 million |
| checklists | 110,818 (2) | 219,272 (5) | 1.2 million (4) |
| causes | 1,196,322 | 834,286 | 1.5 million |
| **all** | **1,718,222** | **3,623,829** | **2.9 million** |

The two are not one thing measured twice: F537.T21 to F537.T24 and others changed the program between them, and the second read five checklists. What swings is the sentences, about 26,000 tokens a step. They are asked for before any checklist is
read, so about 190 new steps at once (5 million by that figure, a reckoning) would leave a run nothing for its checklists. With 89 of the 99 now sized, the next run should have few to ask for; that is a guess. But 70 of the 99 were not among the first run's 53 (`read-by-another.md`), so a day can bring that many again, at about 1.8 million tokens.

The sizes were again refused at their filing, as S3419 tells, and reached `staging` later as a9d5315030a.

## What was answered, first run

- The cheap reader answered all 235 lines: 191 `WRONG`, 44 `FINE`. Most `WRONG` answers say the line's own figures again. It rightly passed waits for a turn and steps that are only faster than expected.
- **Slow tails (F537.T18)**: it let them through, 128 of 151 `WRONG`, the two build steps and `make:quiet-job` among them. The cause reader stopped those three, and `make:builder-checks`, as `NOTE F537.T18`. No task was filed on an ordinary compile.
- The cause reader answered all eight it was given: six `NOTE` (F537.T18 four times, F535.T09, S2472), one `ESTIMATE`, one `TASK`. The page lists 183 other causes as not answered; nobody was asked about them.
- **The task filed**, S3420: several programs of one make each log a `run` line from the make's start, and the report adds them up. Checked in the event log: run 634244 has seven such lines, all begun within 4 ms, five of them of 637 to 643 s. The finding holds. Its `should` figure is scaled, not counted.
- Four of promotion's five questions were answered `FINE not told`: the report had been made from an old page form.
- The page says the estimates were not filed. The change was committed, refused by a check on hand-made fixes, and landed later as 8c45f5ef525.

## Faults, each filed

- All sentences asked for at once and lost: F537.T23, landed as d5729fd8aab.
- The cheap reader sifts little, and the page calls what nobody asked unanswered: F537.T22, landed as dbd189b7b19.
- A report in an old form, its questions passed: F537.T24, landed as 173118fb810.
- The estimates' filing refused: S3419, filed by another before this reading.

## What this cannot say

Whether the look finds real slowness: neither run has yet filed a task on a slow step. The first's one task is on time counted several times over, the second's two are on a shared path and on files past the line bar.

Whether the 183 findings nobody followed up are real: their answers were read, and no step's own log but that of `check-tier:run` was opened.
